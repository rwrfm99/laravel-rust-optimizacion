<script setup>
import { computed, ref, useId, watch } from 'vue'
import { cashFlowDays, smoothCashPath } from './cashFlow.js'

const props = defineProps({
  transactions: { type: Array, default: () => [] },
  month: { type: String, required: true },
  currency: { type: Function, required: true }
})

const months = ref(1)
const active = ref(null)
const hovered = ref(null)
const pointerPosition = ref(null)
const gradientId = useId().replace(/[^a-zA-Z0-9_-]/g, '')
const days = computed(() => cashFlowDays(props.transactions, props.month, Number(months.value)))
const activeData = computed(() => days.value.find(day => day.date === active.value))
const hoveredIndex = computed(() => days.value.findIndex(day => day.date === hovered.value))
const hoveredData = computed(() => days.value[hoveredIndex.value])
const totalIncome = computed(() => days.value.reduce((sum, day) => sum + day.income, 0))
const totalExpense = computed(() => days.value.reduce((sum, day) => sum + day.expense, 0))
const hasMovements = computed(() => days.value.some(day => day.incomes.length || day.expenses.length))
watch([() => props.month, months], () => { active.value = null; hovered.value = null; pointerPosition.value = null })

const width = 1000, height = 300, left = 55, right = 16, top = 20, bottom = 42
const plotWidth = width - left - right, plotHeight = height - top - bottom
const maxAmount = computed(() => Math.max(1, ...days.value.map(day => Math.max(day.income, day.expense, day.balance))))
const minAmount = computed(() => Math.min(0, ...days.value.map(day => day.balance)))
const x = index => left + index / Math.max(1, days.value.length - 1) * plotWidth
const y = amount => top + 6 + (maxAmount.value - amount) / (maxAmount.value - minAmount.value) * (plotHeight - 12)
const paths = computed(() => {
  const series = kind => {
    const line = smoothCashPath(days.value.map((day, index) => ({ x: x(index), y: y(day[kind]) })))
    return { line, area: `${line} L ${x(days.value.length - 1)} ${y(0)} L ${x(0)} ${y(0)} Z` }
  }
  return { income: series('income'), expense: series('expense'), balance: smoothCashPath(days.value.map((day, index) => ({ x: x(index), y: y(day.balance) }))) }
})
const labels = computed(() => {
  const last = days.value.length - 1
  const count = Math.min(7, last)
  return Array.from({ length: count + 1 }, (_, i) => {
    const index = Math.round(i * last / count)
    const [year, month, day] = days.value[index].date.split('-').map(Number)
    const date = new Date(0)
    date.setFullYear(year, month - 1, day)
    return { index, text: new Intl.DateTimeFormat('es-ES', { day: 'numeric', month: 'short' }).format(date) }
  })
})
function shortAmount(cents) {
  const amount = cents / 100
  const absolute = Math.abs(amount)
  if (absolute >= 1000000) return `${new Intl.NumberFormat('es-ES', { maximumFractionDigits: 1 }).format(amount / 1000000)} M`
  if (absolute >= 1000) return `${new Intl.NumberFormat('es-ES', { maximumFractionDigits: 1 }).format(amount / 1000)} k`
  return new Intl.NumberFormat('es-ES', { maximumFractionDigits: 2 }).format(amount)
}
function toggle(day) {
  if (day.incomes.length || day.expenses.length) active.value = active.value === day.date ? null : day.date
}
function followPointer(event, day) {
  hovered.value = day.date
  const bounds = event.currentTarget.closest('.dcc-chart-inner').getBoundingClientRect()
  pointerPosition.value = {
    x: Math.max(110, Math.min(event.clientX - bounds.left, bounds.width - 110)),
    y: Math.max(120, event.clientY - bounds.top - 8)
  }
}
function focusDay(event, day, index) {
  hovered.value = day.date
  const chartWidth = event.currentTarget.closest('.dcc-chart-inner').getBoundingClientRect().width
  pointerPosition.value = { x: Math.max(110, Math.min(x(index) / width * chartWidth, chartWidth - 110)), y: 220 }
}
const tooltipStyle = computed(() => pointerPosition.value
  ? { left: `${pointerPosition.value.x}px`, top: `${pointerPosition.value.y}px` }
  : {})
</script>

<template>
  <article class="dcc-panel">
    <header class="dcc-header">
      <div>
        <h3>Flujo de efectivo</h3>
        <p>Ingresos y gastos registrados por día · {{ days[0].date }} al {{ days[days.length - 1].date }}</p>
      </div>
      <label class="dcc-period">
        <span class="sr-only">Período del gráfico</span>
        <select v-model="months" aria-label="Período del gráfico">
          <option :value="1">Mes seleccionado</option>
          <option :value="3">3 meses</option>
          <option :value="6">6 meses</option>
          <option :value="12">12 meses</option>
        </select>
      </label>
    </header>

    <div class="dcc-content">
      <div class="dcc-totals" aria-label="Totales del período seleccionado">
        <div><span>Ingresos</span><strong>{{ currency(totalIncome) }}</strong></div>
        <div><span>Gastos</span><strong>{{ currency(totalExpense) }}</strong></div>
        <div><span>Balance del período</span><strong>{{ currency(totalIncome - totalExpense) }}</strong></div>
      </div>

      <div v-if="hasMovements" class="dcc-chart-scroll" @pointerleave="hovered = null; pointerPosition = null">
        <div class="dcc-chart-inner">
        <svg :viewBox="`0 0 ${width} ${height}`" preserveAspectRatio="none" class="dcc-svg" role="group" aria-label="Gráfico diario de ingresos, gastos y balance acumulado desde el inicio del período. Selecciona un día con movimientos para ver su detalle.">
          <defs>
            <linearGradient :id="`${gradientId}-income`" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stop-color="#278962" stop-opacity=".16" /><stop offset="100%" stop-color="#278962" stop-opacity=".01" />
            </linearGradient>
            <linearGradient :id="`${gradientId}-expense`" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stop-color="#d32f2f" stop-opacity=".28" /><stop offset="100%" stop-color="#d32f2f" stop-opacity=".03" />
            </linearGradient>
          </defs>
          <g v-for="step in 5" :key="step">
            <line :x1="left" :x2="width - right" :y1="y(minAmount + (maxAmount - minAmount) * (step - 1) / 4)" :y2="y(minAmount + (maxAmount - minAmount) * (step - 1) / 4)" class="dcc-grid" />
            <text :x="left - 9" :y="y(minAmount + (maxAmount - minAmount) * (step - 1) / 4) + 4" text-anchor="end" class="dcc-axis">{{ shortAmount(minAmount + (maxAmount - minAmount) * (step - 1) / 4) }}</text>
          </g>
          <line v-if="minAmount < 0" :x1="left" :x2="width - right" :y1="y(0)" :y2="y(0)" class="dcc-zero" />
          <path :d="paths.income.area" :fill="`url(#${gradientId}-income)`" />
          <path :d="paths.expense.area" :fill="`url(#${gradientId}-expense)`" />
          <path :d="paths.income.line" class="dcc-line dcc-line-income" :class="{ 'dcc-line-highlight': hoveredData }" />
          <path :d="paths.expense.line" class="dcc-line dcc-line-expense" :class="{ 'dcc-line-highlight': hoveredData }" />
          <path :d="paths.balance" class="dcc-line dcc-line-balance" :class="{ 'dcc-line-highlight': hoveredData }" />
          <g v-for="(day, index) in days" :key="day.date">
            <rect :x="x(index) - plotWidth / Math.max(1, days.length - 1) / 2" :y="top" :width="plotWidth / Math.max(1, days.length - 1)" :height="plotHeight" fill="transparent" :class="{ 'dcc-hit': day.incomes.length || day.expenses.length }" :role="day.incomes.length || day.expenses.length ? 'button' : undefined" :tabindex="day.incomes.length || day.expenses.length ? 0 : undefined" :aria-hidden="day.incomes.length || day.expenses.length ? undefined : 'true'" :aria-label="`${day.date}: ingresos ${currency(day.income)}, gastos ${currency(day.expense)}, balance acumulado ${currency(day.balance)}. Ver detalle`" @pointerenter="followPointer($event, day)" @pointermove="followPointer($event, day)" @focus="focusDay($event, day, index)" @blur="hovered = null; pointerPosition = null" @click="hovered = day.date; toggle(day)" @keydown.enter.prevent="toggle(day)" @keydown.space.prevent="toggle(day)" />
          </g>
          <g v-if="hoveredData" aria-hidden="true" class="dcc-indicators">
            <line :x1="x(hoveredIndex)" :x2="x(hoveredIndex)" :y1="top" :y2="top + plotHeight" class="dcc-active-line" />
            <circle :cx="x(hoveredIndex)" :cy="y(hoveredData.income)" r="10" class="dcc-halo-income" /><circle :cx="x(hoveredIndex)" :cy="y(hoveredData.income)" r="5" class="dcc-point-income" />
            <circle :cx="x(hoveredIndex)" :cy="y(hoveredData.expense)" r="10" class="dcc-halo-expense" /><circle :cx="x(hoveredIndex)" :cy="y(hoveredData.expense)" r="5" class="dcc-point-expense" />
            <circle :cx="x(hoveredIndex)" :cy="y(hoveredData.balance)" r="10" class="dcc-halo-balance" /><circle :cx="x(hoveredIndex)" :cy="y(hoveredData.balance)" r="5" class="dcc-point-balance" />
          </g>
          <text v-for="label in labels" :key="label.index" :x="x(label.index)" :y="height - 13" :text-anchor="label.index === 0 ? 'start' : label.index === days.length - 1 ? 'end' : 'middle'" class="dcc-axis">{{ label.text }}</text>
        </svg>
        <div v-if="hoveredData && pointerPosition" class="dcc-tooltip" aria-hidden="true" :style="tooltipStyle">
          <strong>{{ hoveredData.date }}</strong>
          <div><span>Ingresos</span><b>{{ currency(hoveredData.income) }}</b></div>
          <div><span>Gastos</span><b>{{ currency(hoveredData.expense) }}</b></div>
          <div><span>Balance acumulado</span><b>{{ currency(hoveredData.balance) }}</b></div>
        </div>
        <div class="dcc-legend dcc-legend-in-chart"><span><i class="income-dot"></i>Ingresos</span><span><i class="expense-dot"></i>Gastos</span><span><i class="balance-dot"></i>Balance acumulado</span></div>
        </div>
      </div>
      <div v-else class="dcc-empty">No hay ingresos ni gastos registrados en este período.</div>

      <p v-if="!hasMovements" class="dcc-help">Los movimientos aparecerán aquí cuando los registres.</p>

      <div v-if="activeData" class="dcc-detail">
        <div class="dcc-detail-head"><strong>Movimientos del {{ activeData.date }}</strong><q-btn flat dense round icon="close" size="sm" aria-label="Cerrar desglose" @click="active = null" /></div>
        <div class="dcc-detail-body">
          <template v-if="activeData.incomes.length"><p class="kind-label">INGRESOS</p><div v-for="t in activeData.incomes" :key="t.id" class="mv-row"><span>{{ t.description }}</span><strong>+ {{ currency(t.amount_cents) }}</strong></div></template>
          <template v-if="activeData.expenses.length"><p class="kind-label">GASTOS</p><div v-for="t in activeData.expenses" :key="t.id" class="mv-row"><span>{{ t.description }}</span><strong>− {{ currency(t.amount_cents) }}</strong></div></template>
          <div class="mv-row mv-balance"><span>Balance acumulado desde el inicio del período</span><strong>{{ currency(activeData.balance) }}</strong></div>
        </div>
      </div>
    </div>
  </article>
</template>

<style scoped>
.dcc-panel { overflow:hidden; border:1px solid #e7edf2; border-radius:16px; background:#fff; color:#1a314b; box-shadow:0 2px 12px #18253b0a; }
.dcc-header { display:flex; align-items:center; justify-content:space-between; gap:18px; padding:22px 24px; border-bottom:1px solid #cfe4ef; }
.dcc-header h3 { margin:0; font-size:17px; line-height:1.3; font-weight:700; }
.dcc-header p { margin:5px 0 0; color:#52677f; font-size:13px; }
.dcc-period select { max-width:100%; padding:9px 32px 9px 12px; border:1px solid #b9cce0; border-radius:9px; background:#fff; color:#1a314b; font:inherit; font-size:13px; cursor:pointer; }
.dcc-period select:focus-visible, .dcc-hit:focus-visible { outline:2px solid #0755a7; outline-offset:2px; }
.sr-only { position:absolute; width:1px; height:1px; padding:0; margin:-1px; overflow:hidden; clip:rect(0,0,0,0); white-space:nowrap; border:0; }
.dcc-content { padding:20px 24px 22px; }
.dcc-totals { display:flex; flex-wrap:wrap; gap:14px 42px; margin-bottom:16px; }
.dcc-totals div { display:flex; flex-direction:column; gap:4px; }
.dcc-totals span { color:#52677f; font-size:12px; }
.dcc-totals strong { font-size:16px; font-variant-numeric:tabular-nums; overflow-wrap:anywhere; }
.dcc-chart-scroll { overflow-x:auto; }
.dcc-chart-inner { position:relative; }
.dcc-svg { display:block; width:100%; height:300px; }
.dcc-grid { stroke:#d3dfed; stroke-width:1; }
.dcc-zero { stroke:#657b91; stroke-width:1; stroke-dasharray:4 4; }
.dcc-axis { fill:#50657c; font-size:11px; }
.dcc-line { fill:none; stroke-width:1.6; vector-effect:non-scaling-stroke; pointer-events:none; transition:stroke-width .2s ease,filter .2s ease; }
.dcc-line-highlight { stroke-width:2.6; filter:drop-shadow(0 2px 3px #173f5e38); }
.dcc-line-income { stroke:#278962; }
.dcc-line-expense { stroke:#d32f2f; }
.dcc-line-balance { stroke:#0755a7; stroke-width:2; }
.dcc-hit { cursor:pointer; }
.dcc-active-line { stroke:#52677f; stroke-width:1; stroke-dasharray:4 4; pointer-events:none; }
.dcc-indicators { pointer-events:none; }
.dcc-indicators circle { stroke:#f1f8fc; stroke-width:1.5; vector-effect:non-scaling-stroke; }
.dcc-point-income { fill:#278962; }.dcc-point-expense { fill:#d32f2f; }.dcc-point-balance { fill:#0755a7; }
.dcc-halo-income { fill:#278962; opacity:.18; }.dcc-halo-expense { fill:#d32f2f; opacity:.18; }.dcc-halo-balance { fill:#0755a7; opacity:.18; }
.dcc-tooltip { position:absolute; z-index:1; width:220px; max-width:100%; transform:translate(-50%, -100%); padding:12px; border:1px solid #b9cce0; border-radius:9px; background:rgba(255,255,255,.65); box-shadow:0 8px 24px #2947672b; pointer-events:none; font-size:12px; }
.dcc-tooltip > strong { display:block; margin-bottom:8px; color:#1a314b; }
.dcc-tooltip div { display:flex; align-items:baseline; justify-content:space-between; gap:10px; padding:3px 0; }
.dcc-tooltip span { color:#52677f; }.dcc-tooltip b { text-align:right; font-variant-numeric:tabular-nums; overflow-wrap:anywhere; }
.dcc-legend { display:flex; justify-content:center; gap:24px; margin-top:4px; font-size:12px; }
.dcc-legend-in-chart { position:static; margin-top:4px; }
.dcc-legend span { display:flex; align-items:center; gap:7px; }
.dcc-legend i { display:block; width:9px; height:9px; border-radius:2px; }
.income-dot { background:#278962; }.expense-dot { background:#d32f2f; }.balance-dot { background:#0755a7; }
.dcc-help { margin:12px 0 0; color:#52677f; font-size:12px; text-align:center; }
.dcc-empty { display:grid; place-items:center; min-height:190px; color:#52677f; text-align:center; font-size:14px; }
.dcc-detail { margin-top:18px; border:1px solid #cfe4ef; border-radius:10px; overflow:hidden; background:#fff; }
.dcc-detail-head { display:flex; justify-content:space-between; align-items:center; padding:9px 14px; background:#e9f1fb; font-size:13px; }
.dcc-detail-body { padding:10px 14px 14px; }.kind-label { margin:10px 0 5px; color:#0753a2; font-size:10px; font-weight:700; letter-spacing:.08em; }
.mv-row { display:flex; justify-content:space-between; gap:12px; padding:3px 0; font-size:13px; }.mv-row span { overflow-wrap:anywhere; }.mv-row strong { white-space:nowrap; }
.mv-balance { border-top:1px solid #cfe4ef; margin-top:10px; padding-top:10px; }
@media (max-width:600px) { .dcc-header { align-items:flex-start; flex-direction:column; padding:18px; }.dcc-content { padding:18px; }.dcc-totals { gap:14px 24px; }.dcc-chart-inner { min-width:580px; }.dcc-svg { height:260px; }.dcc-legend { flex-wrap:wrap; }.dcc-legend-in-chart { top:264px; }.dcc-help { text-align:left; } }
@media (max-width:600px) { .dcc-header { flex-direction:row; align-items:center; gap:8px; padding:14px; }.dcc-header p { display:none; }.dcc-content { padding:14px; }.dcc-totals { gap:8px 14px; } }
@media(prefers-reduced-motion:reduce){.dcc-line{transition:none}}
</style>
