<script setup>
import { computed } from 'vue'
import { currencyTotals } from './currencySummary.js'
const props = defineProps({ house: { type: Object, required: true }, transactions: { type: Array, required: true }, month: { type: String, required: true } })
const rows = computed(() => (props.house.currencies || []).filter(code => code !== props.house.currency).map(code => {
  return { code, ...currencyTotals(props.transactions, props.month, code) }
}))
const money = (value, code) => `${code} ${(value / 100).toLocaleString('es-ES', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`
</script>

<template>
  <section v-if="house.multicurrency && rows.length" class="currency-summary" aria-label="Equivalentes históricos por moneda">
    <h3>Movimientos por moneda</h3>
    <p>Equivalencias fijadas al registrar cada movimiento en {{ month }}.</p>
    <div v-for="row in rows" :key="row.code" class="currency-row">
      <strong>{{ row.code }}</strong>
      <span v-if="row.missing">Sin equivalencia histórica en {{ row.missing }} {{ row.missing === 1 ? 'movimiento' : 'movimientos' }}; no se muestra el total.</span>
      <span v-else>Ingresos {{ money(row.income, row.code) }} · Gastos {{ money(row.expense, row.code) }} · Balance {{ money(row.income - row.expense, row.code) }}</span>
    </div>
  </section>
</template>

<style scoped>
.currency-summary{padding:20px 24px;background:#fff;border:1px solid #dce8f1;border-radius:14px;margin:18px 0;color:#1a314b}.currency-summary h3{font-size:16px;margin:0}.currency-summary p{font-size:12px;color:#52677f;margin:6px 0 12px}.currency-row{display:flex;gap:16px;align-items:baseline;padding:8px 0;border-top:1px solid #edf2f6;font-size:13px}.currency-row span{color:#52677f}@media(max-width:600px){.currency-row{flex-direction:column;gap:4px}.currency-summary{padding:18px}}
</style>
