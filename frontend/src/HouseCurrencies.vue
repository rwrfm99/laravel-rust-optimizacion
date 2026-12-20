<script setup>
import { dismissNotice } from './dismissNotice.js'
import { computed, ref, watch } from 'vue'
import { localDate } from './loans.js'
import { currencyFlag } from './currencies.js'
const props = defineProps({ house: { type: Object, required: true }, currencyCatalog: { type: Array, default: () => [] }, api: { type: Function, required: true } })
const emit = defineEmits(['updated'])
const busy = ref(false), error = ref(''), notice = ref(''), rates = ref([])
const enabled = ref(false), currencies = ref([]), rateCurrency = ref(null), rate = ref(''), date = ref(localDate())
const suggestion = ref(null), suggesting = ref(false)
const currencyFilter = ref('')
function filterCurrencies(value, update) { update(() => { currencyFilter.value = (value || '').trim().toLocaleLowerCase() }) }
const enabledOptions = computed(() => {
  const catalog = props.currencyCatalog.some(c => c.code === props.house.currency) ? props.currencyCatalog : [{ code: props.house.currency, name: '' }, ...props.currencyCatalog]
  const term = currencyFilter.value
  return catalog
    .filter(c => !term || `${c.code} ${c.name}`.toLocaleLowerCase().includes(term))
    .map(c => ({ label: c.code, value: c.code, name: c.name, flag: currencyFlag(c.code) }))
})
const rateCurrencyOptions = computed(() => (props.house.currencies || []).filter(c => c !== props.house.currency).map(c => ({ label: c, value: c, flag: currencyFlag(c) })))
let version = 0
async function load() {
  const id = props.house.id, current = ++version
  enabled.value = !!props.house.multicurrency
  currencies.value = props.house.currencies?.length ? [...props.house.currencies] : [props.house.currency]
  rateCurrency.value = null; rates.value = []; suggestion.value = null; currencyFilter.value = ''; error.value = ''; notice.value = ''
  try { const result = await props.api(`/houses/${id}/exchange-rates`); if (current === version) rates.value = result.rates }
  catch (e) { if (current === version) error.value = e.message }
}
async function suggestRate() {
  if (!rateCurrency.value || suggesting.value) return
  const houseId = props.house.id, currency = rateCurrency.value
  suggesting.value = true; error.value = ''; suggestion.value = null
  try {
    const result = await props.api(`/houses/${houseId}/exchange-rate-suggestions/${currency}`)
    if (houseId !== props.house.id || currency !== rateCurrency.value) return
    suggestion.value = result.suggestion
  } catch (e) { if (houseId === props.house.id && currency === rateCurrency.value) error.value = e.message }
  finally { suggesting.value = false }
}
function useSuggestion() {
  if (!suggestion.value) return
  rate.value = (suggestion.value.rate_scaled / 100000000).toFixed(8).replace(/\.?0+$/, '')
  date.value = suggestion.value.effective_on
  notice.value = 'Sugerencia aplicada al formulario. Revisa los datos y pulsa Guardar tasa.'
}
function editRate(existing) {
  rateCurrency.value = existing.currency
  rate.value = (existing.rate_scaled / 100000000).toFixed(8).replace(/\.?0+$/, '')
  date.value = existing.effective_on
  suggestion.value = null
  notice.value = `Editando la tasa de ${existing.currency} del ${existing.effective_on}. Guarda para actualizarla.`
}
watch(rateCurrency, () => { suggestion.value = null })
async function saveSettings() {
  busy.value = true; error.value = ''; notice.value = ''
  const houseId = props.house.id
  try {
    const result = await props.api(`/houses/${houseId}/currency-settings`, { method: 'PUT', body: JSON.stringify({ multicurrency: enabled.value, currencies: [...new Set([props.house.currency, ...currencies.value])] }) })
    if (houseId === props.house.id) { emit('updated', result.house); notice.value = 'Configuración de monedas guardada.' }
  } catch (e) { if (houseId === props.house.id) error.value = e.message } finally { busy.value = false }
}
async function saveRate() {
  busy.value = true; error.value = ''; notice.value = ''
  const houseId = props.house.id
  try {
    const match = String(rate.value).trim().match(/^(\d{1,7})(?:[.,](\d{1,8}))?$/)
    if (!match || !rateCurrency.value || !date.value) throw new Error('Selecciona una moneda, fecha y tasa positiva con hasta ocho decimales.')
    const scaled = Number(match[1]) * 100000000 + Number((match[2] || '').padEnd(8, '0'))
    if (!Number.isSafeInteger(scaled) || scaled <= 0) throw new Error('Introduce una tasa positiva válida.')
    await props.api(`/houses/${houseId}/exchange-rates`, { method: 'POST', body: JSON.stringify({ currency: rateCurrency.value, effective_on: date.value, rate_scaled: scaled }) })
    if (houseId === props.house.id) { await load(); notice.value = 'Tasa guardada o actualizada.'; rate.value = '' }
  } catch (e) { if (houseId === props.house.id) error.value = e.message } finally { busy.value = false }
}
watch(() => props.house.id, load, { immediate: true })
dismissNotice(notice)
</script>

<template>
  <section class="currency-card" aria-label="Monedas y tasas de cambio">
    <h2>Monedas y tasas de cambio</h2><p>Moneda base: <strong>{{ house.currency }}</strong>. Los movimientos conservan la tasa usada al registrarlos.</p>
    <q-banner v-if="error" role="alert" class="error">{{ error }}</q-banner><p v-if="notice" role="status">{{ notice }}</p>
    <q-toggle v-model="enabled" label="Casa multimoneda" :disable="busy" />
    <q-select v-if="enabled" v-model="currencies" :options="enabledOptions" emit-value map-options multiple use-chips use-input input-debounce="0" outlined label="Monedas habilitadas" hint="Escribe para buscar por código o nombre. La moneda base siempre permanece habilitada; registra nuevas monedas en Nomencladores → Monedas." :disable="busy" @filter="filterCurrencies"><template #option="scope"><q-item v-bind="scope.itemProps"><q-item-section v-if="scope.opt.flag" avatar><img :src="scope.opt.flag" class="opt-flag" alt="" /></q-item-section><q-item-section>{{ scope.opt.value }}<small v-if="scope.opt.name"> — {{ scope.opt.name }}</small></q-item-section></q-item></template></q-select>
    <q-btn no-caps color="primary" label="Guardar monedas" :loading="busy" @click="saveSettings" />
    <q-form v-if="house.multicurrency" class="rate-form" @submit="saveRate"><h3>Configurar tasa</h3><p>Indica cuántas unidades de {{ house.currency }} equivalen a una unidad de la moneda elegida. Puedes actualizar una tasa registrada editando la fecha y guardando el valor.</p><q-select v-model="rateCurrency" :options="rateCurrencyOptions" emit-value map-options outlined label="Moneda" :disable="busy || suggesting" required><template #option="scope"><q-item v-bind="scope.itemProps"><q-item-section v-if="scope.opt.flag" avatar><img :src="scope.opt.flag" class="opt-flag" alt="" /></q-item-section><q-item-section>{{ scope.opt.value }}</q-item-section></q-item></template></q-select><q-btn outline no-caps color="primary" icon="sync" label="Consultar tasa de referencia" :disable="!rateCurrency || busy" :loading="suggesting" @click="suggestRate" /><div v-if="suggestion" class="rate-suggestion" role="status"><strong>1 {{ suggestion.currency }} = {{ (suggestion.rate_scaled / 100000000).toLocaleString('es-ES', { maximumFractionDigits: 8 }) }} {{ suggestion.base }}</strong><p>Fuente: {{ suggestion.source }} · Fecha: {{ suggestion.effective_on }}. Tasa de referencia; aún no se ha guardado.</p><q-btn flat no-caps color="primary" label="Usar sugerencia" @click="useSuggestion" /></div><q-input v-model="rate" outlined inputmode="decimal" :label="`1 unidad equivale a (${house.currency})`" :disable="busy" required /><q-input v-model="date" type="date" outlined stack-label label="Vigente desde" :disable="busy" required /><q-btn type="submit" no-caps color="primary" label="Guardar / actualizar tasa" :loading="busy" /></q-form>
    <div v-if="rates.length"><h3>Tasas registradas</h3><div v-for="r in rates" :key="`${r.currency}-${r.effective_on}`" class="rate-row"><span>{{ r.effective_on }} · 1 {{ r.currency }}</span><strong>{{ (r.rate_scaled / 100000000).toLocaleString('es-ES', { maximumFractionDigits: 8 }) }} {{ house.currency }}</strong><q-btn flat dense no-caps color="primary" icon="edit" label="Editar" :disable="busy" @click="editRate(r)" /></div></div>
  </section>
</template>
<style scoped>
.currency-card{background:#fff;border:1px solid #dce8f1;border-radius:15px;margin-top:20px;padding:22px 26px;display:grid;gap:12px}.currency-card h2{font-size:17px;margin:0}.currency-card h3{font-size:15px;margin:0}.currency-card p{font-size:13px;color:#52677f;margin:0}.rate-form{display:grid;gap:12px;border-top:1px solid #dce8f1;padding-top:16px}.rate-row{display:flex;justify-content:space-between;gap:12px;padding:8px 0;font-size:13px}.error{background:#fff0f0;color:#a53535}
.rate-suggestion{border:1px solid #c9dff0;border-radius:10px;padding:14px;background:#f2f8fc;color:#173e62}.rate-suggestion p{margin-top:6px}.opt-flag{width:22px;height:15px;border-radius:2px;display:block}
</style>
