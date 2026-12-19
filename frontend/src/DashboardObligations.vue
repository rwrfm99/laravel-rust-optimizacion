<script setup>
import { computed, ref, watch } from 'vue'
const props = defineProps({ api: { type: Function, required: true }, house: { type: Object, required: true } })
const emit = defineEmits(['show-debts', 'show-loans', 'show-financings'])
const debts = ref([]), loans = ref([]), financings = ref([]), loading = ref(true), error = ref('')
let version = 0
async function load() {
  const request = ++version, id = props.house.id
  loading.value = true; error.value = ''; debts.value = []; loans.value = []; financings.value = []
  try {
    const [d, l, f] = await Promise.all(['debts', 'loans', 'financings'].map(resource => props.api(`/houses/${id}/${resource}`)))
    if (request !== version || id !== props.house.id) return
    debts.value = d.debts; loans.value = l.loans; financings.value = f.financings
  } catch (e) { if (request === version) error.value = e.message }
  finally { if (request === version) loading.value = false }
}
watch(() => props.house.id, load, { immediate: true })
function totals(items) {
  const groups = new Map()
  for (const item of items) if (item.remaining_cents > 0) {
    const code = item.currency || props.house.currency
    groups.set(code, (groups.get(code) || 0) + item.remaining_cents)
  }
  return [...groups].map(([code, amount]) => `${code} ${(amount / 100).toLocaleString('es-ES', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`)
}
const owed = computed(() => totals([...debts.value, ...financings.value]))
const receivable = computed(() => totals(loans.value))
const upcoming = computed(() => [...debts.value.map(item => ({ ...item, kind: 'deuda' })), ...financings.value.map(item => ({ ...item, kind: 'financiamiento' }))].filter(item => item.remaining_cents > 0 && item.due_on).sort((a, b) => a.due_on.localeCompare(b.due_on)).slice(0, 3))
</script>

<template>
  <section class="obligations" aria-labelledby="obligations-title">
    <header><div><h2 id="obligations-title">Obligaciones financieras</h2><p>Importes pendientes por moneda</p></div><q-icon name="account_balance_wallet" color="primary" size="22px" /></header>
    <p v-if="loading" role="status">Cargando obligaciones…</p>
    <div v-else-if="error" role="alert"><p>No se pudieron cargar las obligaciones: {{ error }}</p><q-btn flat no-caps color="primary" label="Reintentar" @click="load" /></div>
    <template v-else>
      <div class="totals"><div><span>Yo debo</span><strong>{{ owed.length ? owed.join(' · ') : 'Sin importes pendientes' }}</strong><small>Deudas y financiamientos</small></div><div><span>Me deben</span><strong>{{ receivable.length ? receivable.join(' · ') : 'Sin importes pendientes' }}</strong><small>Préstamos otorgados</small></div></div>
      <div v-if="upcoming.length" class="upcoming"><h3>Vencimientos pendientes</h3><div v-for="item in upcoming" :key="`${item.kind}-${item.id}`"><span>{{ item.description || item.creditor || item.kind }}</span><strong>{{ item.due_on }}</strong></div></div>
      <div class="actions"><q-btn flat no-caps color="primary" label="Deudas" @click="emit('show-debts')" /><q-btn flat no-caps color="primary" label="Préstamos otorgados" @click="emit('show-loans')" /><q-btn flat no-caps color="primary" label="Financiamientos" @click="emit('show-financings')" /></div>
    </template>
  </section>
</template>

<style scoped>
.obligations{margin-top:16px;padding:22px;background:#fff;border:1px solid #e5edf4;border-radius:16px;box-shadow:0 2px 12px #173f5e08;color:#24354a}.obligations header{display:flex;justify-content:space-between;gap:12px}.obligations h2{font-size:16px;font-weight:700;margin:0}.obligations p,.obligations small{font-size:12px;color:#6b7889;margin:5px 0}.totals{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px;margin-top:18px}.totals>div{display:flex;flex-direction:column;gap:6px;padding:14px;background:#f7fafc;border-radius:12px}.totals span{font-size:12px;color:#64778a}.totals strong{font-size:17px;overflow-wrap:anywhere}.upcoming{margin-top:18px}.upcoming h3{font-size:13px;margin:0 0 8px}.upcoming div{display:flex;justify-content:space-between;gap:12px;padding:6px 0;font-size:12px}.actions{display:flex;flex-wrap:wrap;gap:4px;margin-top:12px}@media(max-width:600px){.obligations{padding:18px}.totals{grid-template-columns:1fr}}
</style>
