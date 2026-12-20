<script setup>
import { dismissNotice } from './dismissNotice.js'
import { computed, onMounted, onUnmounted, reactive, ref, watch } from 'vue'
import HouseProfile from './HouseProfile.vue'
import ElectricityEstimate from './ElectricityEstimate.vue'
import FinancialPlan from './FinancialPlan.vue'
import DashboardActivity from './DashboardActivity.vue'
import DashboardAccounts from './DashboardAccounts.vue'
import DashboardObligations from './DashboardObligations.vue'
import BudgetCategories from './BudgetCategories.vue'
import MovementForm from './MovementForm.vue'
import Loans from './Loans.vue'
import Financings from './Financings.vue'
import LoanReminders from './LoanReminders.vue'
import FloatingMovement from './FloatingMovement.vue'
import ModuleHelp from './ModuleHelp.vue'
import { currencyFlag } from './currencies.js'
import MonthPicker from './MonthPicker.vue'

const props = defineProps({ api: { type: Function, required: true }, userId: { type: [String, Number], required: true }, section: { type: String, default: 'inicio' }, selectedHouseId: { type: [String, Number], default: null } })
const emit = defineEmits(['show-debts', 'show-loans', 'show-financings', 'show-movements', 'show-accounts', 'update:selectedHouseId'])
const sections = {
  inicio: ['Resumen financiero', 'Consulta de forma rápida la situación financiera de tu hogar.'],
  movimientos: ['Movimientos', 'Consulta y registra ingresos y gastos.'],
  presupuestos: ['Presupuestos', 'Planifica tus gastos por categoría y mes.'],
  prestamos: ['Préstamos realizados', 'Controla los importes prestados, abonos y vencimientos.'],
  deudas: ['Deudas', 'Consulta a quién debes, cuánto te queda por pagar y cuándo vence cada deuda.'],
  financiamientos: ['Financiamientos', 'Controla las compras y servicios financiados y sus pagos.'],
  casas: ['Casas', 'Gestiona los datos, ubicación y monedas de tus casas.']
}
const heading = computed(() => sections[props.section] ?? sections.inicio)
const houses = ref([]), transactions = ref([]), budgets = ref([])
const selected = computed({ get: () => props.selectedHouseId, set: value => emit('update:selectedHouseId', value) })
const catalog = ref([])
const countries = ref([])
const currencyCatalog = ref([])
const busy = ref(false), error = ref(''), message = ref(''), dialog = ref('')
const loadingHouses = ref(true), housesLoaded = ref(false), loadingHouse = ref(false), houseReady = ref(false), houseError = ref('')
let houseLoadVersion = 0
let movementVersion = 0
const houseForm = reactive({ name: '', currency: '', country_code: null })
const houseCountry = computed(() => countries.value.find(c => c.code === houseForm.country_code))
const currencyOptions = computed(() => currencyCatalog.value.map(c => ({ label: `${c.code} — ${c.name}`, value: c.code, flag: currencyFlag(c.code) })))
const selectedMovement = ref(null)
const planLines = ref([])
const dialogTitle = computed(() => {
  if (dialog.value === 'house') return 'Nueva casa'
  if (dialog.value === 'delete') return 'Eliminar movimiento'
  return selectedMovement.value ? 'Editar movimiento' : 'Registrar movimiento'
})
const today = new Date()
const planMonth = ref(`${today.getFullYear()}-${String(today.getMonth() + 1).padStart(2, '0')}`)
const activeHouse = computed(() => houses.value.find(h => h.id === selected.value))
const currency = value => `${activeHouse.value?.currency || ''} ${(value / 100).toLocaleString('es-VE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`
const moneyIn = (value, code) => `${code} ${(value / 100).toLocaleString('es-VE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`
function movementEquivalents(transaction) {
  const original = transaction.original_currency || activeHouse.value.currency
  return (activeHouse.value.currencies || [activeHouse.value.currency]).filter(code => code !== original).map(code => {
    const snapshot = (transaction.equivalents || []).find(item => item.currency === code)
    const value = snapshot?.amount_cents ?? (code === activeHouse.value.currency ? transaction.amount_cents : null)
    return { code, value }
  })
}

async function run(action) {
  busy.value = true; error.value = ''; message.value = ''
  try { await action() } catch (e) { error.value = e.message } finally { busy.value = false }
}
function openDialog(name, transaction = null) {
  error.value = ''; message.value = ''
  selectedMovement.value = transaction
  dialog.value = name
}
function closeDialog() {
  if (busy.value) return
  error.value = ''
  dialog.value = ''
}
async function loadHouses() {
  houses.value = (await props.api('/houses')).houses
  const savedHouseId = Number(window.localStorage.getItem(`finance-house-${props.userId}`))
  if (!houses.value.some(h => h.id === selected.value)) {
    selected.value = houses.value.find(h => h.id === savedHouseId)?.id ?? houses.value[0]?.id ?? null
  }
}
async function loadHouse() {
  const version = ++houseLoadVersion
  movementVersion++
  houseReady.value = false; houseError.value = ''
  transactions.value = []; budgets.value = []; planLines.value = []
  if (!selected.value) { loadingHouse.value = false; return }
  const id = selected.value
  loadingHouse.value = true
  try {
    const [data, budgetData] = await Promise.all([
      props.api(`/houses/${id}/transactions`),
      props.api(`/houses/${id}/budgets`)
    ])
    if (version !== houseLoadVersion || selected.value !== id) return
    transactions.value = data.transactions; budgets.value = budgetData.budgets
    houseReady.value = true
  } catch (e) {
    if (version === houseLoadVersion && selected.value === id) houseError.value = `No se pudieron cargar los datos de esta casa. ${e.message}`
  } finally {
    if (version === houseLoadVersion) loadingHouse.value = false
  }
}
async function loadInitial() {
  loadingHouses.value = true; error.value = ''
  try {
    const [catalogData, countryData, currencyData] = await Promise.all([props.api('/catalog'), props.api('/countries'), props.api('/currencies')]); catalog.value = catalogData.categories; countries.value = countryData.countries; currencyCatalog.value = currencyData.currencies
    await loadHouses(); housesLoaded.value = true
    if (selected.value && houseLoadVersion === 0) await loadHouse()
  } catch (e) { error.value = `No se pudo cargar la información inicial. ${e.message}` }
  finally { loadingHouses.value = false }
}
async function createHouse() { await run(async () => {
  const data = await props.api('/houses', { method: 'POST', body: JSON.stringify({ ...houseForm, currency: houseCountry.value?.local_currency || houseForm.currency }) })
  await loadHouses(); selected.value = data.house.id; houseForm.name = ''; dialog.value = ''; message.value = 'Casa creada.'
}) }
async function deleteHouse(house) {
  if (!house?.is_owner || busy.value) return
  const confirmed = window.confirm(`¿Eliminar la casa «${house.name}» y todos sus datos financieros? Esta acción no se puede deshacer.`)
  if (!confirmed) return
  await run(async () => {
    await props.api(`/houses/${house.id}`, { method: 'DELETE' })
    houses.value = houses.value.filter(item => item.id !== house.id)
    if (selected.value === house.id) selected.value = houses.value[0]?.id ?? null
    message.value = `La casa «${house.name}» y sus datos fueron eliminados.`
  })
}
async function saveMovement(payload, tracking = null) {
  if (busy.value) return
  await run(async () => {
    const id = selectedMovement.value?.id
    const resource = tracking ? (payload.kind === 'income' ? 'debts' : 'loans') : 'transactions'
    const { transaction } = await props.api(`/houses/${selected.value}/${resource}${id ? `/${id}` : ''}`, {
      method: id ? 'PUT' : 'POST', body: JSON.stringify({ ...payload, ...tracking })
    })
    updateTransaction(transaction)
    dialog.value = ''
    if (resource === 'debts') message.value = 'Ingreso y deuda registrados.'
    else if (resource === 'loans') message.value = 'Préstamo y movimiento registrados.'
    else message.value = id ? 'Movimiento actualizado.' : 'Movimiento registrado.'
  })
}
async function deleteMovement() {
  if (busy.value) return
  await run(async () => {
    const id = selectedMovement.value.id
    await props.api(`/houses/${selected.value}/transactions/${id}`, { method: 'DELETE' })
    movementVersion++
    transactions.value = transactions.value.filter(t => t.id !== id)
    dialog.value = ''
    message.value = 'Movimiento eliminado.'
  })
}
function updateBudget(budget) {
  if (budget.house_id !== selected.value) return
  budgets.value = [budget, ...budgets.value.filter(existing => existing.id !== budget.id)]
}
function movementElement(t) { return catalog.value.find(c => c.kind === t.kind && c.name === t.category)?.elements.find(e => e.key === t.element_key) }
watch(selected, () => { message.value = ''; void loadHouse() }, { flush: 'sync' })
watch(selected, id => {
  const key = `finance-house-${props.userId}`
  if (id === null) window.localStorage.removeItem(key)
  else window.localStorage.setItem(key, String(id))
}, { flush: 'sync' })
watch(() => props.section, async section => {
  message.value = ''
  if (!housesLoaded.value || !sections[section]) return
  try {
    const [catalogData, countryData] = await Promise.all([props.api('/catalog'), props.api('/countries')])
    catalog.value = catalogData.categories
    countries.value = countryData.countries
    await loadHouse()
  }
  catch (e) { error.value = `No se pudieron actualizar los nomencladores. ${e.message}` }
})
function updateHouse(house) { houses.value = houses.value.map(current => current.id === house.id ? house : current); message.value = 'Datos de la casa actualizados.' }
function updateTransaction(transaction) {
  if (transaction.house_id !== selected.value) return
  const version = ++movementVersion
  transactions.value = [transaction, ...transactions.value.filter(t => t.id !== transaction.id)]
    .sort((a, b) => b.occurred_on.localeCompare(a.occurred_on) || b.id - a.id)
  if (transaction.debt_id || transaction.loan_id || transaction.financing_id) void refreshTransactions(transaction.house_id, version)
}
async function refreshTransactions(houseId, version) {
  try {
    const data = await props.api(`/houses/${houseId}/transactions`)
    if (selected.value === houseId && movementVersion === version) transactions.value = data.transactions
  } catch (e) {
    if (selected.value === houseId) error.value = `No se pudieron actualizar las equivalencias de los movimientos. ${e.message}`
  }
}
function removeTransaction(id) {
  movementVersion++
  transactions.value = transactions.value.filter(transaction => transaction.id !== id)
}
function unlinkDebt(id) {
  for (const transaction of transactions.value) {
    if (transaction.debt_id === id) transaction.debt_id = null
  }
}
function unlinkLoan(id) {
  for (const transaction of transactions.value) {
    if (transaction.loan_id === id) transaction.loan_id = null
  }
}
function refreshHouseAccess() {
  void loadHouses().catch(e => { error.value = e.message })
}
onMounted(() => {
  window.addEventListener('house-access-updated', refreshHouseAccess)
  void loadInitial()
})
onUnmounted(() => window.removeEventListener('house-access-updated', refreshHouseAccess))
dismissNotice(message)
</script>

<template>
  <div class="finance">
    <teleport v-if="['inicio', 'movimientos', 'presupuestos', 'prestamos', 'deudas', 'financiamientos', 'casas'].includes(section)" to="#module-heading-target">
      <div><h1 id="finance-page-title">{{ heading[0] }}</h1><p>{{ heading[1] }}</p></div>
    </teleport>
    <div class="finance-top">
      <ModuleHelp :key="section" :module="section" />
    </div>
    <q-banner v-if="error && !dialog" class="message error-message" role="alert" rounded>{{ error }}</q-banner><q-banner v-if="message" class="message success-message" role="status" rounded>{{ message }}</q-banner>
    <div v-if="loadingHouses" class="finance-empty" role="status">Cargando casas...</div>
    <div v-else-if="!housesLoaded" class="finance-empty"><p>No se pudo obtener la lista de casas.</p><q-btn flat no-caps color="primary" label="Reintentar" @click="loadInitial" /></div>
    <div v-else-if="houses.length" class="house-actions"><teleport to="#house-selector-target"><q-select v-model="selected" :options="houses.map(h => ({ label: h.name, value: h.id }))" emit-value map-options outlined dense class="toolbar-house-select" aria-label="Casa seleccionada" :disable="busy || !!dialog"><template #prepend><q-icon name="home_work" /></template></q-select></teleport></div>
    <div v-else class="finance-empty"><q-icon name="home_work" size="32px" /><h2>Aún no tienes casas disponibles</h2><p>Crea una casa para empezar a organizar sus ingresos, gastos y presupuestos.</p><q-btn unelevated no-caps class="primary-button" icon="add_home" label="Crear mi primera casa" @click="openDialog('house')" /></div>
    <q-card v-if="section === 'casas' && houses.length" flat bordered class="houses-directory">
      <q-card-section class="directory-heading"><div><h2>Datos de las casas</h2><p>{{ houses.length }} {{ houses.length === 1 ? 'casa disponible' : 'casas disponibles' }} para configurar.</p></div><q-btn outline no-caps color="primary" icon="add_home" label="Nueva casa" :disable="loadingHouses || !housesLoaded || busy" @click="openDialog('house')" /></q-card-section>
      <q-list separator>
        <q-item v-for="house in houses" :key="house.id" class="directory-row">
          <q-item-section avatar><q-icon name="home" color="primary" /></q-item-section>
          <q-item-section><q-item-label class="directory-name">{{ house.name }}</q-item-label><q-item-label caption>{{ [house.location_label, house.country_code, house.currency].filter(Boolean).join(' · ') || 'Sin ubicación indicada' }}</q-item-label></q-item-section>
          <q-item-section side><q-btn-dropdown outline no-caps color="primary" label="Configurar" icon="settings" :disable="busy || !!dialog">
            <q-list><q-item clickable v-close-popup @click="selected = house.id"><q-item-section avatar><q-icon name="tune" /></q-item-section><q-item-section><q-item-label>Abrir configuración</q-item-label></q-item-section></q-item></q-list>
          </q-btn-dropdown></q-item-section>
        </q-item>
      </q-list>
    </q-card>
    <div v-if="activeHouse && loadingHouse" class="finance-empty" role="status">Cargando los datos de {{ activeHouse.name }}...</div>
    <div v-else-if="activeHouse && houseError" class="finance-empty"><p role="alert">{{ houseError }}</p><q-btn flat no-caps color="primary" label="Reintentar" @click="loadHouse" /></div>
    <template v-if="activeHouse && section === 'casas'">
      <HouseProfile :house="activeHouse" :countries="countries" :currency-catalog="currencyCatalog" :api="api" @updated="updateHouse" @delete="deleteHouse" />
      <ElectricityEstimate :house="activeHouse" />
    </template>
    <template v-if="activeHouse && houseReady">
      <FinancialPlan v-show="['inicio', 'presupuestos'].includes(section)" v-model:month="planMonth" v-model:lines="planLines"
        :api="api" :house="activeHouse" :catalog="catalog" :transactions="transactions" :section="section">
        <template #period><MonthPicker v-model="planMonth" class="header-period-picker" /></template>
        <template #expense-breakdown>
          <DashboardActivity view="breakdown" :transactions="transactions" :month="planMonth" :currency="activeHouse.currency" />
        </template>
        <template #after-panorama>
          <LoanReminders v-if="section === 'inicio'" :api="api" :house="activeHouse" @open="emit('show-loans')" />
          <div class="dashboard-extra">
            <DashboardActivity class="dashboard-recent" view="recent" :transactions="transactions" :month="planMonth" :currency="activeHouse.currency" @show-movements="emit('show-movements')" />
            <DashboardAccounts :api="api" :house-id="activeHouse.id" @show-accounts="emit('show-accounts')" />
            <DashboardObligations :api="api" :house="activeHouse" @show-debts="emit('show-debts')" @show-loans="emit('show-loans')" @show-financings="emit('show-financings')" />
          </div>
        </template>
        <template #default="{ lines }">
          <BudgetCategories :api="api" :house="activeHouse" :month="planMonth" :catalog="catalog"
            :transactions="transactions" :budgets="budgets" :lines="lines" :compact="section === 'inicio'"
            @saved="updateBudget" />
        </template>
      </FinancialPlan>
      <Loans v-if="section === 'prestamos' || section === 'deudas'" :key="section" :debts="section === 'deudas'"
        :api="api" :house="activeHouse" :catalog="catalog" :budgets="budgets" :plan-lines="planLines"
        @payment-saved="updateTransaction" @payment-removed="removeTransaction"
        @debt-removed="unlinkDebt" @loan-removed="unlinkLoan" />
      <Financings v-if="section === 'financiamientos'" :api="api" :house="activeHouse" :catalog="catalog" @payment-saved="updateTransaction" @payment-removed="removeTransaction" />
      <div v-show="section === 'movimientos'" class="table-card">
        <div class="table-heading">
          <div><h2>Movimientos</h2><p>Historial de {{ activeHouse.name }}</p></div>
          <div class="movement-heading-actions"><q-badge class="count-badge">{{ transactions.length }} registros</q-badge><q-btn unelevated no-caps class="primary-button" icon="add" label="Registrar movimiento" :disable="!houseReady || busy" @click="openDialog('movement')" /></div>
        </div>
        <div class="table-scroll">
          <table class="movements">
            <thead><tr><th>DESCRIPCIÓN</th><th>CATEGORÍA</th><th>FECHA</th><th>IMPORTE</th><th>ACCIONES</th></tr></thead>
            <tbody>
              <tr v-for="t in transactions" :key="t.id">
                <td><strong>{{ t.description }}</strong><span class="movement-kind">{{ t.kind === 'income' ? 'Ingreso' : 'Gasto' }}</span></td>
                <td>
                  <q-icon v-if="movementElement(t)" :name="movementElement(t).icon" size="18px" class="catalog-icon" />
                  {{ t.category }}<span v-if="movementElement(t)" class="movement-kind">{{ movementElement(t).name }}</span>
                </td>
                <td>{{ t.occurred_on }}</td>
                <td :class="t.kind === 'income' ? 'income' : 'expense'">
                  {{ t.kind === 'income' ? '+' : '−' }} {{ moneyIn(t.original_amount_cents ?? t.amount_cents, t.original_currency || activeHouse.currency) }}
                  <template v-if="activeHouse.multicurrency || (t.original_currency && t.original_currency !== activeHouse.currency)">
                    <span v-for="equivalent in movementEquivalents(t)" :key="equivalent.code" class="movement-kind">{{ equivalent.value === null ? `${equivalent.code}: sin equivalencia histórica` : `Equivalente: ${moneyIn(equivalent.value, equivalent.code)}` }}</span>
                  </template>
                </td>
                <td v-if="t.financing_id" class="movement-actions">
                  <q-btn flat no-caps color="primary" icon="link" label="Financiamientos" @click="emit('show-financings')"><q-tooltip>Gestiona este pago en Financiamientos.</q-tooltip></q-btn>
                </td>
                <td v-else-if="t.debt_id" class="movement-actions">
                  <q-btn flat no-caps color="primary" icon="link" label="Deudas" @click="emit('show-debts')">
                    <q-tooltip>Movimiento vinculado a una deuda. Gestiona el seguimiento en Deudas.</q-tooltip>
                  </q-btn>
                </td>
                <td v-else-if="t.loan_id" class="movement-actions">
                  <q-btn flat no-caps color="primary" icon="link" label="Préstamos" @click="emit('show-loans')">
                    <q-tooltip>Movimiento vinculado a un préstamo. Gestiona el seguimiento en Préstamos.</q-tooltip>
                  </q-btn>
                </td>
                <td v-else class="movement-actions">
                  <q-btn flat round icon="edit" color="primary" :aria-label="`Editar ${t.description}`"
                    :disable="busy" @click="openDialog('movement', t)"><q-tooltip>Editar</q-tooltip></q-btn>
                  <q-btn flat round icon="delete_outline" color="negative" :aria-label="`Eliminar ${t.description}`"
                    :disable="busy" @click="openDialog('delete', t)"><q-tooltip>Eliminar</q-tooltip></q-btn>
                </td>
              </tr>
              <tr v-if="!transactions.length"><td colspan="5" class="empty">Todavía no hay movimientos. Registra el primero para ver tu balance.</td></tr>
            </tbody>
          </table>
        </div>
      </div>
    </template>
    <FloatingMovement v-if="houses.length" :user-id="userId" :disabled="!houseReady || busy || !!dialog" @add="openDialog('movement')" />
    <q-dialog :model-value="!!dialog" :persistent="busy" aria-labelledby="finance-dialog-title"
      @update:model-value="value => { if (!value) closeDialog() }">
      <q-card class="dialog-card">
        <q-card-section class="dialog-header">
          <div>
            <div class="card-kicker">{{ dialog === 'house' ? 'ESPACIOS' : 'MOVIMIENTOS' }}</div>
            <h2 id="finance-dialog-title">{{ dialogTitle }}</h2>
            <p v-if="dialog === 'house'">Cada casa tendrá sus propios movimientos y accesos.</p>
            <p v-else>{{ activeHouse?.name }}</p>
          </div>
          <q-btn flat round dense icon="close" aria-label="Cerrar ventana" :disable="busy" @click="closeDialog" />
        </q-card-section>
        <q-card-section>
          <q-banner v-if="error" class="dialog-error" role="alert" rounded>{{ error }}</q-banner>
          <q-form v-if="dialog === 'house'" class="form-stack" @submit="createHouse">
            <label>Nombre<q-input aria-label="Nombre de la casa" v-model="houseForm.name" outlined maxlength="100" required /></label>
            <q-select v-model="houseForm.country_code" :options="countries.map(c => ({ label: c.name, value: c.code }))" emit-value map-options outlined label="País de residencia" :rules="[value => !!value || 'Selecciona un país']" hint="La selección automática de moneda está disponible para España y Cuba." />
            <q-input v-if="houseCountry?.local_currency" :model-value="houseCountry.local_currency" outlined readonly label="Moneda local principal" hint="Se determina según el país seleccionado."><template v-if="currencyFlag(houseCountry.local_currency)" #prepend><img :src="currencyFlag(houseCountry.local_currency)" class="flag-input" alt="" /></template></q-input>
            <q-select v-else v-model="houseForm.currency" :options="currencyOptions" emit-value map-options outlined label="Moneda local" :rules="[value => !!value || 'Selecciona una moneda']" hint="Solo se pueden usar monedas registradas en Nomencladores → Monedas."><template #option="scope"><q-item v-bind="scope.itemProps"><q-item-section v-if="scope.opt.flag" avatar><img :src="scope.opt.flag" class="flag-option" alt="" /></q-item-section><q-item-section>{{ scope.opt.label }}</q-item-section></q-item></template></q-select>
            <q-btn type="submit" unelevated no-caps class="primary-button" label="Crear casa" :loading="busy" />
          </q-form>
          <MovementForm v-else-if="dialog === 'movement'" :transaction="selectedMovement" :house="activeHouse"
            :catalog="catalog" :budgets="budgets" :plan-lines="planLines" :busy="busy" @save="saveMovement" />
          <template v-else-if="dialog === 'delete'">
            <strong class="delete-description">{{ selectedMovement.description }}</strong>
            <p>{{ selectedMovement.occurred_on }} · {{ currency(selectedMovement.amount_cents) }}</p>
            <p>¿Quieres eliminar este movimiento? Esta acción no se puede deshacer.</p>
            <q-card-actions align="right" class="q-mt-md">
              <q-btn flat no-caps label="Cancelar" autofocus :disable="busy" @click="closeDialog" />
              <q-btn unelevated no-caps color="negative" label="Eliminar" :loading="busy" @click="deleteMovement" />
            </q-card-actions>
          </template>
        </q-card-section>
      </q-card>
    </q-dialog>
  </div>
</template>

<style scoped>
.movement-heading-actions { display: flex; align-items: center; justify-content: flex-end; flex-wrap: wrap; gap: 10px; }
.dashboard-extra { display: grid; grid-template-columns: minmax(0, 1.4fr) repeat(2, minmax(0, 1fr)); gap: 12px; margin-top: 12px; align-items: stretch; }
.dashboard-recent { margin-top: 0 !important; }
.dashboard-extra :deep(.obligations) { margin-top: 0; }
@media (max-width: 1100px) { .dashboard-extra { grid-template-columns: repeat(2, minmax(0, 1fr)); } .dashboard-recent { grid-column: 1 / -1; } }
@media (max-width: 700px) { .dashboard-extra { grid-template-columns: 1fr; } .dashboard-recent { grid-column: auto; } }
.finance-top { align-items: center; }
.finance-top h1 { margin: 0; font-size: 23px; line-height: 1.3; letter-spacing: 0; color: #24354a; }
.header-period-picker { flex: 0 0 184px; width: 184px; margin-left: auto; }
@media(max-width:650px) { .finance-top { flex-direction: row; align-items: center; flex-wrap: wrap; } }
.toolbar-house-select { min-width: 150px; max-width: min(220px, 38vw); color: #24354a; background: white; border-radius: 8px; }
@media(max-width:600px) { .toolbar-house-select { width: 100%; max-width: 120px; min-width: 0; } }
.house-actions { display: flex; justify-content: flex-end; }
.house-actions:empty { display: none; }
.houses-directory { margin-top: 22px; border-color: #dce8f1; border-radius: 15px; overflow: hidden; }
.directory-heading { display: flex; justify-content: space-between; align-items: center; gap: 14px; }
.directory-heading h2 { margin: 0; color: #24354a; font-size: 17px; font-weight: 800; }
.directory-heading p { margin: 5px 0 0; color: #65768a; font-size: 13px; }
.directory-row { min-height: 70px; }
.directory-name { color: #26364a; font-weight: 700; }
.houses-directory + .finance-empty { margin-top: 20px; }
@media(max-width:600px) { .directory-row { padding: 10px 12px; } }
.movement-actions, .movements td:nth-child(3), .movements td:nth-child(4) { white-space: nowrap }
.movements td:first-child, .delete-description { overflow-wrap: anywhere; white-space: normal }
@media (max-width: 750px) {
  .movements { min-width: 0; display: block }
  .movements thead { position: absolute; clip-path: inset(50%); width: 1px; height: 1px; overflow: hidden }
  .movements tbody { display: block }
  .movements tbody tr { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 8px; padding: 16px; border-top: 1px solid #edf0f5 }
  .movements td { padding: 0; border: 0; white-space: normal; overflow-wrap: anywhere }
  .movements td:nth-child(2) { grid-column: 1; grid-row: 2 }
  .movements td:nth-child(3) { grid-column: 1; grid-row: 3; color: #667085 }
  .movements td:nth-child(4) { grid-column: 2; grid-row: 1; text-align: right }
  .movement-actions { grid-column: 2; grid-row: 2 / 4; align-self: center; text-align: right }
  .movements td.empty { grid-column: 1 / -1 }
}
.finance-top{display:flex;justify-content:space-between;align-items:end;gap:20px}.finance-top+.message{margin-top:24px}.house-bar{display:flex;align-items:center;justify-content:space-between;gap:20px;margin-top:35px;padding:20px 24px;border:1px solid #e8ebf1;background:#fff;border-radius:14px}.small-label,.finance-stats span{font-size:10px;letter-spacing:1px;font-weight:700;color:#9098aa}.house-select{min-width:200px;font-size:17px;font-weight:700}.finance-stats{display:grid;grid-template-columns:repeat(3,1fr);gap:16px;margin-top:18px}.finance-stats article{background:white;border:1px solid #e9ebf1;border-radius:14px;padding:24px;display:flex;flex-direction:column;gap:10px}.finance-stats strong{font:800 26px Manrope,sans-serif;color:#252b3a}.finance-stats small{color:#9aa1af}.finance-stats .balance{background:#525fcf;border-color:#525fcf}.finance-stats .balance span,.finance-stats .balance strong,.finance-stats .balance small{color:white}.finance-empty{margin-top:35px;padding:45px;border:1px solid #e9ebf1;background:white;border-radius:16px;color:#6672d4}.finance-empty h2{font-size:20px;color:#252937;margin-top:15px}.finance-empty p{color:#8b92a1;margin-top:8px}.movement-kind{display:block;font-size:11px;color:#99a0ae;margin-top:4px}.income{color:#17875e;font-weight:700}.expense{color:#d16a5a;font-weight:700}.member-content{padding:0 27px 25px}.member-add{display:flex;gap:10px;max-width:550px}.member-select{flex:1}.member-row{display:flex;justify-content:space-between;align-items:center;border-top:1px solid #f0f1f5;margin-top:14px;padding-top:14px}.member-hint{color:#929aaa;font-size:13px;margin-top:16px}@media(max-width:650px){.finance-top,.house-bar{align-items:stretch;flex-direction:column}.finance-stats{grid-template-columns:1fr}.member-add{flex-direction:column}}
</style>

<style scoped>
.catalog-groups{display:grid;grid-template-columns:1fr 1fr;gap:24px;padding:0 27px 24px}.catalog-groups h3{font-size:13px;line-height:1.4;font-weight:700;margin:0 0 8px;color:#555f76}.catalog-elements{padding:5px 8px 12px 38px}.catalog-elements .q-chip{background:#f3f4fb;color:#495375}.catalog-icon{color:#5d69cb}@media(max-width:650px){.catalog-groups{grid-template-columns:1fr}}.flag-input{width:24px;height:16px;border-radius:2px;display:block}.flag-option{width:22px;height:15px;border-radius:2px;display:block}
</style>

<style scoped>
@media (max-width: 650px) {
  .finance-top .header-period-picker { flex: 0 0 auto; width: auto; min-width: 150px; align-self: flex-start; margin-left: 0; }
}
</style>
