<script setup>
import { computed, onMounted, reactive, ref } from 'vue'

const props = defineProps({ api: { type: Function, required: true } })
const tab = ref('expense'), catalog = ref([]), countries = ref([]), search = ref(''), busy = ref(false), loading = ref(true), error = ref(''), notice = ref(''), dialog = ref('')
const form = reactive({ key: '', name: '', icon: 'category', categoryId: null })
const country = reactive({ id: null, code: '', name: '' })
const icons = computed(() => [...new Set(catalog.value.flatMap(category => [category.icon, ...category.elements.map(element => element.icon)]))].sort())
const visibleCategories = computed(() => catalog.value.filter(c => c.kind === tab.value))
const visibleCountries = computed(() => { const term = (search.value || '').trim().toLocaleLowerCase(); return countries.value.filter(c => `${c.name} ${c.code}`.toLocaleLowerCase().includes(term)) })
async function load() {
  const [catalogData, countryData] = await Promise.all([props.api('/catalog'), props.api('/countries')])
  catalog.value = catalogData.categories; countries.value = countryData.countries
}
async function run(action) { busy.value = true; error.value = ''; notice.value = ''; try { await action() } catch (e) { error.value = e.message } finally { busy.value = false } }
function createCategory() { Object.assign(form, { key: '', name: '', icon: 'category', categoryId: null }); error.value = ''; dialog.value = 'category' }
function createElement(category) { Object.assign(form, { key: '', name: '', icon: 'category', categoryId: category.id }); error.value = ''; dialog.value = 'element' }
function editCountry(item) { Object.assign(country, { id: item.id, code: item.code, name: item.name }); error.value = ''; dialog.value = 'country' }
function keyFromName() { if (!form.key) form.key = form.name.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '_').replace(/^_+|_+$/g, '').slice(0, 60) }
async function save() { await run(async () => {
  if (dialog.value === 'country') await props.api(`/countries/${country.id}`, { method: 'PUT', body: JSON.stringify({ name: country.name }) })
  else {
    const path = dialog.value === 'category' ? '/categories' : `/categories/${form.categoryId}/elements`
    await props.api(path, { method: 'POST', body: JSON.stringify({ key: form.key, name: form.name, icon: form.icon, ...(dialog.value === 'category' ? { kind: tab.value } : {}) }) })
  }
  await load(); dialog.value = ''; notice.value = 'Cambios guardados.'
}) }
onMounted(async () => { await run(load); loading.value = false })
</script>

<template>
  <section class="nomenclators">
    <div class="heading"><div><h1>Nomencladores</h1><p>Organiza las categorías, elementos y países disponibles en el sistema.</p></div><q-btn v-if="tab !== 'countries'" unelevated no-caps color="primary" icon="add" label="Nueva categoría" @click="createCategory" /></div>
    <q-banner v-if="error && !dialog" class="alert" role="alert" rounded>{{ error }} <q-btn flat no-caps label="Reintentar" @click="run(load)" /></q-banner><q-banner v-if="notice" class="success" role="status" rounded>{{ notice }}</q-banner>
    <q-tabs v-model="tab" align="left" no-caps active-color="primary" indicator-color="primary" class="tabs"><q-tab name="expense" label="Gastos" /><q-tab name="income" label="Ingresos" /><q-tab name="countries" label="Países" /></q-tabs>
    <div v-if="loading" class="empty" role="status">Cargando nomencladores…</div>
    <template v-else-if="tab !== 'countries'"><div v-if="!visibleCategories.length" class="empty">Aún no hay categorías.</div><div v-for="category in visibleCategories" :key="category.id" class="category"><div class="category-head"><div class="category-title"><span class="icon"><q-icon :name="category.icon" size="21px" /></span><div><strong>{{ category.name }}</strong><small>{{ category.elements.length }} elementos</small></div></div><q-btn flat no-caps color="primary" icon="add" label="Añadir elemento" @click="createElement(category)" /></div><div class="items"><span v-for="element in category.elements" :key="element.id" class="item"><q-icon :name="element.icon" size="18px" />{{ element.name }}</span><span v-if="!category.elements.length" class="hint">Sin elementos. Añade uno para registrar movimientos.</span></div></div><p class="hint note">Los nombres y claves existentes se conservan para proteger el historial y los presupuestos.</p></template>
    <template v-else><div class="country-search"><q-input v-model="search" outlined dense clearable label="Buscar país o código" /></div><div class="country-list"><div v-for="item in visibleCountries" :key="item.id" class="country-row"><span><strong>{{ item.name }}</strong><small>{{ item.code }}</small></span><q-btn flat dense no-caps color="primary" label="Editar nombre" :aria-label="`Editar nombre de ${item.name}`" @click="editCountry(item)" /></div><div v-if="!visibleCountries.length" class="empty">No se encontraron países.</div></div></template>
    <q-dialog :model-value="!!dialog" @update:model-value="v => { if (!v && !busy) dialog = '' }"><q-card class="editor"><q-card-section class="editor-title"><div><h2>{{ dialog === 'category' ? 'Nueva categoría' : dialog === 'element' ? 'Nuevo elemento' : 'Editar país' }}</h2><p>{{ dialog === 'country' ? 'El código permanece igual para conservar las casas asociadas.' : 'La clave identifica este registro y no se podrá cambiar después.' }}</p></div><q-btn flat round dense icon="close" aria-label="Cerrar" :disable="busy" @click="dialog = ''" /></q-card-section><q-card-section><q-banner v-if="error" class="alert" role="alert" rounded>{{ error }}</q-banner><q-form class="editor-form" @submit="save"><template v-if="dialog === 'country'"><q-input v-model="country.code" outlined label="Código" readonly /><q-input v-model="country.name" outlined label="Nombre" maxlength="100" required /></template><template v-else><q-input v-model="form.name" outlined label="Nombre" maxlength="80" required @blur="keyFromName" /><q-input v-model="form.key" outlined label="Clave" maxlength="60" required hint="Minúsculas, números y guiones bajos" /><q-select v-model="form.icon" :options="icons" outlined label="Icono"><template #prepend><q-icon :name="form.icon" /></template><template #option="scope"><q-item v-bind="scope.itemProps"><q-item-section avatar><q-icon :name="scope.opt" /></q-item-section><q-item-section>{{ scope.opt }}</q-item-section></q-item></template></q-select></template><q-btn type="submit" unelevated no-caps color="primary" label="Guardar" :loading="busy" /></q-form></q-card-section></q-card></q-dialog>
  </section>
</template>

<style scoped>
.heading{display:flex;align-items:end;justify-content:space-between;gap:20px}.heading h1{margin:0}.heading p,.editor-title p{color:#687285;line-height:1.6;margin-top:9px}.tabs{margin-top:28px;border-bottom:1px solid #e2e6ef}.category,.country-list{background:#fff;border:1px solid #e6e9f0;border-radius:14px;margin-top:15px;overflow:hidden}.category-head{display:flex;align-items:center;justify-content:space-between;gap:12px;padding:18px 20px}.category-title{display:flex;align-items:center;gap:12px}.category-title div{display:flex;flex-direction:column;gap:3px}.category-title small,.country-row small,.hint{color:#737d8d;font-size:12px}.icon{width:40px;height:40px;display:grid;place-items:center;border-radius:10px;background:#eef0ff;color:#5865ce}.items{display:flex;flex-wrap:wrap;gap:8px;padding:0 20px 18px}.item{display:flex;align-items:center;gap:6px;background:#f5f6fa;color:#485368;border-radius:7px;padding:7px 9px;font-size:13px}.item .q-icon{color:#6570cf}.country-search{margin-top:22px;max-width:440px}.country-row{display:flex;justify-content:space-between;align-items:center;gap:10px;padding:13px 20px;border-bottom:1px solid #eef0f4}.country-row span{display:flex;align-items:center;gap:14px}.country-row strong{font-size:14px}.empty{padding:30px;color:#687285}.alert,.success{margin-top:20px;background:#fff1f0;color:#a53535}.success{background:#eaf9f1;color:#287954}.note{margin-top:20px}.editor{width:440px;max-width:95vw;border-radius:16px;padding:12px}.editor-title{display:flex;justify-content:space-between}.editor h2{font-size:21px;font-weight:800}.editor-form{display:grid;gap:17px}.editor .alert{margin:0 0 16px}@media(max-width:650px){.heading{align-items:start;flex-direction:column}.category-head{align-items:start;flex-direction:column}}
</style>
