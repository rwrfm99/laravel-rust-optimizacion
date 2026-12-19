<script setup>
import { computed, nextTick, onBeforeUnmount, reactive, ref, watch } from 'vue'
import L from 'leaflet'
import 'leaflet/dist/leaflet.css'
import PlaceSearch from './PlaceSearch.vue'
import HouseCurrencies from './HouseCurrencies.vue'
import HouseMembers from './HouseMembers.vue'

const props = defineProps({ house: { type: Object, required: true }, countries: { type: Array, default: () => [] }, currencyCatalog: { type: Array, default: () => [] }, api: { type: Function, required: true } })
const emit = defineEmits(['updated', 'delete'])
const editing = ref(false), saving = ref(false), error = ref(''), locationError = ref(''), mapOpen = ref(false), mapElement = ref(null)
const form = reactive({ occupants: null, location_label: '', country_code: '', latitude: null, longitude: null })
const countryFilter = ref('')
const countryOptions = computed(() => props.countries.filter(country => `${country.name} ${country.code}`.toLocaleLowerCase().includes(countryFilter.value.toLocaleLowerCase())).map(country => ({ label: country.name, value: country.code })))
function filterCountries(value, update) { update(() => { countryFilter.value = value }) }
const countryChoice = ref(null)
let map, marker
const countryName = computed(() => props.countries.find(c => c.code === props.house.country_code)?.name || props.house.country_code)
function begin() {
  Object.assign(form, { occupants: props.house.occupants, location_label: props.house.location_label || '', country_code: props.house.country_code || '', latitude: props.house.latitude, longitude: props.house.longitude })
  countryChoice.value = form.country_code || null
  error.value = ''; locationError.value = ''; editing.value = true
}
function closeMap() { if (map) map.remove(); map = null; marker = null; mapOpen.value = false }
function close() { editing.value = false; closeMap() }
function place(lat, lng) {
  form.latitude = Number(lat.toFixed(6)); form.longitude = Number(lng.toFixed(6))
  if (map) {
    if (marker) marker.setLatLng([lat, lng])
    else marker = L.circleMarker([lat, lng], { radius: 9, color: '#fff', weight: 3, fillColor: '#4b58c8', fillOpacity: 1 }).addTo(map)
  }
}
async function openMap() {
  mapOpen.value = true; await nextTick()
  const hasPoint = form.latitude != null && form.longitude != null
  const center = hasPoint ? [Number(form.latitude), Number(form.longitude)] : (form.country_code === 'ES' ? [40.0, -4.0] : [20, 0])
  map = L.map(mapElement.value).setView(center, hasPoint ? 12 : (form.country_code === 'ES' ? 6 : 2))
  L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', { maxZoom: 19, attribution: '&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors' }).addTo(map)
  map.on('click', event => place(event.latlng.lat, event.latlng.lng))
  if (hasPoint) place(center[0], center[1])
  setTimeout(() => map?.invalidateSize(), 100)
}
function locate() {
  locationError.value = ''
  if (!navigator.geolocation) { locationError.value = 'La ubicación no está disponible en este navegador. Puedes elegir el punto en el mapa.'; return }
  navigator.geolocation.getCurrentPosition(position => {
    place(position.coords.latitude, position.coords.longitude)
    map?.setView([position.coords.latitude, position.coords.longitude], 13)
  }, () => { locationError.value = 'No se pudo obtener la ubicación. Puedes elegir el punto en el mapa.' }, { enableHighAccuracy: false, timeout: 10000, maximumAge: 60000 })
}
function selectPlace(result) {
  place(result.latitude, result.longitude)
  form.location_label = result.locationLabel
  if (result.countryCode) {
    form.country_code = result.countryCode
    countryChoice.value = result.countryCode
  }
  const zoom = ['country', 'state', 'county', 'city', 'town', 'village'].includes(result.type) ? 12 : 16
  map?.setView([result.latitude, result.longitude], zoom)
}
function clearLocation() { form.latitude = null; form.longitude = null; if (marker) { marker.remove(); marker = null } }
async function save() {
  saving.value = true; error.value = ''
  try {
    const payload = { occupants: form.occupants === null || form.occupants === '' ? null : Number(form.occupants), location_label: form.location_label.trim() || null, country_code: form.country_code.trim().toUpperCase() || null, latitude: form.latitude === null || form.latitude === '' ? null : Number(form.latitude), longitude: form.longitude === null || form.longitude === '' ? null : Number(form.longitude) }
    const data = await props.api(`/houses/${props.house.id}/profile`, { method: 'PUT', body: JSON.stringify(payload) })
    emit('updated', data.house); close()
  } catch (e) { error.value = e.message } finally { saving.value = false }
}
watch(() => props.house.id, close)
watch(countryChoice, value => { form.country_code = value || '' })
onBeforeUnmount(closeMap)
</script>

<template>
  <section class="profile-card" aria-labelledby="house-profile-title">
    <div class="profile-heading"><div><h2 id="house-profile-title">Configuración de {{ house.name }}</h2><p>Información para personalizar tus estimaciones.</p></div><div class="profile-actions"><q-btn v-if="house.is_owner" flat no-caps color="negative" icon="delete_outline" label="Eliminar casa" @click="emit('delete', house)" /><q-btn flat no-caps color="primary" icon="edit" label="Editar datos" @click="begin" /></div></div>
    <div class="profile-facts"><div><q-icon name="people_outline" size="21px" /><span><small>Habitantes</small><strong>{{ house.occupants ?? 'Sin indicar' }}</strong></span></div><div><q-icon name="place" size="21px" /><span><small>Ubicación</small><strong>{{ [house.location_label, countryName].filter(Boolean).join(', ') || 'Sin indicar' }}</strong></span></div></div>
    <q-dialog :model-value="editing" @update:model-value="value => { if (!value && !saving) close() }"><q-card class="profile-dialog"><q-card-section class="dialog-title"><div><h2>Datos de {{ house.name }}</h2><p>La ubicación y los habitantes son opcionales.</p></div><q-btn flat round dense icon="close" aria-label="Cerrar" :disable="saving" @click="close" /></q-card-section><q-card-section>
      <q-banner v-if="error" class="profile-error" role="alert" rounded>{{ error }}</q-banner>
      <q-form class="profile-form" @submit="save">
        <q-input v-model.number="form.occupants" outlined type="number" min="1" max="100" step="1" label="Número de habitantes" clearable />
        <q-select v-model="countryChoice" :options="countryOptions" emit-value map-options outlined clearable use-input input-debounce="0" label="País" @filter="filterCountries" />
        <q-input v-model="form.location_label" outlined maxlength="200" label="Localidad o lugar de residencia" hint="Por ejemplo: Talavera de la Reina, Toledo" />
        <div class="map-block"><strong>Ubicación en el mapa</strong><p>Opcional. Al abrir el mapa, OpenStreetMap recibe la zona mostrada. La ubicación del dispositivo se solicita solo si pulsas el botón correspondiente.</p><q-btn v-if="!mapOpen" outline no-caps color="primary" icon="map" label="Abrir mapa" @click="openMap" /><template v-else><PlaceSearch @select="selectPlace" /><div ref="mapElement" class="map" aria-label="Mapa para seleccionar una ubicación" /><p>Haz clic en el mapa para marcar una ubicación aproximada, o escribe las coordenadas.</p><div class="map-actions"><q-btn flat no-caps color="primary" icon="my_location" label="Usar mi ubicación" @click="locate" /><q-btn flat no-caps label="Quitar punto" @click="clearLocation" /></div><p v-if="locationError" role="alert" class="profile-error-text">{{ locationError }}</p></template><div class="coordinates"><q-input v-model.number="form.latitude" outlined dense type="number" step="any" min="-90" max="90" label="Latitud" /><q-input v-model.number="form.longitude" outlined dense type="number" step="any" min="-180" max="180" label="Longitud" /></div></div>
        <q-btn type="submit" unelevated no-caps color="primary" label="Guardar datos" :loading="saving" />
      </q-form>
    </q-card-section></q-card></q-dialog>
  </section>
  <HouseCurrencies :house="house" :currency-catalog="currencyCatalog" :api="api" @updated="emit('updated', $event)" />
  <HouseMembers v-if="house.is_owner" :house="house" :api="api" />
</template>

<style scoped>
.profile-card{background:#fff;border:1px solid #e9ebf1;border-radius:15px;margin-top:20px;padding:22px 26px}.profile-heading,.dialog-title{display:flex;justify-content:space-between;align-items:start;gap:15px}.profile-heading h2,.dialog-title h2{font-size:17px;font-weight:800}.profile-heading p,.dialog-title p,.map-block p{font-size:13px;color:#707989;margin:5px 0 0;line-height:1.5}.profile-facts{display:flex;gap:45px;flex-wrap:wrap;margin-top:22px}.profile-facts>div{display:flex;gap:10px;align-items:center;color:#5a65ca}.profile-facts span{display:flex;flex-direction:column;gap:4px}.profile-facts small{color:#747d8d}.profile-facts strong{color:#303746;font-size:14px}.profile-dialog{width:600px;max-width:95vw;border-radius:16px;padding:12px}.dialog-title h2{font-size:21px}.profile-form{display:grid;gap:17px}.profile-error{background:#fff0f0;color:#a53535;margin-bottom:15px}.map-block{display:grid;gap:10px}.map-block p{margin:0}.map{height:280px;border-radius:9px;border:1px solid #dfe2ea;z-index:0}.map-actions,.coordinates{display:flex;gap:10px;flex-wrap:wrap}.coordinates>*{flex:1;min-width:140px}.profile-error-text{color:#a53535!important}@media(max-width:600px){.profile-card{padding:20px}.profile-facts{gap:20px;flex-direction:column}}.profile-actions{display:flex;align-items:center;gap:6px;flex-wrap:wrap;justify-content:flex-end}@media(max-width:600px){.profile-heading{flex-wrap:wrap}.profile-actions{width:100%;justify-content:flex-start}}
</style>

<style scoped>
.profile-card{border-color:#e3edf5;border-radius:16px;box-shadow:0 2px 12px #173f5e0a}.profile-heading h2{color:#24354a}.profile-facts{gap:20px}.profile-facts>div{color:#0756a3}.profile-dialog{border-radius:16px}@media(max-width:600px){.profile-heading{flex-wrap:wrap}.profile-actions{display:flex;flex-wrap:wrap;gap:8px}.profile-facts{gap:15px}}
</style>
