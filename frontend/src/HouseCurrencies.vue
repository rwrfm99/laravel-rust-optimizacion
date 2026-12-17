<script setup>
import { ref, watch } from 'vue'
import { localDate } from './loans.js'
const props = defineProps({ house: { type: Object, required: true }, api: { type: Function, required: true }, isAdmin: Boolean })
const emit = defineEmits(['updated'])
const busy = ref(false), error = ref(''), notice = ref(''), rates = ref([])
const enabled = ref(false), currencies = ref([]), rateCurrency = ref(null), rate = ref(''), date = ref(localDate())
let version = 0
async function load() {
  const id = props.house.id, current = ++version
  enabled.value = !!props.house.multicurrency
  currencies.value = props.house.currencies?.length ? [...props.house.currencies] : [props.house.currency]
  rateCurrency.value = null; rates.value = []; error.value = ''; notice.value = ''
  try { const result = await props.api(`/houses/${id}/exchange-rates`); if (current === version) rates.value = result.rates }
  catch (e) { if (current === version) error.value = e.message }
}
async function saveSettings() {
  busy.value = true; error.value = ''; notice.value = ''
  try {
    const result = await props.api(`/houses/${props.house.id}/currency-settings`, { method: 'PUT', body: JSON.stringify({ multicurrency: enabled.value, currencies: [...new Set([props.house.currency, ...currencies.value])] }) })
    emit('updated', result.house); notice.value = 'Configuración de monedas guardada.'
  } catch (e) { error.value = e.message } finally { busy.value = false }
}
async function saveRate() {
  busy.value = true; error.value = ''; notice.value = ''
  try {
    const match = String(rate.value).trim().match(/^(\d{1,7})(?:[.,](\d{1,8}))?$/)
    if (!match || !rateCurrency.value || !date.value) throw new Error('Selecciona una moneda, fecha y tasa positiva con hasta ocho decimales.')
    const scaled = Number(match[1]) * 100000000 + Number((match[2] || '').padEnd(8, '0'))
    if (!Number.isSafeInteger(scaled) || scaled <= 0) throw new Error('Introduce una tasa positiva válida.')
    await props.api(`/houses/${props.house.id}/exchange-rates`, { method: 'POST', body: JSON.stringify({ currency: rateCurrency.value, effective_on: date.value, rate_scaled: scaled }) })
    await load(); notice.value = 'Tasa guardada.'; rate.value = ''
  } catch (e) { error.value = e.message } finally { busy.value = false }
}
watch(() => props.house.id, load, { immediate: true })
</script>

<template>
  <section class="currency-card" aria-label="Monedas y tasas de cambio">
    <h2>Monedas y tasas de cambio</h2><p>Moneda base: <strong>{{ house.currency }}</strong>. Los movimientos conservan la tasa usada al registrarlos.</p>
    <q-banner v-if="error" role="alert" class="error">{{ error }}</q-banner><p v-if="notice" role="status">{{ notice }}</p>
    <template v-if="isAdmin">
      <q-toggle v-model="enabled" label="Casa multimoneda" :disable="busy" />
      <q-select v-if="enabled" v-model="currencies" :options="[...new Set([house.currency, 'EUR', 'USD', 'CUP'])]" multiple use-chips outlined label="Monedas habilitadas" hint="La moneda base siempre permanece habilitada. Los importes usan dos decimales." :disable="busy" />
      <q-btn no-caps color="primary" label="Guardar monedas" :loading="busy" @click="saveSettings" />
      <q-form v-if="house.multicurrency" class="rate-form" @submit="saveRate"><h3>Registrar tasa manual</h3><p>Indica cuántas unidades de {{ house.currency }} equivalen a una unidad de la moneda elegida.</p><q-select v-model="rateCurrency" :options="(house.currencies || []).filter(c => c !== house.currency)" outlined label="Moneda" :disable="busy" required /><q-input v-model="rate" outlined inputmode="decimal" :label="`1 unidad equivale a (${house.currency})`" :disable="busy" required /><q-input v-model="date" type="date" outlined stack-label label="Vigente desde" :disable="busy" required /><q-btn type="submit" no-caps color="primary" label="Guardar tasa" :loading="busy" /></q-form>
    </template>
    <p v-else>{{ house.multicurrency ? 'Esta casa usa varias monedas.' : 'Esta casa usa una sola moneda.' }}</p>
    <div v-if="rates.length"><h3>Tasas registradas</h3><div v-for="r in rates" :key="`${r.currency}-${r.effective_on}`" class="rate-row"><span>{{ r.effective_on }} · 1 {{ r.currency }}</span><strong>{{ (r.rate_scaled / 100000000).toLocaleString('es-ES', { maximumFractionDigits: 8 }) }} {{ house.currency }}</strong></div></div>
  </section>
</template>
<style scoped>
.currency-card{background:#fff;border:1px solid #dce8f1;border-radius:15px;margin-top:20px;padding:22px 26px;display:grid;gap:12px}.currency-card h2{font-size:17px;margin:0}.currency-card h3{font-size:15px;margin:0}.currency-card p{font-size:13px;color:#52677f;margin:0}.rate-form{display:grid;gap:12px;border-top:1px solid #dce8f1;padding-top:16px}.rate-row{display:flex;justify-content:space-between;gap:12px;padding:8px 0;font-size:13px}.error{background:#fff0f0;color:#a53535}
</style>
