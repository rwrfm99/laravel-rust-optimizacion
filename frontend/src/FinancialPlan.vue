<script setup>
import { dismissNotice } from './dismissNotice.js'
import { computed, onMounted, reactive, ref, watch } from 'vue'
import { PLAN_GROUPS, annualPlan, balanceBeforeMonth, financingPlan, monthlyActuals, parseCents, planCategories, summarizePlan } from './financialPlan.js'
import DailyCashChart from './DailyCashChart.vue'
import CurrencySummary from './CurrencySummary.vue'
import FinancialMetricCard from './FinancialMetricCard.vue'

const props = defineProps({
  api: { type: Function, required: true },
  house: { type: Object, required: true },
  transactions: { type: Array, default: () => [] },
  catalog: { type: Array, required: true },
  section: { type: String, default: 'inicio' }
})
const month = defineModel('month', { type: String, required: true })
const lines = defineModel('lines', { type: Array, required: true })
const loading = ref(true), busy = ref(false), error = ref(''), notice = ref(''), dialog = ref(false), selectedLine = ref(null), deleteLine = ref(null)
const form = reactive({ group: 'living', category_key: null, name: null, amount: '' })
const categoryByKey = computed(() => new Map(props.catalog.map(category => [category.key, category])))
const categoryOptions = computed(() => planCategories(props.catalog, form.group))
const selectedCategory = computed(() => categoryOptions.value.find(category => category.key === form.category_key))
const conceptName = computed({
  get: () => form.name ?? selectedCategory.value?.name ?? '',
  set: value => { form.name = value }
})
const adults = ref(null)
let loadVersion = 0
let copyVersion = 0
let financingLoadVersion = 0
const attemptedCopies = new Set()
const validMonth = computed(() => /^\d{4}-(0[1-9]|1[0-2])$/.test(month.value) && !month.value.startsWith('0000'))
const monthLines = computed(() => lines.value.filter(line => line.month === month.value))
const debts = ref([]), debtError = ref(''), debtDialog = ref(false), selectedDebt = ref(null), debtAmount = ref(''), debtBusy = ref(false)
const financings = ref([]), financingError = ref(''), financingLoading = ref(true)
const currentMonth = () => { const d = new Date(); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}` }
const debtProjections = computed(() => month.value === currentMonth() ? debts.value.filter(d => d.currency === props.house.currency && d.monthly_payment_cents > 0).map(d => {
  const paid = (d.payments || []).filter(p => p.paid_on.startsWith(month.value)).reduce((sum, p) => sum + p.amount_cents, 0)
  const projected = Math.min(Math.max(0, d.monthly_payment_cents - paid), Math.max(0, d.remaining_cents))
  return { ...d, paidThisMonth: paid, projected, planned: Math.min(d.monthly_payment_cents, paid + projected) }
}).filter(d => d.planned > 0) : [])
const debtOptions = computed(() => debts.value.filter(d => d.currency === props.house.currency && d.remaining_cents > 0).map(d => ({ label: d.creditor, value: d.id })))
function selectDebt(id) { selectedDebt.value = id; const debt = debts.value.find(d => d.id === id); debtAmount.value = debt?.monthly_payment_cents ? (debt.monthly_payment_cents / 100).toFixed(2) : '' }
async function saveDebtAmount() {
  const debt = debts.value.find(d => d.id === selectedDebt.value)
  if (!debt) { debtError.value = 'Selecciona una deuda.'; return }
  debtBusy.value = true; debtError.value = ''
  try {
    const amount = parseCents(debtAmount.value)
    await props.api(`/houses/${props.house.id}/debts/${debt.id}`, { method: 'PUT', body: JSON.stringify({ creditor: debt.creditor, due_on: debt.due_on, notes: debt.notes, monthly_payment_cents: amount || null }) })
    debtDialog.value = false; await loadDebts(); notice.value = 'Cuota de deuda actualizada.'
  } catch (e) { debtError.value = e.message } finally { debtBusy.value = false }
}
const financingLinesFor = period => financingPlan(financings.value, period, currentMonth(), props.house.currency).map(item => ({ ...item, month: period, group: 'debt', name: `Financiamiento: ${item.description}`, automatic: true }))
const financingLines = computed(() => financingLinesFor(month.value))
const summary = computed(() => summarizePlan([...monthLines.value, ...financingLines.value, ...debtProjections.value.map(d => ({ group: 'debt', amount_cents: d.planned }))]))
const actuals = computed(() => monthlyActuals(props.transactions, month.value))
const openingBalance = computed(() => balanceBeforeMonth(props.transactions, month.value))
const actualClosingBalance = computed(() => openingBalance.value + actuals.value.income - actuals.value.expense)
const projectedClosingBalance = computed(() => openingBalance.value + summary.value.balance)
const actualCategories = computed(() => {
  const totals = new Map()
  for (const item of props.transactions) if (item.kind === 'expense' && item.occurred_on.startsWith(month.value)) totals.set(item.category, (totals.get(item.category) || 0) + item.amount_cents)
  return [...totals].map(([label, value]) => ({ label, value })).sort((a, b) => b.value - a.value)
})
const maxActualCategory = computed(() => Math.max(1, ...actualCategories.value.map(item => item.value)))
const hasPlan = computed(() => monthLines.value.length > 0 || debtProjections.value.length > 0 || financingLines.value.length > 0)
const groups = computed(() => PLAN_GROUPS.map(group => ({
  ...group,
  lines: monthLines.value.filter(line => line.group === group.value)
    .map(line => ({ ...line, category: categoryByKey.value.get(line.category_key) }))
})))
const distribution = computed(() => [
  { label: 'Manutención', value: summary.value.living, color: '#0753a2' },
  { label: 'Deudas', value: summary.value.debt, color: '#e39671' },
  { label: 'Envíos y otros', value: summary.value.remittance + summary.value.other, color: '#168ebc' },
  { label: 'Reserva de ahorro', value: summary.value.savings, color: '#5b9b85' }
])
const maxDistribution = computed(() => Math.max(1, ...distribution.value.map(item => item.value)))
const annual = computed(() => validMonth.value ? annualPlan([...lines.value, ...Array.from({ length: 12 }, (_, index) => financingLinesFor(`${month.value.slice(0, 4)}-${String(index + 1).padStart(2, '0')}`)).flat()], month.value.slice(0, 4)) : [])
const plannedMonths = computed(() => annual.value.filter(item => item.hasPlan).length)
const annualSavings = computed(() => annual.value.reduce((sum, item) => sum + item.totals.savings, 0))
const annualMaximum = computed(() => Math.max(1, ...annual.value.flatMap(item => [item.totals.income, item.totals.target])))
const monthLabel = value => { if (!/^\d{4}-(0[1-9]|1[0-2])$/.test(value || '')) return 'el mes seleccionado'; const [year, number] = value.split('-').map(Number); const date = new Date(0); date.setFullYear(year, number - 1, 1); return new Intl.DateTimeFormat('es-ES', { month: 'short', year: '2-digit' }).format(date) }
const money = value => `${props.house.currency} ${(value / 100).toLocaleString('es-ES', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`

async function load() {
  const version = ++loadVersion, houseId = props.house.id
  loading.value = true; error.value = ''
  try { const result = await props.api(`/houses/${houseId}/plan-lines`); if (version === loadVersion) lines.value = result.plan_lines }
  catch (e) {
    if (version === loadVersion) {
      lines.value = []
      error.value = `No se pudo cargar el plan. ${e.message}`
    }
  }
  finally { if (version === loadVersion) loading.value = false }
}
async function loadDebts() {
  const houseId = props.house.id
  try { const result = await props.api(`/houses/${houseId}/debts`); if (houseId === props.house.id) { debts.value = result.debts; debtError.value = '' } }
  catch (e) { if (houseId === props.house.id) { debts.value = []; debtError.value = 'No se pudieron cargar las cuotas de deuda.' } }
}
async function loadFinancings() {
  const houseId = props.house.id, version = ++financingLoadVersion
  financingLoading.value = true
  try { const result = await props.api(`/houses/${houseId}/financings`); if (houseId === props.house.id && version === financingLoadVersion) { financings.value = result.financings; financingError.value = '' } }
  catch (e) { if (houseId === props.house.id && version === financingLoadVersion) { financings.value = []; financingError.value = 'No se pudieron cargar las cuotas de financiamiento. Los totales previstos pueden estar incompletos.' } }
  finally { if (houseId === props.house.id && version === financingLoadVersion) financingLoading.value = false }
}
async function initializeMonth() {
  if (props.section !== 'presupuestos' || loading.value || !validMonth.value || month.value < currentMonth()) return
  const target = month.value, houseId = props.house.id
  const key = `${houseId}:${target}`
  if (attemptedCopies.has(key)) return
  if (lines.value.some(line => line.month === target)) return
  const [year, number] = target.split('-').map(Number)
  const previous = number === 1 ? `${String(year - 1).padStart(4, '0')}-12` : `${year}-${String(number - 1).padStart(2, '0')}`
  if (!lines.value.some(line => line.month === previous)) return
  attemptedCopies.add(key)
  const version = ++copyVersion
  busy.value = true
  try {
    const result = await props.api(`/houses/${houseId}/plan-lines/copy`, { method: 'POST', body: JSON.stringify({ month: target }) })
    if (version !== copyVersion || props.house.id !== houseId) return
    await load()
    if (month.value === target && result.copied > 0) notice.value = 'Se copiaron los conceptos del mes anterior. Puedes modificarlos o eliminarlos para este mes.'
  } catch (e) {
    attemptedCopies.delete(key)
    if (version === copyVersion && props.house.id === houseId) error.value = `No se pudieron copiar los conceptos del mes anterior. ${e.message}`
  } finally { if (version === copyVersion) busy.value = false }
}
function openNew(group = 'living') {
  selectedLine.value = null
  Object.assign(form, { group, category_key: null, name: null, amount: '' })
  error.value = ''; dialog.value = true
}
function edit(line) {
  selectedLine.value = line
  Object.assign(form, {
    group: line.group, category_key: line.category_key ?? null,
    name: line.name, amount: (line.amount_cents / 100).toFixed(2)
  })
  error.value = ''; dialog.value = true
}
function changeGroup(group) {
  form.group = group
  if (!selectedCategory.value) form.category_key = null
}
function changeCategory(key) {
  form.category_key = key
  if (!form.name?.trim()) form.name = null
}
async function save() {
  busy.value = true; error.value = ''
  try {
    const id = props.house.id, lineId = selectedLine.value?.id
    const payload = {
      month: month.value, group: form.group, category_key: form.category_key,
      name: conceptName.value.trim(), amount_cents: parseCents(form.amount)
    }
    await props.api(`/houses/${id}/plan-lines${lineId ? `/${lineId}` : ''}`, { method: lineId ? 'PUT' : 'POST', body: JSON.stringify(payload) })
    dialog.value = false; await load(); notice.value = 'Plan actualizado.'
  } catch (e) { error.value = e.message } finally { busy.value = false }
}
async function remove() {
  busy.value = true; error.value = ''
  try { await props.api(`/houses/${props.house.id}/plan-lines/${deleteLine.value.id}`, { method: 'DELETE' }); deleteLine.value = null; await load(); notice.value = 'Concepto retirado del plan.' }
  catch (e) { deleteLine.value = null; error.value = e.message } finally { busy.value = false }
}
watch(() => props.house.id, () => { copyVersion++; busy.value = false; lines.value = []; debts.value = []; financings.value = []; selectedDebt.value = null; debtAmount.value = ''; debtDialog.value = false; notice.value = ''; dialog.value = false; deleteLine.value = null; void load(); void loadDebts(); void loadFinancings() })
watch(() => props.section, section => { if (section === 'presupuestos' || section === 'inicio') { void loadDebts(); void loadFinancings() } })
watch(month, () => { notice.value = ''; dialog.value = false })
watch([month, loading, () => props.section], () => { void initializeMonth() })
onMounted(() => { void load(); void loadDebts(); void loadFinancings() })
dismissNotice(notice)
</script>

<template>
  <section class="plan" aria-labelledby="finance-page-title">
    <div class="period-card"><span>Período del plan</span><slot name="period" /></div>
    <slot v-if="validMonth && section === 'presupuestos'" :lines="loading || financingLoading || (error && !dialog) || financingError ? null : [...monthLines, ...financingLines]" />
    <q-banner v-if="error && !dialog" class="plan-error" role="alert" rounded>{{ error }} <q-btn flat no-caps label="Reintentar" @click="load" /></q-banner><q-banner v-if="notice" class="plan-notice" role="status" rounded>{{ notice }}</q-banner>
    <q-banner v-if="debtError" class="plan-error" role="alert">{{ debtError }} <q-btn flat no-caps label="Reintentar" @click="loadDebts" /></q-banner>
    <q-banner v-if="financingError" class="plan-error" role="alert">{{ financingError }} <q-btn flat no-caps label="Reintentar" @click="loadFinancings" /></q-banner>
    <q-dialog v-model="debtDialog"><q-card class="plan-dialog"><q-card-section><h3>Configurar cuota mensual</h3><p>Selecciona la deuda y el importe que planeas pagar cada mes.</p><q-banner v-if="debtError" class="plan-error" role="alert">{{ debtError }}</q-banner><q-form class="plan-form" @submit="saveDebtAmount"><q-select :model-value="selectedDebt" :options="debtOptions" emit-value map-options outlined label="Deuda" @update:model-value="selectDebt" /><q-input v-model="debtAmount" outlined inputmode="decimal" :label="`Cuota mensual en ${house.currency}`" hint="Introduce 0 para quitar la cuota" required /><q-btn type="submit" unelevated color="primary" no-caps label="Guardar cuota" :loading="debtBusy" /></q-form></q-card-section></q-card></q-dialog>
    <div v-if="loading" class="plan-empty" role="status">Cargando el plan…</div>
    <div v-else-if="!validMonth" class="plan-empty" role="status">Selecciona un mes válido para ver o editar el plan.</div>
    <div v-else-if="financingLoading" class="plan-empty" role="status">Cargando cuotas de financiamiento…</div>
    <template v-else-if="!error && !financingError">
      <p v-if="financings.some(item => item.monthly_payment_cents && item.currency === house.currency)" class="comparison-note">Las cuotas de financiamiento son una estimación que comienza en el mes de adquisición; el calendario real puede ser distinto. Revisa los conceptos manuales para no presupuestar dos veces la misma cuota.</p>
      <div v-if="section === 'inicio'" class="dashboard-metrics first-stats" aria-label="Resumen de movimientos registrados">
        <FinancialMetricCard title="Ingresos del mes" :value="money(actuals.income)" :description="monthLabel(month)" icon="south_west" status="income" />
        <FinancialMetricCard title="Gastos del mes" :value="money(actuals.expense)" :description="monthLabel(month)" icon="north_east" status="expense" />
        <FinancialMetricCard title="Saldo trasladado" :value="money(openingBalance)" description="Movimientos anteriores al mes" icon="account_balance_wallet" />
        <FinancialMetricCard title="Saldo al cierre" :value="money(actualClosingBalance)" description="Saldo anterior + ingresos − gastos" icon="account_balance" />
      </div>
      <div v-if="hasPlan" class="plan-stats first-stats" :class="{ 'dashboard-planned': section === 'inicio' }"><article><span>Ingresos previstos</span><strong>{{ money(summary.income) }}</strong><small>Por mes</small></article><article><span>Gastos previstos</span><strong>{{ money(summary.expenses) }}</strong><small>Sin la reserva de ahorro</small></article><article><span>Reserva de ahorro</span><strong>{{ money(summary.savings) }}</strong><small>Objetivo mensual</small></article><article><span>Cierre previsto con saldo anterior</span><strong>{{ money(projectedClosingBalance) }}</strong><small>Incluye {{ money(openingBalance) }} trasladados · después del ahorro</small></article></div>
      <div v-else-if="section !== 'inicio'" class="plan-stats actual-empty first-stats"><article><span>Ingresos registrados</span><strong>{{ money(actuals.income) }}</strong><small>{{ monthLabel(month) }}</small></article><article><span>Gastos registrados</span><strong>{{ money(actuals.expense) }}</strong><small>{{ monthLabel(month) }}</small></article><article><span>Saldo trasladado</span><strong>{{ money(openingBalance) }}</strong><small>Movimientos anteriores al mes</small></article><article><span>Saldo al cierre</span><strong>{{ money(actualClosingBalance) }}</strong><small>Saldo anterior + ingresos − gastos</small></article></div>
      <div v-if="section === 'inicio'" class="dashboard-visuals">
        <DailyCashChart :transactions="transactions" :month="month" :currency="money" />
        <slot name="expense-breakdown" />
      </div>
      <CurrencySummary v-if="section === 'inicio'" :house="house" :transactions="transactions" :month="month" />
      <slot v-if="section === 'inicio'" name="after-panorama" />
      <template v-if="!hasPlan"><div class="plan-empty"><q-icon name="edit_calendar" size="28px" /><div><strong>{{ section === 'inicio' ? 'Sin datos previstos para este mes' : 'Empieza con tu primer concepto' }}</strong><p>{{ section === 'inicio' ? 'Los indicadores previstos aparecerán cuando exista un plan para este mes.' : 'Añade los ingresos, gastos y ahorro previstos para el mes. Son un plan, separado de tus movimientos reales.' }}</p></div></div></template>
      <template v-else>
        
        <div class="plan-grid"><article class="panel"><div class="panel-heading"><div><h3>Destino mensual</h3><p>Distribución de gastos y reserva previstos.</p></div><q-icon name="bar_chart" size="22px" /></div><div class="distribution"><div v-for="item in distribution" :key="item.label" class="bar-row"><div><span>{{ item.label }}</span><strong>{{ money(item.value) }}</strong></div><div class="bar-track"><div class="bar-fill" :style="{ width: `${item.value / maxDistribution * 100}%`, background: item.color }"></div></div></div></div></article>
          <article v-if="section !== 'inicio'" class="panel"><div class="panel-heading"><div><h3>Tu plan y lo registrado</h3><p>Comparación para {{ monthLabel(month) }}.</p></div><q-icon name="compare_arrows" size="22px" /></div><div class="comparison"><div><span>Ingresos previstos</span><strong>{{ money(summary.income) }}</strong></div><div><span>Ingresos registrados</span><strong>{{ money(actuals.income) }}</strong></div><div><span>Gastos previstos</span><strong>{{ money(summary.expenses) }}</strong></div><div><span>Gastos registrados</span><strong>{{ money(actuals.expense) }}</strong></div></div><p class="comparison-note">La reserva es un objetivo: no se suma a los gastos registrados.</p></article><article v-if="section === 'inicio'" class="panel"><div class="panel-heading"><div><h3>Gastos registrados por categoría</h3><p>Movimientos reales de {{ monthLabel(month) }}.</p></div><q-icon name="insert_chart_outlined" size="22px" /></div><div v-if="actualCategories.length" class="distribution"><div v-for="item in actualCategories" :key="item.label" class="bar-row"><div><span>{{ item.label }}</span><strong>{{ money(item.value) }}</strong></div><div class="bar-track"><div class="bar-fill actual-fill" :style="{ width: `${item.value / maxActualCategory * 100}%` }"></div></div></div></div><p v-else class="comparison-note">No hay gastos registrados en este mes.</p></article></div>
        <article v-if="section === 'presupuestos'" class="panel plan-insights"><div class="panel-heading"><div><h3>Objetivos del presupuesto</h3><p>Resumen de los importes previstos para {{ monthLabel(month) }}.</p></div></div><div class="comparison"><div><span>Saldo trasladado</span><strong>{{ money(openingBalance) }}</strong></div><div><span>Disponible antes de ahorrar</span><strong>{{ money(openingBalance + summary.available) }}</strong></div><div><span>Ingreso objetivo con ahorro</span><strong>{{ money(summary.target) }}</strong></div><div><span>Disponible en un escenario sin deuda</span><strong>{{ money(openingBalance + summary.withoutDebt) }}</strong></div></div><q-input v-model.number="adults" outlined dense type="number" min="1" max="100" step="1" label="Adultos que aportan ingresos (opcional)" class="adult-input" /><div v-if="Number.isInteger(adults) && adults >= 1 && adults <= 100" class="comparison"><div><span>Ingreso mínimo por adulto</span><strong>{{ money(summary.expenses / adults) }}</strong></div><div><span>Ingreso objetivo por adulto</span><strong>{{ money(summary.target / adults) }}</strong></div></div><p class="comparison-note">El saldo trasladado se calcula con movimientos reales anteriores a este mes; no se añade a los ingresos ni a los gráficos como ingreso nuevo. El reparto es a partes iguales. La cantidad de adultos se usa solo para este cálculo y no se guarda.</p></article>

      </template>
      <article v-if="section === 'inicio' && !hasPlan" class="panel actual-categories"><div class="panel-heading"><div><h3>Gastos registrados por categoría</h3><p>Movimientos reales de {{ monthLabel(month) }}.</p></div><q-icon name="insert_chart_outlined" size="22px" /></div><div v-if="actualCategories.length" class="distribution"><div v-for="item in actualCategories" :key="item.label" class="bar-row"><div><span>{{ item.label }}</span><strong>{{ money(item.value) }}</strong></div><div class="bar-track"><div class="bar-fill actual-fill" :style="{ width: `${item.value / maxActualCategory * 100}%` }"></div></div></div></div><p v-else class="comparison-note">No hay gastos registrados en este mes.</p></article><div :class="{ 'summary-cards': section === 'inicio' }"><article class="panel projection"><div class="panel-heading"><div><h3>Plan anual · {{ month.slice(0, 4) }}</h3><p>Cada mes se planifica por separado. Meses con plan: {{ plannedMonths }} de 12.</p></div><strong>{{ plannedMonths ? money(annualSavings) : 'Sin datos' }}</strong></div><p class="comparison-note">Reserva total de los meses con plan. Los meses sin datos se muestran vacíos y no se consideran cero.</p><svg v-if="plannedMonths" viewBox="0 0 580 210" role="img" :aria-label="'Comparación anual de ingresos y compromisos previstos para ' + plannedMonths + ' meses con plan'" class="projection-chart"><line x1="35" y1="180" x2="550" y2="180" stroke="#d8dfeb" /><line x1="35" y1="110" x2="550" y2="110" stroke="#edf0f5" /><line x1="35" y1="40" x2="550" y2="40" stroke="#edf0f5" /><g v-for="(point, i) in annual" :key="point.month"><template v-if="point.hasPlan"><rect :x="37 + i * 43" :y="180 - point.totals.income / annualMaximum * 140" width="14" :height="point.totals.income / annualMaximum * 140" rx="2" fill="#0753a2" /><rect :x="53 + i * 43" :y="180 - point.totals.target / annualMaximum * 140" width="14" :height="point.totals.target / annualMaximum * 140" rx="2" fill="#5b9b85" /></template><text :x="52 + i * 43" y="201" text-anchor="middle">{{ monthLabel(point.month).split(' ')[0] }}</text></g></svg><div v-if="plannedMonths" class="annual-legend"><span><i class="legend-income"></i>Ingresos previstos</span><span><i class="legend-target"></i>Gastos y reserva previstos</span></div><p v-else class="comparison-note">Todavía no hay meses planificados en este año.</p><q-expansion-item label="Ver detalle de los 12 meses" dense><div class="projection-table"><table><thead><tr><th>Mes</th><th>Ingresos</th><th>Gastos</th><th>Reserva</th><th>Balance libre</th><th>Reserva acumulada</th></tr></thead><tbody><tr v-for="point in annual" :key="point.month"><td>{{ monthLabel(point.month) }}</td><template v-if="point.hasPlan"><td>{{ money(point.totals.income) }}</td><td>{{ money(point.totals.expenses) }}</td><td>{{ money(point.totals.savings) }}</td><td>{{ money(point.totals.balance) }}</td><td>{{ money(point.cumulativeSavings) }}</td></template><td v-else colspan="5">Sin plan para este mes</td></tr></tbody></table></div><p class="comparison-note">El acumulado suma solo los meses que tienen plan; no es ahorro real.</p></q-expansion-item></article>
      <article v-if="section === 'inicio' && hasPlan" class="panel actual-categories"><div class="panel-heading"><div><h3>Tu plan y lo registrado</h3><p>Comparación para {{ monthLabel(month) }}.</p></div><q-icon name="compare_arrows" size="22px" /></div><div class="comparison"><div><span>Ingresos previstos</span><strong>{{ money(summary.income) }}</strong></div><div><span>Ingresos registrados</span><strong>{{ money(actuals.income) }}</strong></div><div><span>Gastos previstos</span><strong>{{ money(summary.expenses) }}</strong></div><div><span>Gastos registrados</span><strong>{{ money(actuals.expense) }}</strong></div><div><span>Saldo real al cierre del mes</span><strong>{{ money(actualClosingBalance) }}</strong></div></div><p class="comparison-note">El cierre incluye el saldo trasladado de movimientos anteriores. La reserva es un objetivo y no se suma a los gastos registrados. El saldo que hubiera antes de empezar a registrar en la aplicación no está incluido.</p></article></div>
      <article v-if="section === 'presupuestos'" class="panel plan-details">
        <div class="panel-heading"><div><h3>Conceptos del plan</h3><p>Importes mensuales previstos para {{ monthLabel(month) }}. Los grupos sin conceptos se calculan como cero.</p></div><q-btn unelevated no-caps color="primary" icon="add" label="Añadir concepto" :disable="loading || busy || !validMonth" @click="openNew()" /></div>
        <div class="detail-groups">
          <section v-for="group in groups" :key="group.value" class="detail-group">
            <div class="detail-header">
              <div><q-icon :name="group.icon" size="19px" /><strong>{{ group.label }}</strong></div>
              <q-btn flat dense round color="primary" icon="add" :aria-label="`Añadir ${group.label}`" @click="openNew(group.value)" />
            </div>
            <div v-for="line in group.lines" :key="line.id" class="detail-line">
              <span class="concept-label">
                <q-icon v-if="line.category" :name="line.category.icon" size="18px" />
                <span>{{ line.name }}
                  <small v-if="line.category && line.name !== line.category.name">{{ line.category.name }}</small>
                  <small v-else-if="group.kind && !line.category">Sin categoría</small>
                </span>
              </span>
              <strong class="detail-amount">{{ money(line.amount_cents) }}</strong>
              <q-btn flat round dense icon="edit" :aria-label="`Editar ${line.name}`" @click="edit(line)" />
              <q-btn flat round dense icon="delete_outline" :aria-label="`Eliminar ${line.name}`" @click="deleteLine = line" />
            </div>
            <template v-if="group.value === 'debt'">
              <div v-for="item in financingLines" :key="`financing-${item.id}`" class="detail-line"><span class="concept-label"><q-icon :name="categoryByKey.get(item.category_key)?.icon || 'credit_card'" size="18px" /><span>{{ item.name }}<small>Cuota estimada · Pagado {{ money(item.paidThisMonth) }}</small></span></span><strong class="detail-amount">{{ money(item.amount_cents) }}</strong></div>
              <p v-if="financingLines.length" class="detail-empty">Cuotas estimadas automáticamente. Revisa y retira cualquier concepto manual que represente la misma cuota para evitar duplicarla.</p>
              <div v-for="debt in debtProjections" :key="`debt-${debt.id}`" class="detail-line">
                <span class="concept-label"><span>{{ debt.creditor }}<small>Abonado {{ money(debt.paidThisMonth) }} · Pendiente {{ money(debt.projected) }}</small></span></span>
                <strong class="detail-amount">{{ money(debt.planned) }}</strong>
                <q-btn flat round dense icon="edit" :aria-label="`Editar cuota de ${debt.creditor}`" @click="selectDebt(debt.id); debtDialog = true" />
              </div>
              <p v-if="month !== currentMonth()" class="detail-empty">Las cuotas vinculadas se muestran en el mes actual.</p>
            </template>
            <p v-if="!group.lines.length && (group.value !== 'debt' || (!debtProjections.length && !financingLines.length))" class="detail-empty">Sin conceptos</p>
          </section>
        </div>
      </article>
    </template>
    <q-dialog v-model="dialog">
      <q-card class="plan-dialog">
        <q-card-section class="dialog-heading">
          <div><h3>{{ selectedLine ? 'Editar concepto' : 'Añadir concepto' }}</h3><p>Plan mensual de {{ monthLabel(month) }}.</p></div>
          <q-btn flat round dense icon="close" aria-label="Cerrar" @click="dialog = false" />
        </q-card-section>
        <q-card-section>
          <q-banner v-if="error" class="plan-error" role="alert" rounded>{{ error }}</q-banner>
          <div v-if="form.group === 'debt' && !selectedLine" class="q-mb-md">
            <q-btn outline no-caps color="primary" icon="link" label="Vincular deuda existente"
              @click="dialog = false; selectedDebt = null; debtAmount = ''; debtError = ''; debtDialog = true" />
            <p>O añade un concepto manual con el formulario.</p>
          </div>
          <q-form class="plan-form" @submit="save">
            <q-select :model-value="form.group" :options="PLAN_GROUPS" emit-value map-options outlined label="Tipo" @update:model-value="changeGroup" />
            <q-select v-if="form.group !== 'savings'" :model-value="form.category_key" :options="categoryOptions"
              option-value="key" option-label="name" emit-value map-options clearable outlined
              label="Categoría (opcional)" @update:model-value="changeCategory">
              <template #prepend><q-icon :name="selectedCategory?.icon || 'category'" /></template>
              <template #option="scope">
                <q-item v-bind="scope.itemProps">
                  <q-item-section avatar><q-icon :name="scope.opt.icon" /></q-item-section>
                  <q-item-section>{{ scope.opt.name }}</q-item-section>
                </q-item>
              </template>
              <template #no-option><q-item><q-item-section>No hay categorías para este tipo.</q-item-section></q-item></template>
            </q-select>
            <q-input v-model="conceptName" outlined label="Concepto" maxlength="150" required>
              <template v-if="selectedCategory?.elements?.length" #append>
                <q-btn-dropdown flat dense no-caps color="primary" label="Sugerencias" aria-label="Sugerencias de concepto" auto-close>
                  <q-list>
                    <q-item v-for="element in selectedCategory.elements" :key="element.key" clickable @click="conceptName = element.name">
                      <q-item-section avatar><q-icon :name="element.icon" /></q-item-section>
                      <q-item-section>{{ element.name }}</q-item-section>
                    </q-item>
                  </q-list>
                </q-btn-dropdown>
              </template>
            </q-input>
            <q-input v-model="form.amount" outlined inputmode="decimal" :label="`Importe mensual en ${house.currency}`" required hint="Hasta dos decimales" />
            <q-btn type="submit" unelevated no-caps color="primary" label="Guardar concepto" :loading="busy" />
          </q-form>
        </q-card-section>
      </q-card>
    </q-dialog>
    <q-dialog :model-value="!!deleteLine" @update:model-value="value => { if (!value) deleteLine = null }"><q-card class="plan-dialog"><q-card-section><h3>Eliminar concepto</h3><p>¿Quieres retirar «{{ deleteLine?.name }}» del plan de {{ monthLabel(month) }}?</p></q-card-section><q-card-actions align="right"><q-btn flat no-caps label="Cancelar" @click="deleteLine = null" /><q-btn flat no-caps color="negative" label="Eliminar" :loading="busy" @click="remove" /></q-card-actions></q-card></q-dialog>
  </section>
</template>

<style scoped>
.period-card { display: flex; justify-content: space-between; align-items: center; gap: 12px; padding: 10px 16px; margin-bottom: 12px; background: white; border: 1px solid #e4ebf1; border-radius: 14px; color: #64768a; font-size: 13px; }
.period-card :deep(.header-period-picker) { width: auto; min-width: 155px; margin-left: auto; }
.dashboard-visuals { display: grid; grid-template-columns: minmax(0, 2fr) minmax(250px, 1fr); gap: 16px; align-items: stretch; }
.dashboard-metrics { gap: 10px; }
.plan-stats.first-stats { gap: 10px; }
.plan-stats.first-stats article { padding: 13px 16px; gap: 5px; }
.plan-stats.first-stats strong { font-size: 19px; }
.first-stats { margin-bottom: 12px; }
@media (max-width: 900px) { .dashboard-visuals { grid-template-columns: minmax(0, 1fr); } }
.dashboard-metrics { display:grid; grid-template-columns:repeat(4,minmax(0,1fr)); gap:16px; }
@media(max-width:900px){.dashboard-metrics{grid-template-columns:repeat(2,minmax(0,1fr));}}
@media(max-width:420px){.dashboard-metrics{grid-template-columns:1fr;}}
.concept-label { display: flex; gap: 7px; align-items: center; min-width: 0; overflow-wrap: anywhere }
.concept-label .q-icon { color: #0753a2 }
.concept-label small { display: block; color: #637187; font-size: 11px }
.plan-form { grid-template-columns: minmax(0, 1fr) }
@media (max-width: 480px) {
  .detail-line { flex-wrap: wrap }
  .detail-line .concept-label { flex-basis: 100% }
  .detail-line .detail-amount { margin-right: auto }
}
.plan{margin-top:24px;color:#24354a}.plan-heading,.panel-heading{display:flex;align-items:start;justify-content:space-between;gap:20px}.plan-heading h2{font-size:23px;line-height:1.3;font-weight:800;margin:5px 0 0}.plan-heading p,.panel-heading p,.dialog-heading p,.plan-empty p{color:#6b7889;font-size:13px;line-height:1.55;margin:5px 0 0}.overline{font-size:10px;color:#61739a;letter-spacing:1px;font-weight:700}.plan-actions{display:flex;gap:10px;align-items:start}.plan-stats{display:grid;grid-template-columns:repeat(4,1fr);gap:14px;margin-top:18px}.plan-stats article,.panel{background:#fff;border:1px solid #e5eaf0;border-radius:14px;padding:21px}.plan-stats article{display:flex;flex-direction:column;gap:8px}.plan-stats span{font-size:12px;color:#6b7889}.plan-stats strong{font-size:21px;line-height:1.2;letter-spacing:-.4px}.plan-stats small{font-size:11px;color:#8a95a4}.plan-stats .featured{background:#173653;border-color:#173653;color:#fff}.plan-stats .featured span,.plan-stats .featured small{color:#d0dce7}.plan-grid{display:grid;grid-template-columns:1fr 1fr;gap:15px;margin-top:15px}.panel h3,.plan-dialog h3{font-size:16px;font-weight:800;margin:0}.panel-heading>.q-icon{color:#7e8ca0}.distribution{display:grid;gap:17px;margin-top:22px}.bar-row>div:first-child{display:flex;justify-content:space-between;gap:10px;font-size:12px}.bar-track{height:9px;border-radius:5px;background:#edf1f6;margin-top:8px;overflow:hidden}.bar-fill{height:100%;border-radius:5px}.comparison{margin-top:18px;display:grid;gap:12px}.comparison div{display:flex;justify-content:space-between;gap:10px;font-size:13px}.comparison-note{font-size:12px;line-height:1.5;color:#798595;margin:16px 0 0}.projection,.plan-details{margin-top:15px}.projection .panel-heading>strong{font-size:18px;color:#2f8065}.projection-chart{display:block;width:100%;max-height:210px;margin-top:12px;overflow:visible}.projection-chart text{font-size:10px;fill:#748294}.projection-table{overflow:auto}.projection-table table{min-width:650px}.projection-table td,.projection-table th{padding:10px 12px;font-size:11px;white-space:nowrap}.detail-groups{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:16px;margin-top:20px}.detail-group{border:1px solid #edf0f4;border-radius:10px;padding:12px}.detail-header,.detail-header>div,.detail-line{display:flex;align-items:center;gap:8px}.detail-header{justify-content:space-between;color:#425575}.detail-header strong{font-size:13px}.detail-line{padding:9px 0;border-top:1px solid #f0f2f5;font-size:12px}.detail-line span{flex:1}.detail-line .q-btn{font-size:10px}.detail-empty{font-size:12px;color:#9aa3af;margin:7px 0 0}.plan-empty{display:flex;align-items:start;gap:14px;padding:28px;margin-top:18px;background:#f1f6fb;border:1px solid #e3eaf2;border-radius:14px;color:#536b8f}.plan-empty strong{color:#28394e}.plan-error,.plan-notice{background:#fff0f0;color:#a53535;margin-top:15px}.plan-notice{background:#e6f5ec;color:#267654}.plan-dialog{width:450px;max-width:95vw;border-radius:15px;padding:10px}.dialog-heading{display:flex;justify-content:space-between}.plan-form{display:grid;gap:16px}.plan-dialog p{font-size:13px;color:#6b7889;margin:8px 0}.plan-dialog .plan-error{margin:0 0 16px}@media(max-width:900px){.plan-stats{grid-template-columns:repeat(2,1fr)}}@media(max-width:650px){.plan-heading{flex-direction:column}.plan-actions{width:100%;flex-wrap:wrap}.plan-grid,.detail-groups{grid-template-columns:1fr}.plan-stats{gap:9px}.plan-stats article,.panel{padding:17px}.plan-stats strong{font-size:18px}}
</style>

<style scoped>
.first-stats{margin-bottom:18px}.summary-heading{align-items:center}.summary-heading h2{margin:0}@media(max-width:650px){.summary-heading{flex-direction:row;align-items:center}.summary-heading .plan-actions{width:auto}}.summary-cards{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:15px}.summary-cards>article{min-width:0}@media(max-width:900px){.summary-cards{grid-template-columns:1fr}}.plan-insights,.actual-categories{margin-top:15px}.actual-fill{background:#0753a2}.adult-input{max-width:340px;margin-top:18px}.actual-empty{grid-template-columns:repeat(4,minmax(0,1fr))}.detail-amount{text-align:right;white-space:nowrap}.annual-legend{display:flex;gap:18px;flex-wrap:wrap;font-size:12px;color:#657488}.annual-legend span{display:flex;align-items:center;gap:6px}.annual-legend i{width:9px;height:9px;border-radius:2px}.legend-income{background:#0753a2}.legend-target{background:#5b9b85}@media(max-width:900px){.actual-empty{grid-template-columns:repeat(2,minmax(0,1fr))}}@media(max-width:650px){.actual-empty{grid-template-columns:1fr}}
</style>

<style scoped>
.plan-stats article, .panel {
  border-color: #dce8f2;
  box-shadow: 0 5px 20px rgba(15, 62, 105, .045);
  transition: box-shadow .22s ease, border-color .22s ease, transform .22s ease;
}
.plan-stats article.featured { background: #0756a3; border-color: #0756a3; }
.detail-group { background: #f8fbfd; border-color: #e2edf5; }
.detail-line { transition: background-color .2s ease; }
@media (hover: hover) {
  .plan-stats article:hover, .panel:hover { border-color: #bdd9ed; box-shadow: 0 9px 24px rgba(15, 62, 105, .09); transform: translateY(-2px); }
  .detail-line:hover { background: #edf7fc; }
}
@media (prefers-reduced-motion: reduce) {
  .plan-stats article, .panel, .detail-line { transition: none; }
  .plan-stats article:hover, .panel:hover { transform: none; }
}
@media (max-width: 650px) {
  .plan-details > .panel-heading { flex-direction: column; align-items: flex-start; gap: 12px; }
  .plan-details > .panel-heading > .q-btn { align-self: flex-start; min-height: 40px; max-width: 100%; }
}
</style>

<style scoped>
@media (max-width: 600px) {
  .dashboard-metrics, .dashboard-planned { grid-template-columns: repeat(4, minmax(0, 1fr)) !important; grid-auto-rows: 1fr; gap: 6px !important; }
  .dashboard-metrics :deep(.metric-card), .dashboard-planned article { min-width: 0; height: 100%; padding: 9px 6px !important; gap: 4px; }
  .dashboard-metrics :deep(.metric-icon), .dashboard-metrics :deep(small), .dashboard-planned small { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  .dashboard-metrics :deep(.metric-card > span), .dashboard-planned article > span { min-height: 2.6em; font-size: 10px; line-height: 1.3; overflow-wrap: anywhere; }
  .dashboard-metrics :deep(.metric-card > strong), .plan-stats.first-stats.dashboard-planned article > strong { font-size: 11px; line-height: 1.25; letter-spacing: 0; overflow-wrap: anywhere; }
}
</style>
