<script setup>
import { computed, ref, watch } from 'vue'

const props = defineProps({ api: { type: Function, required: true }, houseId: { type: [String, Number], required: true } })
defineEmits(['show-accounts'])
const accounts = ref([]), balances = ref([]), loading = ref(false), error = ref('')
let version = 0
async function load() {
  const current = ++version, id = props.houseId
  accounts.value = []; balances.value = []; error.value = ''
  if (!id) { loading.value = false; return }
  loading.value = true
  try {
    const [accountData, balanceData] = await Promise.all([props.api(`/houses/${id}/bank-accounts`), props.api('/banking/sms/balances')])
    if (current !== version) return
    accounts.value = accountData.accounts
    balances.value = balanceData.balances.filter(b => Number(b.house_id) === Number(id))
  } catch (e) { if (current === version) error.value = e.message || 'No se pudieron cargar las cuentas.' }
  finally { if (current === version) loading.value = false }
}
watch(() => props.houseId, load, { immediate: true })
const items = computed(() => accounts.value.map(account => {
  const ambiguous = accounts.value.filter(other => other.bank_code === account.bank_code && other.card_last4 === account.card_last4).length !== 1
  const uniqueFincimex = account.bank_code === 'FINCIMEX' && accounts.value.filter(other => other.bank_code === 'FINCIMEX').length === 1
  const matched = balances.value.filter(b => b.bank_code === account.bank_code && ((b.card_last4 === account.card_last4 && (b.card_first6 ? b.card_first6 === account.card_first6 : !ambiguous)) || (uniqueFincimex && !b.card_first6 && !b.card_last4)))
  const latest = new Map()
  for (const b of matched) { const previous = latest.get(b.currency); if (!previous || new Date(b.sms_received_at) > new Date(previous.sms_received_at)) latest.set(b.currency, b) }
  return { ...account, balances: [...latest.values()], ambiguous: ambiguous && !latest.size }
}))
const money = b => `${b.currency} ${(b.available_balance_cents / 100).toLocaleString('es-ES', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`
</script>

<template>
  <section class="accounts-card" aria-labelledby="dashboard-accounts-title">
    <header><div><h2 id="dashboard-accounts-title">Cuentas</h2><p>Últimos saldos informados por SMS</p></div><q-btn flat no-caps color="primary" label="Ver cuentas" @click="$emit('show-accounts')" /></header>
    <p v-if="loading" role="status">Cargando cuentas…</p>
    <div v-else-if="error" role="alert"><p>{{ error }}</p><q-btn flat no-caps color="primary" label="Reintentar" @click="load" /></div>
    <p v-else-if="!items.length">Todavía no hay cuentas configuradas para esta casa.</p>
    <div v-else class="accounts-list"><article v-for="account in items" :key="account.id"><q-icon name="account_balance" size="20px" color="primary" /><div class="identity"><strong>{{ account.name }}</strong><small>{{ account.bank_code }} · ••••{{ account.card_last4 }}</small></div><div class="amounts"><template v-if="account.balances.length"><div v-for="balance in account.balances" :key="balance.currency"><strong>{{ money(balance) }}</strong><small>Recibido {{ new Date(balance.sms_received_at).toLocaleDateString('es-ES') }}</small></div></template><small v-else>{{ account.ambiguous ? 'Saldo sin identificar' : 'Sin saldo informado' }}</small></div></article></div>
    <p class="note">Los saldos reflejan el último SMS identificado y pueden no estar actualizados.</p>
  </section>
</template>
<style scoped>
.accounts-card{background:#fff;border:1px solid #e5edf4;border-radius:16px;padding:22px;box-shadow:0 2px 12px #173f5e08}.accounts-card header{display:flex;justify-content:space-between;align-items:start;gap:12px}.accounts-card h2{font-size:16px;font-weight:700;color:#24354a;margin:0}.accounts-card p,.accounts-card small{font-size:12px;color:#6b7889}.accounts-card p{margin:5px 0}.accounts-list{margin-top:12px}.accounts-list article{display:flex;align-items:center;gap:12px;padding:12px 0;border-top:1px solid #eef2f5}.identity{display:flex;flex:1;min-width:0;flex-direction:column;gap:3px}.identity strong{overflow-wrap:anywhere}.amounts{text-align:right}.amounts div{display:flex;flex-direction:column}.note{margin-top:14px!important}@media(max-width:650px){.accounts-card{padding:18px}.accounts-list article{flex-wrap:wrap}.amounts{margin-left:auto}}
</style>
