<script setup>
import { computed, ref, watch } from 'vue'

const props = defineProps({
  transactions: { type: Array, default: () => [] },
  month:        { type: String, required: true },
  currency:     { type: Function, required: true }
})

// ─── utilidades de fecha ─────────────────────────────────────────────────────
function daysInMonth(ym) {
  const [y, m] = ym.split('-').map(Number)
  return new Date(y, m, 0).getDate()
}
function todayDay() {
  const t = new Date()
  const ym = `${t.getFullYear()}-${String(t.getMonth() + 1).padStart(2, '0')}`
  return ym === props.month ? t.getDate() : null
}
function monthName(ym) {
  const [y, m] = ym.split('-').map(Number)
  const d = new Date(y, m - 1, 1)
  const mon = new Intl.DateTimeFormat('es-ES', { month: 'long' }).format(d)
  return `${mon.charAt(0).toUpperCase()}${mon.slice(1)}`
}

// ─── totales del mes ──────────────────────────────────────────────────────────
const totalIncome = computed(() =>
  props.transactions
    .filter(t => t.occurred_on.startsWith(props.month) && t.kind === 'income')
    .reduce((s, t) => s + t.amount_cents, 0)
)
const totalExpense = computed(() =>
  props.transactions
    .filter(t => t.occurred_on.startsWith(props.month) && t.kind === 'expense')
    .reduce((s, t) => s + t.amount_cents, 0)
)
const totalBalance = computed(() => totalIncome.value - totalExpense.value)

// ─── datos por día ────────────────────────────────────────────────────────────
const days = computed(() => daysInMonth(props.month))

const byDay = computed(() => {
  const map = new Map()
  for (const t of props.transactions) {
    if (!t.occurred_on.startsWith(props.month)) continue
    const d = Number(t.occurred_on.slice(8))
    if (!map.has(d)) map.set(d, { incomes: [], expenses: [] })
    const e = map.get(d)
    if (t.kind === 'income') e.incomes.push(t)
    else e.expenses.push(t)
  }
  let bal = 0
  for (const d of [...map.keys()].sort((a, b) => a - b)) {
    const e = map.get(d)
    e.totalIncome  = e.incomes.reduce((s, t) => s + t.amount_cents, 0)
    e.totalExpense = e.expenses.reduce((s, t) => s + t.amount_cents, 0)
    bal += e.totalIncome - e.totalExpense
    e.balance = bal
  }
  return map
})

// ─── escala ───────────────────────────────────────────────────────────────────
const absMax = computed(() => {
  const vals = [...byDay.value.values()]
  return Math.max(
    1,
    ...vals.map(d => d.totalIncome),
    ...vals.map(d => d.totalExpense),
    ...vals.map(d => d.balance),
    ...vals.map(d => Math.abs(d.balance))
  )
})

// ─── dimensiones del viewBox (coordenadas internas, no píxeles reales) ────────
// El SVG se renderiza con width:100% en CSS; estas son unidades internas.
const VW     = 620   // ancho total del viewBox
const VH     = 326   // alto total del viewBox
const PAD_L  = 46    // para etiquetas Y
const PAD_R  = 8
const PAD_T  = 22
const PAD_B  = 38    // para etiquetas X + título
const PLOT_W = computed(() => VW - PAD_L - PAD_R)
const PLOT_H = VH - PAD_T - PAD_B

// Cero en el 60 % de la altura del área de datos
const ZERO_Y = PAD_T + PLOT_H * 0.60
const UP_H   = PLOT_H * 0.60    // espacio para valores positivos
const DOWN_H = PLOT_H * 0.40    // espacio para valores negativos

// X para el día d (1-based), repartido uniformemente en PLOT_W
function xForDay(d) {
  return PAD_L + ((d - 0.5) / days.value) * PLOT_W.value
}

// Ancho de barra: ocupa el 55 % del paso entre días, mínimo 2 px
const barW = computed(() => Math.max(2, (PLOT_W.value / days.value) * 0.55))

function yUp(v)   { return ZERO_Y - (v / absMax.value) * UP_H }
function yDown(v) { return ZERO_Y + (Math.abs(v) / absMax.value) * DOWN_H }

// ─── guías Y ──────────────────────────────────────────────────────────────────
const yGuides = computed(() => {
  const step = niceStep(absMax.value / 4)
  const result = []
  for (let v = step; v <= absMax.value * 1.05; v += step) {
    result.push({ v,  y: yUp(v)   })
    result.push({ v: -v, y: yDown(v) })
  }
  return result
})

function niceStep(raw) {
  if (!raw || !isFinite(raw)) return 1
  const exp  = Math.pow(10, Math.floor(Math.log10(raw)))
  const f    = raw / exp
  const nice = f < 1.5 ? 1 : f < 3.5 ? 2 : f < 7.5 ? 5 : 10
  return nice * exp
}

function fmt(cents)      { return props.currency(cents) }
function fmtShort(cents) {
  const abs = Math.abs(cents) / 100
  if (abs >= 1_000_000) return `${(abs / 1_000_000).toFixed(1)}M`
  if (abs >= 1_000)     return `${(abs / 1_000).toFixed(abs >= 10_000 ? 0 : 1)}k`
  return abs.toFixed(0)
}

// ─── línea escalonada de saldo ────────────────────────────────────────────────
const balancePath = computed(() => {
  const entries = [...byDay.value.entries()].sort((a, b) => a[0] - b[0])
  if (!entries.length) return ''
  let path = ''
  for (let i = 0; i < entries.length; i++) {
    const [d, e] = entries[i]
    const x = xForDay(d)
    const y = e.balance >= 0 ? yUp(e.balance) : yDown(e.balance)
    if (i === 0) {
      path += `M ${x} ${y}`
    } else {
      path += ` H ${x} V ${y}`
    }
  }
  return path
})

// ─── etiquetas eje X ──────────────────────────────────────────────────────────
const xLabels = computed(() => {
  const n = days.value
  const labels = [1]
  for (let d = 5; d <= n; d += 5) labels.push(d)
  if (!labels.includes(n)) labels.push(n)
  return labels
})

// ─── hoy ──────────────────────────────────────────────────────────────────────
const today    = computed(() => todayDay())
const todayX   = computed(() => today.value ? xForDay(today.value) : null)
const pendingX = computed(() => {
  if (!today.value || today.value >= days.value) return null
  return xForDay(today.value) + (PLOT_W.value / days.value) * 0.5
})
const pendingW = computed(() => pendingX.value !== null
  ? VW - PAD_R - pendingX.value
  : 0
)

// ─── interacción ──────────────────────────────────────────────────────────────
const active     = ref(null)
watch(() => props.month, () => { active.value = null })
const activeData = computed(() => active.value ? byDay.value.get(active.value) : null)
function toggle(d) {
  if (!byDay.value.has(d)) return
  active.value = active.value === d ? null : d
}
function close() { active.value = null }
</script>

<template>
  <article class="dcc-panel">

    <!-- cabecera -->
    <div class="dcc-header">
      <div>
        <span class="dcc-eyebrow">PANORAMA DEL MES</span>
        <h3 class="dcc-title">Flujo financiero mensual</h3>
        <p class="dcc-subtitle">Ciclo del 1 al {{ days }} de {{ monthName(month) }}</p>
      </div>
      <q-icon name="calendar_month" size="20px" class="dcc-cal-icon" />
    </div>

    <!-- totales -->
    <div class="dcc-totals">
      <div class="dcc-total">
        <span>Ingresos</span>
        <strong class="dcc-income">{{ fmt(totalIncome) }}</strong>
      </div>
      <div class="dcc-total">
        <span>Gastos</span>
        <strong class="dcc-expense">{{ fmt(totalExpense) }}</strong>
      </div>
      <div class="dcc-total">
        <span>Disponible</span>
        <strong :class="totalBalance >= 0 ? 'dcc-balance-pos' : 'dcc-balance-neg'">
          {{ fmt(totalBalance) }}
        </strong>
      </div>
    </div>

    <hr class="dcc-divider" />

    <!-- leyenda -->
    <div class="dcc-legend">
      <span><i class="leg-income"></i>Ingreso</span>
      <span><i class="leg-expense"></i>Gasto</span>
      <span class="leg-line-wrap">
        <svg width="22" height="10" aria-hidden="true">
          <line x1="0" y1="5" x2="22" y2="5" stroke="#2563eb" stroke-width="2"/>
          <circle cx="11" cy="5" r="3" fill="#2563eb"/>
        </svg>
        Saldo acumulado
      </span>
    </div>

    <!-- gráfico: width=100% en CSS, viewBox fijo → escala automática -->
    <div class="dcc-chart-scroll"><svg
      :viewBox="`0 0 ${VW} ${VH}`"
      preserveAspectRatio="none"
      class="dcc-svg"
      role="img"
      :aria-label="`Flujo financiero diario de ${monthName(month)}`"
      @click.self="close"
    >
      <defs>
        <linearGradient id="cash-income" x1="0" y1="0" x2="0" y2="1"><stop stop-color="#35c99a"/><stop offset="1" stop-color="#13967a"/></linearGradient>
        <linearGradient id="cash-expense" x1="0" y1="0" x2="0" y2="1"><stop stop-color="#ef9b87"/><stop offset="1" stop-color="#dc685c"/></linearGradient>
      </defs>
      <!-- zona días pendientes -->
      <rect
        v-if="pendingX !== null"
        :x="pendingX" :y="PAD_T"
        :width="pendingW" :height="PLOT_H"
        class="pending-bg"
      />
      <text
        v-if="pendingX !== null"
        :x="pendingX + pendingW / 2"
        :y="PAD_T + PLOT_H / 2 + 6"
        text-anchor="middle"
        class="pending-label"
      >Días pendientes</text>

      <!-- guías horizontales -->
      <line
        v-for="g in yGuides" :key="`g${g.v}`"
        :x1="PAD_L" :y1="g.y"
        :x2="VW - PAD_R" :y2="g.y"
        class="guide-line"
      />
      <!-- línea del cero -->
      <line
        :x1="PAD_L" :y1="ZERO_Y"
        :x2="VW - PAD_R" :y2="ZERO_Y"
        class="zero-line"
      />

      <!-- etiqueta 0 -->
      <text :x="PAD_L - 4" :y="ZERO_Y + 4" text-anchor="end" class="axis-label">0</text>

      <!-- etiquetas eje Y -->
      <text
        v-for="g in yGuides" :key="`l${g.v}`"
        :x="PAD_L - 4" :y="g.y + 4"
        text-anchor="end"
        class="axis-label"
      >{{ g.v < 0 ? '−' : '' }}{{ fmtShort(g.v) }}</text>

      <!-- barras e interacción por día -->
      <g
        v-for="d in days" :key="`d${d}`"
        class="day-group"
        :class="{ 'day-active': active === d }"
        role="button"
        tabindex="0"
        :aria-label="byDay.has(d)
          ? `Día ${d}: ingresos ${fmt(byDay.get(d).totalIncome)}, gastos ${fmt(byDay.get(d).totalExpense)}`
          : `Día ${d}: sin movimientos`"
        @click="toggle(d)"
        @keydown.enter="toggle(d)"
        @keydown.space.prevent="toggle(d)"
      >
        <!-- área de clic invisible -->
        <rect
          :x="xForDay(d) - PLOT_W / days / 2"
          :y="PAD_T"
          :width="PLOT_W / days"
          :height="PLOT_H"
          fill="transparent"
        />
        <template v-if="byDay.has(d)">
          <!-- ingreso: sube -->
          <rect
            v-if="byDay.get(d).totalIncome > 0"
            :x="xForDay(d) - barW / 2"
            :y="yUp(byDay.get(d).totalIncome)"
            :width="barW"
            :height="ZERO_Y - yUp(byDay.get(d).totalIncome)"
            rx="1.5"
            class="bar-income"
          />
          <!-- gasto: baja -->
          <rect
            v-if="byDay.get(d).totalExpense > 0"
            :x="xForDay(d) - barW / 2"
            :y="ZERO_Y"
            :width="barW"
            :height="yDown(byDay.get(d).totalExpense) - ZERO_Y"
            rx="1.5"
            class="bar-expense"
          />
        </template>
      </g>

      <!-- línea escalonada de saldo -->
      <path :d="balancePath" class="balance-path" fill="none" />

      <!-- puntos de saldo -->
      <circle
        v-for="[d, e] in byDay" :key="`dot${d}`"
        :cx="xForDay(d)"
        :cy="e.balance >= 0 ? yUp(e.balance) : yDown(e.balance)"
        :r="active === d ? 4.5 : 3"
        class="balance-dot"
        :class="{ 'dot-active': active === d }"
      />

      <!-- línea Hoy -->
      <line
        v-if="todayX !== null"
        :x1="todayX" :y1="PAD_T - 8"
        :x2="todayX" :y2="PAD_T + PLOT_H + 4"
        class="today-line"
      />
      <text
        v-if="todayX !== null"
        :x="todayX" :y="PAD_T - 11"
        text-anchor="middle"
        class="today-label"
      >Hoy</text>

      <!-- etiquetas eje X -->
      <text
        v-for="d in xLabels" :key="`xl${d}`"
        :x="xForDay(d)"
        :y="PAD_T + PLOT_H + 14"
        text-anchor="middle"
        class="axis-label"
      >{{ d }}</text>

      <!-- título eje X -->
      <text
        :x="PAD_L + PLOT_W / 2"
        :y="VH - 4"
        text-anchor="middle"
        class="axis-title"
      >Días del mes</text>
    </svg></div>
    <p class="dcc-help">Selecciona un día con movimientos para ver el detalle.</p>

    <!-- desglose -->
    <transition name="slide-down">
      <div v-if="activeData" class="dcc-detail">
        <div class="dcc-detail-head">
          <strong>{{ month }}-{{ String(active).padStart(2, '0') }}</strong>
          <q-btn flat dense round icon="close" size="sm" aria-label="Cerrar desglose" @click="close" />
        </div>
        <div class="dcc-detail-body">
          <template v-if="activeData.incomes.length">
            <p class="kind-label income-kind">INGRESOS</p>
            <div v-for="t in activeData.incomes" :key="t.id" class="mv-row">
              <span class="mv-desc">{{ t.description }}</span>
              <span class="mv-amt income-amt">+&thinsp;{{ fmt(t.amount_cents) }}</span>
            </div>
            <div v-if="activeData.incomes.length > 1" class="mv-row mv-sub">
              <span>Subtotal</span>
              <span class="income-amt">+&thinsp;{{ fmt(activeData.totalIncome) }}</span>
            </div>
          </template>
          <template v-if="activeData.expenses.length">
            <p class="kind-label expense-kind">GASTOS</p>
            <div v-for="t in activeData.expenses" :key="t.id" class="mv-row">
              <span class="mv-desc">{{ t.description }}</span>
              <span class="mv-amt expense-amt">−&thinsp;{{ fmt(t.amount_cents) }}</span>
            </div>
            <div v-if="activeData.expenses.length > 1" class="mv-row mv-sub">
              <span>Subtotal</span>
              <span class="expense-amt">−&thinsp;{{ fmt(activeData.totalExpense) }}</span>
            </div>
          </template>
          <div class="mv-row mv-bal">
            <span>Saldo acumulado hasta este día</span>
            <span :class="activeData.balance >= 0 ? 'income-amt' : 'expense-amt'">
              {{ fmt(activeData.balance) }}
            </span>
          </div>
        </div>
      </div>
    </transition>

  </article>
</template>

<style scoped>
.dcc-panel {
  background: linear-gradient(145deg, #ffffff 45%, #f5f8ff);
  border: 1px solid #e2eaf3;
  border-radius: 20px;
  padding: 26px;
  box-shadow: 0 12px 36px rgba(37, 65, 104, .07);
}

/* cabecera */
.dcc-header { display: flex; justify-content: space-between; align-items: flex-start; }
.dcc-eyebrow { color:#617ba2; font-size:10px; font-weight:800; letter-spacing:.12em }
.dcc-title    { font-size: 20px; font-weight: 800; margin: 4px 0 0; color: #1a314b; }
.dcc-subtitle { font-size: 13px; color: #6b7889; margin: 3px 0 0; }
.dcc-cal-icon { color: #9ca3af; flex-shrink: 0; }

/* totales */
.dcc-totals { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; margin-top: 22px; }
.dcc-total  { display: flex; flex-direction: column; gap: 6px; padding: 15px; min-width: 0; background: rgba(255,255,255,.8); border: 1px solid #e7eef5; border-radius: 14px; }
.dcc-total span   { font-size: 13px; color: #6b7889; }
.dcc-total strong { font-size: 20px; font-weight: 700; letter-spacing: -.3px; overflow-wrap:anywhere; }
.dcc-income      { color: #16a34a; }
.dcc-expense     { color: #dc2626; }
.dcc-balance-pos { color: #2563eb; }
.dcc-balance-neg { color: #dc2626; }

.dcc-divider { border: none; border-top: 1px solid #e8edf4; margin: 18px 0 14px; }

/* leyenda */
.dcc-legend { display: flex; gap: 20px; flex-wrap: wrap; font-size: 12px; color: #4b5563; margin-bottom: 10px; align-items: center; }
.dcc-legend span { display: flex; align-items: center; gap: 6px; }
.leg-income,
.leg-expense { width: 12px; height: 12px; border-radius: 2px; display: inline-block; flex-shrink: 0; }
.leg-income  { background: #16a34a; }
.leg-expense { background: #dc2626; }
.leg-line-wrap { display: flex; align-items: center; gap: 6px; }

/* SVG: ocupa todo el ancho del panel, altura fija proporcional */
.dcc-svg {
  display: block;
  width: 100%;
  height: auto;
  /* preserveAspectRatio="none" en el elemento, así las coords internas
     se estiran al ancho real sin overflow horizontal */
}

/* elementos SVG */
.dcc-chart-scroll { overflow-x:auto; }
.dcc-help { margin:6px 0 0; color:#718299; font-size:12px; }
.pending-bg    { fill: #edf2fa; }
.pending-label { font-size: 14px; fill: #9ca3af; font-weight: 500; pointer-events: none; }
.guide-line    { stroke: #e4ebf4; stroke-width: 1; stroke-dasharray: 3 5; }
.zero-line     { stroke: #9ca3af; stroke-width: 1.2; }
.axis-label    { font-size: 9px; fill: #6b7280; }
.axis-title    { font-size: 10px; fill: #6b7280; font-weight: 600; }
.today-line    { stroke: #6b7280; stroke-width: 1.2; stroke-dasharray: 5 3; }
.today-label   { font-size: 10px; fill: #374151; font-weight: 600; }

.bar-income    { fill: url(#cash-income); }
.bar-expense   { fill: url(#cash-expense); }
.day-group     { cursor: pointer; }
.day-group:focus { outline: none; }
.day-group:focus-visible .bar-income,
.day-group:focus-visible .bar-expense { opacity: .7; }
.day-active .bar-income  { fill: #15803d; }
.day-active .bar-expense { fill: #b91c1c; }

.balance-path { stroke: #486de1; stroke-width: 2.5; stroke-linecap:round; stroke-linejoin:round; pointer-events:none; }
.balance-dot  { fill: #486de1; stroke:#fff; stroke-width:1.5; pointer-events:none; }
.today-line,.today-label { pointer-events:none; }
.dot-active   { fill: #1d4ed8; }

/* desglose */
.dcc-detail { margin-top: 14px; border: 1px solid #e0e6f0; border-radius: 10px; overflow: hidden; }
.dcc-detail-head {
  display: flex; justify-content: space-between; align-items: center;
  padding: 9px 14px; background: #f8f9fb; border-bottom: 1px solid #e8edf4; font-size: 13px;
}
.dcc-detail-body { padding: 10px 14px 14px; }
.kind-label { font-size: 10px; font-weight: 700; letter-spacing: .8px; margin: 10px 0 5px; }
.income-kind  { color: #16a34a; }
.expense-kind { color: #dc2626; }
.mv-row { display: flex; justify-content: space-between; gap: 12px; font-size: 13px; padding: 2px 0; }
.mv-desc { color: #374151; overflow-wrap: anywhere; }
.mv-amt  { white-space: nowrap; font-weight: 600; }
.income-amt  { color: #16a34a; }
.expense-amt { color: #dc2626; }
.mv-sub { border-top: 1px solid #edf0f5; margin-top: 4px; padding-top: 5px; font-size: 12px; color: #6b7280; }
.mv-bal { border-top: 1px dashed #d1d5db; margin-top: 10px; padding-top: 10px; font-size: 13px; font-weight: 700; color: #1a2235; }

/* animación */
.slide-down-enter-active { transition: all .18s ease-out; }
.slide-down-leave-active { transition: all .14s ease-in; }
.slide-down-enter-from,
.slide-down-leave-to { opacity: 0; transform: translateY(-6px); }

@media (max-width: 500px) {
  .dcc-panel { padding:18px; }
  .dcc-totals { grid-template-columns:1fr; gap:8px; }
  .dcc-total { padding:12px; }
  .dcc-total strong { font-size: 18px; }
  .dcc-svg { min-width: 580px; }
}
</style>
