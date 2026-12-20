<script setup>
import { dismissNotice } from './dismissNotice.js'
import { computed, onMounted, reactive, ref } from 'vue'
import ModuleHelp from './ModuleHelp.vue'
import { currencyFlag } from './currencies.js'

const props = defineProps({ api: { type: Function, required: true } })
const tab = ref('expense'), catalog = ref([]), countries = ref([]), currencyCatalog = ref([]), search = ref(''), busy = ref(false), loading = ref(true), error = ref(''), notice = ref(''), dialog = ref('')
const form = reactive({ key: '', name: '', icon: 'category', categoryId: null })
const country = reactive({ id: null, code: '', name: '' })
const currency = reactive({ id: null, code: '', name: '' })
const icons = computed(() => [...new Set(catalog.value.flatMap(category => [category.icon, ...category.elements.map(element => element.icon)]))].sort())
const visibleCategories = computed(() => catalog.value.filter(c => c.kind === tab.value))
const visibleCountries = computed(() => { const term = (search.value || '').trim().toLocaleLowerCase(); return countries.value.filter(c => `${c.name} ${c.code}`.toLocaleLowerCase().includes(term)) })
const visibleCurrencies = computed(() => { const term = (search.value || '').trim().toLocaleLowerCase(); return currencyCatalog.value.filter(c => `${c.name} ${c.code}`.toLocaleLowerCase().includes(term)) })
const dialogText = computed(() => {
  if (dialog.value === 'category') return ['Nueva categoría', 'La clave identifica este registro y no se podrá cambiar después.']
  if (dialog.value === 'element') return ['Nuevo elemento', 'La clave identifica este registro y no se podrá cambiar después.']
  if (dialog.value === 'country') return ['Editar país', 'El código permanece igual para conservar las casas asociadas.']
  if (dialog.value === 'currency') return ['Nueva moneda', 'El código identifica esta moneda y no se podrá cambiar después.']
  return ['Editar moneda', 'El código permanece igual para conservar las tasas e historial.']
})
async function load() {
  const [catalogData, countryData, currencyData] = await Promise.all([props.api('/catalog'), props.api('/countries'), props.api('/currencies')])
  catalog.value = catalogData.categories; countries.value = countryData.countries; currencyCatalog.value = currencyData.currencies
}
async function run(action) { busy.value = true; error.value = ''; notice.value = ''; try { await action() } catch (e) { error.value = e.message } finally { busy.value = false } }
function createCategory() { Object.assign(form, { key: '', name: '', icon: 'category', categoryId: null }); error.value = ''; dialog.value = 'category' }
function createElement(category) { Object.assign(form, { key: '', name: '', icon: 'category', categoryId: category.id }); error.value = ''; dialog.value = 'element' }
function editCountry(item) { Object.assign(country, { id: item.id, code: item.code, name: item.name }); error.value = ''; dialog.value = 'country' }
function createCurrency() { Object.assign(currency, { id: null, code: '', name: '' }); error.value = ''; dialog.value = 'currency' }
function editCurrency(item) { Object.assign(currency, { id: item.id, code: item.code, name: item.name }); error.value = ''; dialog.value = 'currency-edit' }
function keyFromName() { if (!form.key) form.key = form.name.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '_').replace(/^_+|_+$/g, '').slice(0, 60) }
async function save() { await run(async () => {
  if (dialog.value === 'country') await props.api(`/countries/${country.id}`, { method: 'PUT', body: JSON.stringify({ name: country.name }) })
  else if (dialog.value === 'currency') await props.api('/currencies', { method: 'POST', body: JSON.stringify({ code: currency.code, name: currency.name }) })
  else if (dialog.value === 'currency-edit') await props.api(`/currencies/${currency.id}`, { method: 'PUT', body: JSON.stringify({ name: currency.name }) })
  else {
    const path = dialog.value === 'category' ? '/categories' : `/categories/${form.categoryId}/elements`
    await props.api(path, { method: 'POST', body: JSON.stringify({ key: form.key, name: form.name, icon: form.icon, ...(dialog.value === 'category' ? { kind: tab.value } : {}) }) })
  }
  await load(); dialog.value = ''; notice.value = 'Cambios guardados.'
}) }
async function removeCategory(category) {
  if (!window.confirm(`¿Eliminar la categoría «${category.name}» y sus elementos?`)) return
  await run(async () => { await props.api(`/categories/${category.id}`, { method: 'DELETE' }); await load(); notice.value = 'Categoría eliminada.' })
}
async function removeElement(category, element) {
  if (!window.confirm(`¿Eliminar el elemento «${element.name}»?`)) return
  await run(async () => { await props.api(`/categories/${category.id}/elements/${element.id}`, { method: 'DELETE' }); await load(); notice.value = 'Elemento eliminado.' })
}
onMounted(async () => { await run(load); loading.value = false })
dismissNotice(notice)
</script>

<template>
  <section class="nomenclators">
    <teleport to="#module-heading-target">
      <div><h1>Nomencladores</h1><p>Administra categorías, monedas y países.</p></div>
    </teleport>
    <ModuleHelp module="nomencladores" />
    <q-banner v-if="error && !dialog" class="alert" role="alert" rounded>{{ error }} <q-btn flat no-caps label="Reintentar" @click="run(load)" /></q-banner><q-banner v-if="notice" class="success" role="status" rounded>{{ notice }}</q-banner>
    <div class="catalog-toolbar"><q-tabs v-model="tab" align="left" no-caps active-color="primary" indicator-color="primary" class="tabs"><q-tab name="expense" label="Gastos" /><q-tab name="income" label="Ingresos" /><q-tab name="currencies" label="Monedas" /><q-tab name="countries" label="Países" /></q-tabs><q-btn v-if="tab === 'expense' || tab === 'income'" unelevated no-caps color="primary" icon="add" label="Nueva categoría" @click="createCategory" /></div>
    <div v-if="loading" class="empty" role="status">Cargando nomencladores…</div>
    <template v-else-if="tab !== 'countries' && tab !== 'currencies'"><div v-if="!visibleCategories.length" class="empty">Aún no hay categorías.</div><div class="category-grid"><div v-for="category in visibleCategories" :key="category.id" class="category"><div class="category-head"><div class="category-title"><span class="icon"><q-icon :name="category.icon" size="21px" /></span><div><strong>{{ category.name }}</strong><small>{{ category.elements.length }} elementos</small></div></div><div class="catalog-actions"><q-btn flat no-caps color="primary" icon="add" label="Añadir elemento" @click="createElement(category)" /><q-btn flat round dense color="negative" icon="delete_outline" :aria-label="`Eliminar categoría ${category.name}`" @click="removeCategory(category)" /></div></div><div class="items"><span v-for="element in category.elements" :key="element.id" class="item"><q-icon :name="element.icon" size="18px" />{{ element.name }}<q-btn flat round dense size="sm" color="grey-7" icon="close" :aria-label="`Eliminar elemento ${element.name}`" @click="removeElement(category, element)" /></span><span v-if="!category.elements.length" class="hint">Sin elementos. Añade uno para registrar movimientos.</span></div></div></div><p class="hint note">Cada usuario administra su catálogo; los cambios no modifican los datos predeterminados de los demás.</p></template>
    <template v-else-if="tab === 'currencies'"><div class="country-search"><q-input v-model="search" outlined dense clearable label="Buscar moneda o código" /></div><div class="country-list"><div v-for="item in visibleCurrencies" :key="item.id" class="country-row"><span><img v-if="currencyFlag(item.code)" :src="currencyFlag(item.code)" class="flag" alt="" /><strong>{{ item.name }}</strong><small>{{ item.code }}</small></span></div><div v-if="!visibleCurrencies.length" class="empty">No se encontraron monedas.</div></div><p class="hint note">Las monedas y países son datos comunes del sistema.</p></template>
    <template v-else><div class="country-search"><q-input v-model="search" outlined dense clearable label="Buscar país o código" /></div><div class="country-list"><div v-for="item in visibleCountries" :key="item.id" class="country-row"><span><strong>{{ item.name }}</strong><small>{{ item.code }}</small></span></div><div v-if="!visibleCountries.length" class="empty">No se encontraron países.</div></div></template>
    <q-dialog :model-value="!!dialog" @update:model-value="v => { if (!v && !busy) dialog = '' }"><q-card class="editor"><q-card-section class="editor-title"><div><h2>{{ dialogText[0] }}</h2><p>{{ dialogText[1] }}</p></div><q-btn flat round dense icon="close" aria-label="Cerrar" :disable="busy" @click="dialog = ''" /></q-card-section><q-card-section><q-banner v-if="error" class="alert" role="alert" rounded>{{ error }}</q-banner><q-form class="editor-form" @submit="save"><template v-if="dialog === 'country'"><q-input v-model="country.code" outlined label="Código" readonly /><q-input v-model="country.name" outlined label="Nombre" maxlength="100" required /></template><template v-else-if="dialog === 'currency' || dialog === 'currency-edit'"><q-input v-model="currency.code" outlined label="Código" maxlength="3" :readonly="dialog === 'currency-edit'" hint="Tres letras, por ejemplo USD" /><q-input v-model="currency.name" outlined label="Nombre" maxlength="60" required /></template><template v-else><q-input v-model="form.name" outlined label="Nombre" maxlength="80" required @blur="keyFromName" /><q-input v-model="form.key" outlined label="Clave" maxlength="60" required hint="Minúsculas, números y guiones bajos" /><q-select v-model="form.icon" :options="icons" outlined label="Icono"><template #prepend><q-icon :name="form.icon" /></template><template #option="scope"><q-item v-bind="scope.itemProps"><q-item-section avatar><q-icon :name="scope.opt" /></q-item-section><q-item-section>{{ scope.opt }}</q-item-section></q-item></template></q-select></template><q-btn type="submit" unelevated no-caps color="primary" label="Guardar" :loading="busy" /></q-form></q-card-section></q-card></q-dialog>
  </section>
</template>

<style scoped>
.heading h1 { font-size: 23px; line-height: 1.3; letter-spacing: 0; color: #24354a; }
.heading{display:flex;align-items:end;justify-content:space-between;gap:20px}.heading h1{margin:0}.heading p,.editor-title p{color:#687285;line-height:1.6;margin-top:9px}.tabs{margin-top:28px;border-bottom:1px solid #e2e6ef}.category,.country-list{background:#fff;border:1px solid #e6e9f0;border-radius:14px;margin-top:15px;overflow:hidden}.category-head{display:flex;align-items:center;justify-content:space-between;gap:12px;padding:18px 20px}.catalog-actions{display:flex;align-items:center;gap:4px}.category-title{display:flex;align-items:center;gap:12px}.category-title div{display:flex;flex-direction:column;gap:3px}.category-title small,.country-row small,.hint{color:#737d8d;font-size:12px}.icon{width:40px;height:40px;display:grid;place-items:center;border-radius:10px;background:#eef0ff;color:#5865ce}.items{display:flex;flex-wrap:wrap;gap:8px;padding:0 20px 18px}.item{display:flex;align-items:center;gap:6px;background:#f5f6fa;color:#485368;border-radius:7px;padding:5px 7px 5px 9px;font-size:13px}.item .q-icon{color:#6570cf}.country-search{margin-top:22px;max-width:440px}.country-row{display:flex;justify-content:space-between;align-items:center;gap:10px;padding:13px 20px;border-bottom:1px solid #eef0f4}.country-row span{display:flex;align-items:center;gap:14px}.flag{width:24px;height:16px;border-radius:2px;flex:none}.country-row strong{font-size:14px}.empty{padding:30px;color:#687285}.alert,.success{margin-top:20px;background:#fff1f0;color:#a53535}.success{background:#eaf9f1;color:#287954}.note{margin-top:20px}.editor{width:440px;max-width:95vw;border-radius:16px;padding:12px}.editor-title{display:flex;justify-content:space-between}.editor h2{font-size:21px;font-weight:800}.editor-form{display:grid;gap:17px}.editor .alert{margin:0 0 16px}@media(max-width:650px){.heading{align-items:start;flex-direction:column}.category-head{align-items:start;flex-direction:column}.catalog-actions{width:100%;justify-content:space-between}}
</style>

<style scoped>
.category,.country-list{background:#fff;border:1px solid #e3edf5;border-radius:16px;box-shadow:0 2px 12px #173f5e0a;overflow:hidden}.category{margin-top:12px}.icon{background:#e8f5fc;color:#0756a3}.item{background:#f3f8fc;color:#294863;border-radius:9px}.item .q-icon{color:#087fb4}.editor{border-radius:16px}.heading h1{color:#24354a;letter-spacing:0}.country-row{border-color:#edf3f7}@media(max-width:650px){.heading{gap:12px}.catalog-actions{flex-wrap:wrap;gap:8px}.country-row{padding:12px}.items{padding:0 12px 14px}}
</style>

<style scoped>
.catalog-toolbar { display:flex; align-items:center; justify-content:space-between; gap:12px; padding:8px 14px; background:white; border:1px solid #e4ebf1; border-radius:16px; }
.catalog-toolbar .tabs { min-width:0; margin:0; flex:1; }
.category-grid { display:grid; grid-template-columns:repeat(4, minmax(0, 1fr)); gap:12px; margin-top:12px; align-items:start; }
.category-grid .category { margin:0; min-width:0; }
.category-grid .category-head { align-items:flex-start; flex-direction:column; padding:16px; }
.category-grid .catalog-actions { width:100%; justify-content:space-between; flex-wrap:wrap; }
.category-grid .items { padding:0 16px 16px; }
@media(max-width:1100px) { .category-grid { grid-template-columns:repeat(2, minmax(0, 1fr)); } }
@media(max-width:600px) { .category-grid { grid-template-columns:1fr; } }
@media(max-width:650px) { .catalog-toolbar { flex-wrap:wrap; } .catalog-toolbar .tabs { flex-basis:100%; } .catalog-toolbar .q-btn { margin-left:auto; } }
</style>
