<script setup>
import { computed, ref } from 'vue'

const props = defineProps({
  transactions: { type: Array, default: () => [] },
  month: { type: String, required: true },
  currency: { type: Function, required: true }
})

// --- datos por día ---
const dayData = computed(() => {
  const inMonth = props.transactions.filter(t => t.occurred_on.startsWith(props.month))
  if (!inMonth.length) return []

  const map = new Map()
  for (const t of inMonth) {
    const day = t.occurred_on
    if (!map.has(day)) map.set(day, { day, incomes: [], expenses: [] })
    const entry = map.get(day)
    if (t.kind === 'income') entry.incomes.push(t)
    else entry.expenses.push(t)
  }

  // ordenar por fecha y calcular saldo acumulado
  const days = [...map.values()].sort((a, b) => a.day.localeCompare(b.day))
  let balance = 0
  for (const d of days) {
    const inc = d.incomes.reduce((s, t) => s + t.amount_cents, 0)
    const exp = d.expenses.reduce((s, t) => s + t.amount_cents, 0)
    balance += inc - exp
    d.totalIncome = inc
    d.totalExpense = exp
    d.balance = balance
  }
  return days
})

const maxBar = computed(() => Math.max(1, ...dayData.value.flatMap(d => [d.totalIncome, d.totalExpense])))
const minBalance = computed(() => Math.min(0, ...dayData.value.map(d => d.balance)))
const maxBalance = computed(() => Math.max(1, ...dayData.value.map(d => d.balance)))

// dimensiones del SVG
const PAD_LEFT = 48
const PAD_RIGHT = 16
const PAD_TOP = 16
const PAD_BOTTOM = 40
const BAR_AREA_H = 110   // altura zona barras
const LINE_AREA_H = 70   // altura zona línea de saldo
const TOTAL_H = PAD_TOP + BAR_AREA_H + 20 + LINE_AREA_H + PAD_BOTTOM
// 20 px de separación entre zonas

const svgWidth = computed(() => {
  const n = dayData.value.length
  return Math.max(300, PAD_LEFT + PAD_RIGHT + n * 44)
})

function barX(i) { return PAD_LEFT + i * 44 }
function barY(value, max, areaH, areaTop) {
  if (value === 0) return areaTop + areaH
  return areaTop + areaH - (value / max) * areaH
}
function barH(value, max, areaH) {
  return (value / max) * areaH
}

// zona de la línea de saldo
const lineTop = PAD_TOP + BAR_AREA_H + 20
const balanceRange = computed(() => maxBalance.value - minBalance.value || 1)

function balanceY(val) {
  // mapea [minBalance, maxBalance] → [lineTop + LINE_AREA_H, lineTop]
  const ratio = (val - minBalance.value) / balanceRange.value
  return lineTop + LINE_AREA_H - ratio * LINE_AREA_H
}

// línea escalonada de saldo
const balancePath = computed(() => {
  const days = dayData.value
  if (!days.length) return ''
  let d = ''
  for (let i = 0; i < days.length; i++) {
    const cx = barX(i) + 16  // centro de la barra doble (8+8+gap)
    const cy = balanceY(days[i].balance)
    if (i === 0) {
      d += `M ${cx} ${cy}`
    } else {
      // escalonado: horizontal primero, luego vertical
      const prevCx = barX(i - 1) + 16
      d += ` H ${(prevCx + cx) / 2} V ${cy} H ${cx}`
    }
  }
  return d
})

// etiqueta de día corta (día del mes)
function dayLabel(dateStr) {
  return dateStr.slice(8)  // "2025-07-15" → "15"
}

// popover para desglose
const active = ref(null)  // índice del día activo
function toggle(i) { active.value = active.value === i ? null : i }
function close() { active.value = null }

// escala izquierda barras (2 líneas de referencia)
function barGuideY(ratio) { return PAD_TOP + BAR_AREA_H - ratio * BAR_AREA_H }
function balanceGuideY(ratio) { return lineTop + LINE_AREA_H - ratio * LINE_AREA_H }

// formatear importe legible
function fmt(cents) { return props.currency(cents) }
</script>

<template>
  <article class="daily-chart-panel">
    <div class="panel-heading">
      <div>
        <h3>Movimientos del ciclo</h3>
        <p>Ingresos, gastos y saldo diario acumulado. Pulsa una barra para ver el detalle.</p>
      </div>
      <q-icon name="show_chart" size="22px" />
    </div>

    <div v-if="!dayData.length" class="chart-empty">
      No hay movimientos registrados en este mes.
    </div>

    <template v-else>
      <div class="chart-scroll" @click.self="close">
        <svg
          :viewBox="`0 0 ${svgWidth} ${TOTAL_H}`"
          :width="svgWidth"
          :height="TOTAL_H"
          role="img"
          :aria-label="`Gráfico de movimientos diarios para ${month}`"
          class="daily-svg"
          @click.self="close"
        >
          <!-- guías barras -->
          <line :x1="PAD_LEFT" :y1="barGuideY(1)" :x2="svgWidth - PAD_RIGHT" :y2="barGuideY(1)" stroke="#edf0f5" />
          <line :x1="PAD_LEFT" :y1="barGuideY(0.5)" :x2="svgWidth - PAD_RIGHT" :y2="barGuideY(0.5)" stroke="#edf0f5" />
          <line :x1="PAD_LEFT" :y1="barGuideY(0)" :x2="svgWidth - PAD_RIGHT" :y2="barGuideY(0)" stroke="#d8dfeb" />
          <!-- etiqueta máximo barras -->
          <text :x="PAD_LEFT - 4" :y="barGuideY(1) + 4" text-anchor="end" class="guide-label">{{ fmt(maxBar) }}</text>
          <text :x="PAD_LEFT - 4" :y="barGuideY(0.5) + 4" text-anchor="end" class="guide-label">{{ fmt(maxBar / 2) }}</text>

          <!-- separador entre zonas -->
          <line :x1="PAD_LEFT" :y1="lineTop - 6" :x2="svgWidth - PAD_RIGHT" :y2="lineTop - 6" stroke="#e5eaf0" stroke-dasharray="4 3" />
          <text :x="PAD_LEFT - 4" :y="lineTop - 2" text-anchor="end" class="zone-label">SALDO</text>

          <!-- guías saldo -->
          <line :x1="PAD_LEFT" :y1="balanceGuideY(1)" :x2="svgWidth - PAD_RIGHT" :y2="balanceGuideY(1)" stroke="#edf0f5" />
          <line :x1="PAD_LEFT" :y1="balanceGuideY(0)" :x2="svgWidth - PAD_RIGHT" :y2="balanceGuideY(0)" stroke="#d8dfeb" />
          <!-- etiqueta saldo máx/mín -->
          <text :x="PAD_LEFT - 4" :y="balanceGuideY(1) + 4" text-anchor="end" class="guide-label">{{ fmt(maxBalance) }}</text>
          <text :x="PAD_LEFT - 4" :y="balanceGuideY(0) + 4" text-anchor="end" class="guide-label">{{ fmt(minBalance) }}</text>

          <!-- barras y etiquetas por día -->
          <g v-for="(day, i) in dayData" :key="day.day">
            <!-- zona clickable -->
            <rect
              :x="barX(i)"
              :y="PAD_TOP"
              width="36"
              :height="BAR_AREA_H"
              fill="transparent"
              class="bar-hit"
              :aria-label="`${day.day}: ingresos ${fmt(day.totalIncome)}, gastos ${fmt(day.totalExpense)}`"
              role="button"
              tabindex="0"
              @click="toggle(i)"
              @keydown.enter="toggle(i)"
              @keydown.space.prevent="toggle(i)"
            />
            <!-- barra ingreso -->
            <rect
              v-if="day.totalIncome > 0"
              :x="barX(i)"
              :y="barY(day.totalIncome, maxBar, BAR_AREA_H, PAD_TOP)"
              width="16"
              :height="barH(day.totalIncome, maxBar, BAR_AREA_H)"
              rx="2"
              class="bar-income"
              :class="{ 'bar-active': active === i }"
            />
            <!-- barra gasto -->
            <rect
              v-if="day.totalExpense > 0"
              :x="barX(i) + 20"
              :y="barY(day.totalExpense, maxBar, BAR_AREA_H, PAD_TOP)"
              width="16"
              :height="barH(day.totalExpense, maxBar, BAR_AREA_H)"
              rx="2"
              class="bar-expense"
              :class="{ 'bar-active': active === i }"
            />
            <!-- etiqueta día -->
            <text
              :x="barX(i) + 18"
              :y="PAD_TOP + BAR_AREA_H + 14"
              text-anchor="middle"
              class="day-label"
              :class="{ 'day-label-active': active === i }"
            >{{ dayLabel(day.day) }}</text>

            <!-- punto saldo -->
            <circle
              :cx="barX(i) + 16"
              :cy="balanceY(day.balance)"
              r="3"
              class="balance-dot"
              :class="{ 'balance-dot-active': active === i }"
            />
          </g>

          <!-- línea escalonada saldo -->
          <path :d="balancePath" class="balance-line" fill="none" />
        </svg>
      </div>

      <!-- leyenda -->
      <div class="chart-legend">
        <span><i class="legend-income"></i>Ingresos</span>
        <span><i class="legend-expense"></i>Gastos</span>
        <span><i class="legend-balance"></i>Saldo acumulado</span>
      </div>

      <!-- panel desglose -->
      <transition name="slide-down">
        <div v-if="active !== null" class="detail-panel">
          <div class="detail-panel-header">
            <strong>{{ dayData[active]?.day }}</strong>
            <q-btn flat dense round icon="close" size="sm" aria-label="Cerrar desglose" @click="close" />
          </div>
          <div class="detail-panel-body">
            <!-- ingresos del día -->
            <template v-if="dayData[active]?.incomes.length">
              <p class="detail-kind income-kind">Ingresos</p>
              <div v-for="t in dayData[active].incomes" :key="t.id" class="detail-row">
                <span class="detail-desc">{{ t.description }}</span>
                <span class="detail-amount income-amount">+&thinsp;{{ fmt(t.amount_cents) }}</span>
              </div>
              <div v-if="dayData[active].incomes.length > 1" class="detail-row detail-subtotal">
                <span>Subtotal ingresos</span>
                <span class="income-amount">+&thinsp;{{ fmt(dayData[active].totalIncome) }}</span>
              </div>
            </template>
            <!-- gastos del día -->
            <template v-if="dayData[active]?.expenses.length">
              <p class="detail-kind expense-kind">Gastos</p>
              <div v-for="t in dayData[active].expenses" :key="t.id" class="detail-row">
                <span class="detail-desc">{{ t.description }}</span>
                <span class="detail-amount expense-amount">−&thinsp;{{ fmt(t.amount_cents) }}</span>
              </div>
              <div v-if="dayData[active].expenses.length > 1" class="detail-row detail-subtotal">
                <span>Subtotal gastos</span>
                <span class="expense-amount">−&thinsp;{{ fmt(dayData[active].totalExpense) }}</span>
              </div>
            </template>
            <!-- saldo tras el día -->
            <div class="detail-row detail-balance">
              <span>Saldo acumulado tras este día</span>
              <span :class="dayData[active].balance >= 0 ? 'income-amount' : 'expense-amount'">
                {{ fmt(dayData[active].balance) }}
              </span>
            </div>
          </div>
        </div>
      </transition>
    </template>
  </article>
</template>

<style scoped>
.daily-chart-panel {
  background: #fff;
  border: 1px solid #e5eaf0;
  border-radius: 14px;
  padding: 21px;
  margin-top: 15px;
}
.panel-heading {
  display: flex;
  align-items: start;
  justify-content: space-between;
  gap: 20px;
}
.panel-heading h3 { font-size: 16px; font-weight: 800; margin: 0; }
.panel-heading p { color: #6b7889; font-size: 13px; line-height: 1.55; margin: 5px 0 0; }
.panel-heading > .q-icon { color: #7e8ca0; }

.chart-empty { font-size: 13px; color: #9aa3b2; margin-top: 18px; }

.chart-scroll {
  overflow-x: auto;
  margin-top: 18px;
  padding-bottom: 4px;
}
.daily-svg { display: block; }

/* barras */
.bar-income  { fill: #2e9b6e; }
.bar-expense { fill: #d16a5a; }
.bar-income.bar-active  { fill: #1e7850; }
.bar-expense.bar-active { fill: #b04a3a; }
.bar-hit { cursor: pointer; }
.bar-hit:focus { outline: 2px solid #5266a9; outline-offset: -2px; }

/* etiquetas SVG */
.guide-label { font-size: 8px; fill: #9baab8; }
.zone-label  { font-size: 7px; fill: #aab4c0; letter-spacing: .5px; }
.day-label   { font-size: 10px; fill: #748294; }
.day-label-active { fill: #252b3a; font-weight: 700; }

/* línea saldo */
.balance-line { stroke: #3b6bbf; stroke-width: 1.8; }
.balance-dot  { fill: #3b6bbf; }
.balance-dot-active { fill: #1a4a99; r: 4; }

/* leyenda */
.chart-legend {
  display: flex;
  gap: 18px;
  flex-wrap: wrap;
  font-size: 12px;
  color: #657488;
  margin-top: 10px;
}
.chart-legend span { display: flex; align-items: center; gap: 6px; }
.chart-legend i    { width: 10px; height: 10px; border-radius: 2px; display: inline-block; }
.legend-income  { background: #2e9b6e; }
.legend-expense { background: #d16a5a; }
.legend-balance { background: #3b6bbf; border-radius: 50%; }

/* panel desglose */
.detail-panel {
  margin-top: 14px;
  border: 1px solid #e0e6f0;
  border-radius: 10px;
  overflow: hidden;
}
.detail-panel-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 10px 14px;
  background: #f5f7fb;
  border-bottom: 1px solid #e8edf4;
  font-size: 13px;
}
.detail-panel-body { padding: 10px 14px 14px; }
.detail-kind {
  font-size: 10px;
  font-weight: 700;
  letter-spacing: .8px;
  margin: 10px 0 6px;
}
.income-kind  { color: #2e9b6e; }
.expense-kind { color: #d16a5a; }
.detail-row {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  font-size: 13px;
  padding: 3px 0;
}
.detail-desc   { color: #3a4555; overflow-wrap: anywhere; }
.detail-amount { white-space: nowrap; font-weight: 600; }
.income-amount  { color: #17875e; }
.expense-amount { color: #c44f3f; }
.detail-subtotal {
  border-top: 1px solid #edf0f5;
  margin-top: 4px;
  padding-top: 6px;
  font-size: 12px;
  color: #667085;
}
.detail-balance {
  border-top: 1px dashed #d8e0ea;
  margin-top: 10px;
  padding-top: 10px;
  font-size: 13px;
  font-weight: 700;
  color: #252b3a;
}

/* animación apertura */
.slide-down-enter-active { transition: all .18s ease-out; }
.slide-down-leave-active { transition: all .14s ease-in; }
.slide-down-enter-from,
.slide-down-leave-to { opacity: 0; transform: translateY(-6px); }
</style>
