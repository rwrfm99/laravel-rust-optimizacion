<script setup>
import { onBeforeUnmount, ref, watch } from 'vue'
import { searchPlaces } from './placeSearch.js'

const emit = defineEmits(['select'])
const query = ref(''), searching = ref(false), results = ref([]), error = ref(''), searched = ref(false)
const endpoint = import.meta.env.VITE_GEOCODER_URL || 'https://photon.komoot.io/api/'
let controller

async function search() {
  if (searching.value) return
  const term = query.value.trim()
  if (term.length < 3) { error.value = 'Escribe al menos tres caracteres para buscar.'; results.value = []; searched.value = false; return }
  error.value = ''; results.value = []; searched.value = false; searching.value = true
  controller = new AbortController()
  const timeout = setTimeout(() => controller?.abort(), 12000)
  try { const found = await searchPlaces(term, { endpoint, signal: controller.signal }); if (query.value.trim() === term) { results.value = found; searched.value = true } }
  catch (e) { if (query.value.trim() === term) error.value = e.name === 'AbortError' ? 'La búsqueda tardó demasiado. Inténtalo de nuevo o elige el punto en el mapa.' : (e.message === 'Failed to fetch' ? 'No se pudo conectar con el buscador. Revisa la conexión o elige el punto en el mapa.' : e.message) }
  finally { clearTimeout(timeout); controller = null; searching.value = false }
}
function choose(result) { emit('select', result); results.value = []; searched.value = false }
watch(query, () => { results.value = []; searched.value = false; error.value = '' })
onBeforeUnmount(() => controller?.abort())
</script>

<template>
  <div class="place-search">
    <div class="search-row"><q-input v-model="query" outlined dense maxlength="160" label="Buscar ciudad, calle o barrio" hint="Por ejemplo: Talavera de la Reina, Toledo" class="search-input" @keydown.enter.prevent="search" /><q-btn type="button" unelevated no-caps color="primary" icon="search" label="Buscar" :loading="searching" @click="search" /></div>
    <p class="privacy">Al buscar, el texto y tu dirección IP se envían a Photon de Komoot o al proveedor configurado.</p>
    <p v-if="error" class="search-error" role="alert">{{ error }}</p>
    <p v-else-if="searched && !results.length" class="search-status" role="status">No encontramos resultados. Prueba con otra dirección o una localidad cercana.</p>
    <div v-else-if="results.length" class="results" role="region" aria-label="Resultados de la búsqueda"><p class="result-title" role="status">Selecciona un resultado para ubicarlo en el mapa</p><button v-for="(result, index) in results" :key="`${result.latitude}-${result.longitude}-${index}`" type="button" class="result" @click="choose(result)"><q-icon name="place" size="19px" /><span>{{ result.label }}</span></button></div>
  </div>
</template>

<style scoped>
.place-search{display:grid;gap:8px}.search-row{display:flex;gap:9px;align-items:start}.search-input{flex:1;min-width:0}.privacy,.search-status,.result-title{font-size:12px;line-height:1.5;color:#626c7d;margin:0}.search-error{font-size:13px;line-height:1.5;color:#a53535;margin:0}.results{border:1px solid #e0e5ef;border-radius:9px;overflow:hidden;background:#fff}.result-title{padding:10px 12px;background:#f7f8fc}.result{display:flex;align-items:start;gap:9px;width:100%;border:0;border-top:1px solid #edf0f5;background:#fff;padding:11px 12px;text-align:left;color:#303746;font:inherit;font-size:13px;line-height:1.4;cursor:pointer}.result .q-icon{flex:none;color:#5865cc}.result:hover,.result:focus-visible{background:#eef1ff}.result:focus-visible{outline:2px solid #5361c9;outline-offset:-2px}@media(max-width:500px){.search-row{flex-direction:column}.search-input{width:100%}.search-row .q-btn{align-self:stretch}}
</style>
