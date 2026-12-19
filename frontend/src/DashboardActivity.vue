<script setup>
import { computed, ref } from 'vue'

const props = defineProps({ transactions: { type: Array, default: () => [] }, month: { type: String, required: true }, currency: { type: String, required: true }, view: { type: String, default: 'all' } })
defineEmits(['show-movements'])
const activeSlice = ref(null)
const palette = ['#0756a3', '#08a6c8', '#6758c9', '#e88b48', '#22a58a', '#d96791', '#7b95ad', '#b29b47']
const recent = computed(() => [...props.transactions].sort((a, b) => (b.occurred_on || '').localeCompare(a.occurred_on || '') || b.id - a.id).slice(0, 5))
const breakdown = computed(() => {
  const amounts = new Map()
  for (const row of props.transactions) {
    if (row.kind !== 'expense' || !row.occurred_on?.startsWith(props.month)) continue
    const name = row.category || 'Sin categoría'
    amounts.set(name, (amounts.get(name) || 0) + row.amount_cents)
  }
  const total = [...amounts.values()].reduce((sum, amount) => sum + amount, 0)
  let offset = 0
  const rows = [...amounts].sort((a, b) => b[1] - a[1]).map(([name, amount], index) => {
    const start = offset; offset += total ? amount / total * 100 : 0
    return { name, amount, percent: total ? amount / total * 100 : 0, start, end: offset, color: palette[index % palette.length] }
  })
  return { total, rows }
})
const money = (amount, code = props.currency) => `${code} ${(amount / 100).toLocaleString('es-ES', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`
function point(angle) {
  const radians = (angle - 90) * Math.PI / 180
  return [125 + 102 * Math.cos(radians), 125 + 102 * Math.sin(radians)]
}
function slicePath(startPercent, endPercent) {
  const start = startPercent * 3.6
  const end = endPercent * 3.6
  if (end - start >= 359.999) return 'M 125 23 A 102 102 0 1 1 124.999 23 Z'
  const [x1, y1] = point(start)
  const [x2, y2] = point(end)
  return `M 125 125 L ${x1} ${y1} A 102 102 0 ${end - start > 180 ? 1 : 0} 1 ${x2} ${y2} Z`
}
function sliceOffset(row) {
  const radians = ((row.start + row.end) / 2 * 3.6 - 90) * Math.PI / 180
  return { '--dx': `${Math.cos(radians) * 9}px`, '--dy': `${Math.sin(radians) * 9}px` }
}
</script>

<template>
  <section class="dashboard-activity" :class="{ 'single-view': view !== 'all' }" aria-label="Actividad financiera">
    <article v-if="view !== 'recent'" class="activity-card breakdown">
      <header><div><h2>Distribución de gastos</h2><p>Movimientos registrados en el mes seleccionado</p></div><q-icon name="pie_chart" size="22px" color="primary" /></header>
      <template v-if="breakdown.rows.length">
        <div class="breakdown-content">
          <div class="chart-wrap"><svg class="pie-chart" viewBox="0 0 250 250" role="group" :aria-label="`Distribución de gastos. Total: ${money(breakdown.total)}`"><path v-for="row in breakdown.rows" :key="row.name" class="pie-slice" :class="{ 'is-muted': activeSlice && activeSlice !== row.name, 'is-active': activeSlice === row.name }" :d="slicePath(row.start, row.end)" :fill="row.color" :style="sliceOffset(row)" tabindex="0" role="img" :aria-label="`${row.name}: ${row.percent.toFixed(1)} %, ${money(row.amount)}`" @mouseenter="activeSlice = row.name" @mouseleave="activeSlice = null" @focus="activeSlice = row.name" @blur="activeSlice = null" /></svg><div class="slice-detail" aria-live="polite"><template v-if="breakdown.rows.find(row => row.name === activeSlice)"><strong>{{ activeSlice }}</strong><span>{{ money(breakdown.rows.find(row => row.name === activeSlice).amount) }} · {{ breakdown.rows.find(row => row.name === activeSlice).percent.toFixed(1) }} %</span></template><template v-else><span>Total gastado</span><strong>{{ money(breakdown.total) }}</strong></template></div></div>
          <ul class="legend"><li v-for="row in breakdown.rows" :key="row.name"><div class="legend-top"><span class="legend-name"><i :style="{ background: row.color }"></i>{{ row.name }}</span><strong>{{ row.percent.toFixed(1) }} %</strong></div><div class="legend-track"><span :style="{ width: `${row.percent}%`, background: row.color }"></span></div><span class="legend-amount">{{ money(row.amount) }}</span></li></ul>
        </div>
      </template>
      <p v-else class="empty">No hay gastos registrados este mes.</p>
    </article>
    <article v-if="view !== 'breakdown'" class="activity-card recent">
      <header><div><h2>Últimos movimientos</h2><p>Actividad registrada en esta casa</p></div><q-btn flat no-caps color="primary" label="Ver todos" @click="$emit('show-movements')" /></header>
      <div v-if="recent.length" class="rows"><div v-for="row in recent" :key="row.id" class="row-item"><q-icon :name="row.kind === 'income' ? 'south_west' : 'north_east'" :class="row.kind" class="row-icon" size="18px" /><div class="row-description"><strong>{{ row.description }}</strong><span>{{ row.category || 'Sin categoría' }} · {{ row.occurred_on }}</span></div><strong :class="row.kind">{{ row.kind === 'income' ? '+' : '−' }} {{ money(row.original_amount_cents ?? row.amount_cents, row.original_currency || currency) }}</strong></div></div>
      <p v-else class="empty">Todavía no hay movimientos registrados.</p>
    </article>
  </section>
</template>

<style scoped>
@media (max-width: 600px) { .breakdown header p { display:none; } }
.dashboard-activity.single-view { display: block; margin-top: 0; height: 100%; }
.single-view .activity-card { min-height: 100%; }
.dashboard-activity{display:grid;grid-template-columns:minmax(240px,1fr) minmax(0,1.6fr);gap:16px;margin-top:16px}.activity-card{background:#fff;border:1px solid #e5edf4;border-radius:16px;padding:22px;min-width:0;box-shadow:0 2px 12px #173f5e08}.activity-card header{display:flex;justify-content:space-between;align-items:start;gap:12px}.activity-card h2{font-size:16px;font-weight:700;color:#24354a;margin:0}.activity-card p{font-size:12px;color:#6b7889;margin:5px 0}.breakdown-content{display:grid;grid-template-columns:minmax(170px,220px) minmax(0,1fr);align-items:center;gap:22px;margin-top:22px}.chart-wrap{display:grid;place-items:center}.donut{width:min(100%,210px);aspect-ratio:1;border-radius:50%;display:grid;place-items:center;padding:19px;box-shadow:0 12px 28px #0756a326}.donut-center{width:100%;height:100%;border-radius:50%;background:linear-gradient(145deg,#fff,#f5faff);display:flex;flex-direction:column;align-items:center;justify-content:center;gap:5px;text-align:center;box-shadow:inset 0 2px 9px #0756a312}.donut-center .q-icon{color:#0b78ad}.donut span{font-size:11px;color:#6b7889}.donut strong{font-size:clamp(12px,1.2vw,17px);color:#153b62;overflow-wrap:anywhere;max-width:92%}.legend{padding:0;margin:0;list-style:none;display:grid;gap:12px;overflow:visible}.legend li{min-width:0;font-size:12px}.legend-top{display:flex;justify-content:space-between;gap:10px;align-items:center}.legend-top strong{font-size:12px;color:#24354a;white-space:nowrap}.legend-name{display:flex;align-items:center;gap:8px;min-width:0;overflow-wrap:anywhere;font-weight:700;color:#344d66}.legend i{width:10px;height:10px;border-radius:3px;flex:none}.legend-track{height:6px;background:#edf3f7;border-radius:8px;overflow:hidden;margin:7px 0 4px 18px}.legend-track span{display:block;height:100%;border-radius:8px}.legend-amount{display:block;color:#708297;margin-left:18px;font-size:11px}.rows{margin-top:12px}.row-item{display:flex;align-items:center;gap:12px;padding:12px 0;border-top:1px solid #eef2f5;font-size:13px}.row-icon{padding:9px;border-radius:50%;background:#eff5f8}.row-description{display:flex;flex:1;min-width:0;flex-direction:column;gap:3px}.row-description strong{overflow-wrap:anywhere}.row-description span{color:#748395;font-size:12px}.income{color:#16845c}.expense{color:#c64e4e}.empty{padding:24px 0}@media(max-width:750px){.dashboard-activity{grid-template-columns:1fr}.activity-card{padding:18px}.row-item{flex-wrap:wrap}.row-description{flex-basis:55%}}@media(max-width:560px){.breakdown-content{grid-template-columns:1fr;gap:20px}.donut{width:190px}.legend{max-height:none}}
</style>

<style scoped>
@media(max-width: 420px) {
  .row-item { display: grid; grid-template-columns: auto minmax(0, 1fr); }
  .row-item > strong { grid-column: 2; overflow-wrap: anywhere; }
  .legend li { flex-wrap: wrap; }
  .activity-card header { flex-wrap: wrap; }
}
.pie-chart{width:min(100%,250px);height:auto;overflow:visible;filter:drop-shadow(0 10px 16px #174e7428)}
.pie-slice{cursor:pointer;transform-origin:125px 125px;transition:transform .22s ease,filter .22s ease,opacity .22s ease;outline:none}
.pie-slice.is-active,.pie-slice:focus-visible{transform:translate(var(--dx),var(--dy)) scale(1.025);filter:drop-shadow(0 5px 6px #173f5e66)}
.pie-slice.is-muted{opacity:.55}
.pie-slice:focus-visible{stroke:#173f5e;stroke-width:2}
.slice-detail{min-height:47px;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:3px;text-align:center;font-size:12px;color:#708297}
.slice-detail strong{font-size:15px;color:#24354a}
@media(prefers-reduced-motion:reduce){.pie-slice{transition:none}}
</style>
