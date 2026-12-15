<script setup>
import { computed, onMounted, reactive, ref, watch } from 'vue'
import HouseProfile from './HouseProfile.vue'
import ElectricityEstimate from './ElectricityEstimate.vue'

const props = defineProps({ api: { type: Function, required: true }, isAdmin: Boolean })
const houses = ref([]), selected = ref(null), transactions = ref([]), budgets = ref([]), users = ref([]), memberships = ref([])
const catalog = ref([])
const busy = ref(false), error = ref(''), message = ref(''), dialog = ref('')
const loadingHouses = ref(true), housesLoaded = ref(false), loadingHouse = ref(false), houseReady = ref(false), houseError = ref('')
let houseLoadVersion = 0
const houseForm = reactive({ name: '', currency: 'USD' })
const movement = reactive({ kind: 'expense', description: '', category_key: null, element_key: null, amount: '', occurred_on: new Date().toLocaleDateString('en-CA') })
const budgetForm = reactive({ category: '', month: new Date().toLocaleDateString('en-CA').slice(0, 7), amount: '' })
const member = ref(null)
const activeHouse = computed(() => houses.value.find(h => h.id === selected.value))
const categories = computed(() => catalog.value.filter(category => category.kind === movement.kind))
const selectedCategory = computed(() => categories.value.find(category => category.key === movement.category_key))
const selectedElement = computed(() => selectedCategory.value?.elements.find(element => element.key === movement.element_key))
const expenseCategories = computed(() => catalog.value.filter(category => category.kind === 'expense').map(category => category.name))
const income = computed(() => transactions.value.filter(t => t.kind === 'income').reduce((sum, t) => sum + t.amount_cents, 0))
const expense = computed(() => transactions.value.filter(t => t.kind === 'expense').reduce((sum, t) => sum + t.amount_cents, 0))
const availableUsers = computed(() => users.value.filter(u => !memberships.value.some(m => m.user_id === u.id)))
const currency = value => `${activeHouse.value?.currency || ''} ${(value / 100).toLocaleString('es-VE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`

async function run(action) {
  busy.value = true; error.value = ''; message.value = ''
  try { await action() } catch (e) { error.value = e.message } finally { busy.value = false }
}
function openDialog(name) { error.value = ''; dialog.value = name }
async function loadHouses() {
  houses.value = (await props.api('/houses')).houses
  if (!houses.value.some(h => h.id === selected.value)) selected.value = houses.value[0]?.id ?? null
}
async function loadHouse() {
  const version = ++houseLoadVersion
  houseReady.value = false; houseError.value = ''
  transactions.value = []; budgets.value = []; memberships.value = []
  if (!selected.value) { loadingHouse.value = false; return }
  const id = selected.value
  loadingHouse.value = true
  try {
    const [data, budgetData, members] = await Promise.all([
      props.api(`/houses/${id}/transactions`),
      props.api(`/houses/${id}/budgets`),
      props.isAdmin ? props.api(`/houses/${id}/memberships`) : Promise.resolve({ memberships: [] })
    ])
    if (version !== houseLoadVersion || selected.value !== id) return
    transactions.value = data.transactions; budgets.value = budgetData.budgets; memberships.value = members.memberships
    houseReady.value = true
  } catch (e) {
    if (version === houseLoadVersion && selected.value === id) houseError.value = `No se pudieron cargar los datos de esta casa. ${e.message}`
  } finally {
    if (version === houseLoadVersion) loadingHouse.value = false
  }
}
async function loadInitial() {
  loadingHouses.value = true; error.value = ''
  try {
    const catalogData = await props.api('/catalog'); catalog.value = catalogData.categories
    if (props.isAdmin) users.value = (await props.api('/users')).users
    await loadHouses(); housesLoaded.value = true
  } catch (e) { error.value = `No se pudo cargar la información inicial. ${e.message}` }
  finally { loadingHouses.value = false }
}
async function createHouse() { await run(async () => {
  const data = await props.api('/houses', { method: 'POST', body: JSON.stringify(houseForm) })
  await loadHouses(); selected.value = data.house.id; houseForm.name = ''; dialog.value = ''; message.value = 'Casa creada.'
}) }
async function createMovement() { await run(async () => {
  if (!/^\d+(?:[.,]\d{1,2})?$/.test(String(movement.amount))) throw new Error('Introduce un importe válido con hasta dos decimales.')
  const amount_cents = Math.round(Number(String(movement.amount).replace(',', '.')) * 100)
  await props.api(`/houses/${selected.value}/transactions`, { method: 'POST', body: JSON.stringify({ ...movement, amount_cents }) })
  movement.description = ''; movement.category_key = null; movement.element_key = null; movement.amount = ''; dialog.value = ''; await loadHouse(); message.value = 'Movimiento registrado.'
}) }
async function createBudget() { await run(async () => {
  if (!/^\d+(?:[.,]\d{1,2})?$/.test(String(budgetForm.amount))) throw new Error('Introduce un importe válido con hasta dos decimales.')
  const amount_cents = Math.round(Number(String(budgetForm.amount).replace(',', '.')) * 100)
  await props.api(`/houses/${selected.value}/budgets`, { method: 'POST', body: JSON.stringify({ ...budgetForm, amount_cents }) })
  budgetForm.category = ''; budgetForm.amount = ''; dialog.value = ''; await loadHouse(); message.value = 'Presupuesto guardado.'
}) }
function movementElement(t) { return catalog.value.find(c => c.kind === t.kind && c.name === t.category)?.elements.find(e => e.key === t.element_key) }
function budgetSpent(budget) { return transactions.value.filter(t => t.kind === 'expense' && t.category === budget.category && t.occurred_on.startsWith(budget.month)).reduce((sum, t) => sum + t.amount_cents, 0) }
async function addMember() { if (!member.value) return; await run(async () => {
  await props.api(`/houses/${selected.value}/memberships`, { method: 'POST', body: JSON.stringify({ user_id: member.value }) })
  member.value = null; await loadHouse(); message.value = 'Usuario asignado.'
}) }
async function removeMember(id) { await run(async () => {
  await props.api(`/houses/${selected.value}/memberships/${id}`, { method: 'DELETE' }); await loadHouse(); message.value = 'Asignación retirada.'
}) }
watch(selected, () => { member.value = null; void loadHouse() }, { flush: 'sync' })
watch(() => movement.kind, () => { movement.category_key = null; movement.element_key = null })
watch(() => movement.category_key, () => { movement.element_key = null })
function updateHouse(house) { houses.value = houses.value.map(current => current.id === house.id ? house : current); message.value = 'Datos de la casa actualizados.' }
onMounted(loadInitial)
</script>

<template>
  <div class="finance">
    <div class="finance-top"><div><div class="eyebrow"><span></span> TU ESPACIO FINANCIERO</div><h1>Tu dinero, más claro<span class="accent">.</span></h1><p class="lead">Organiza los ingresos y gastos de cada casa en un solo lugar.</p></div><q-btn v-if="isAdmin" outline no-caps class="secondary-button" icon="add_home" label="Nueva casa" :disable="loadingHouses || !housesLoaded || busy" @click="openDialog('house')" /></div>
    <q-banner v-if="error && !dialog" class="message error-message" role="alert" rounded>{{ error }}</q-banner><q-banner v-if="message" class="message success-message" role="status" rounded>{{ message }}</q-banner>
    <div v-if="loadingHouses" class="finance-empty" role="status">Cargando casas...</div>
    <div v-else-if="!housesLoaded" class="finance-empty"><p>No se pudo obtener la lista de casas.</p><q-btn flat no-caps color="primary" label="Reintentar" @click="loadInitial" /></div>
    <div v-else-if="houses.length" class="house-bar"><div><span class="small-label">CASA SELECCIONADA</span><q-select v-model="selected" :options="houses.map(h => ({ label: h.name, value: h.id }))" emit-value map-options borderless dense class="house-select" aria-label="Casa seleccionada" :disable="busy || !!dialog" /></div><q-btn unelevated no-caps class="primary-button" icon="add" label="Registrar movimiento" :disable="!houseReady || busy" @click="openDialog('movement')" /></div>
    <div v-else class="finance-empty"><q-icon name="home_work" size="32px" /><h2>Aún no tienes casas disponibles</h2><p>{{ isAdmin ? 'Crea una casa para empezar a registrar sus movimientos.' : 'Un administrador debe asignarte una casa para comenzar.' }}</p></div>
    <div v-if="activeHouse && loadingHouse" class="finance-empty" role="status">Cargando los datos de {{ activeHouse.name }}...</div>
    <div v-else-if="activeHouse && houseError" class="finance-empty"><p role="alert">{{ houseError }}</p><q-btn flat no-caps color="primary" label="Reintentar" @click="loadHouse" /></div>
    <template v-if="activeHouse && houseReady">
      <HouseProfile :house="activeHouse" :api="api" :is-admin="isAdmin" @updated="updateHouse" />
      <ElectricityEstimate :house="activeHouse" />
      <div class="table-card catalog-card"><q-expansion-item icon="category" label="Categorías y elementos" caption="Consulta las opciones predeterminadas"><div class="catalog-groups"><section v-for="kind in ['expense', 'income']" :key="kind"><h3>{{ kind === 'expense' ? 'Gastos' : 'Ingresos' }}</h3><q-list><q-expansion-item v-for="category in catalog.filter(c => c.kind === kind)" :key="category.key" :icon="category.icon" :label="category.name" dense><div class="catalog-elements"><q-chip v-for="element in category.elements" :key="element.key" :icon="element.icon" dense>{{ element.name }}</q-chip></div></q-expansion-item></q-list></section></div></q-expansion-item></div>
      <div class="finance-stats"><article><span>INGRESOS TOTALES</span><strong>{{ currency(income) }}</strong><small>Movimientos registrados</small></article><article><span>GASTOS TOTALES</span><strong>{{ currency(expense) }}</strong><small>Movimientos registrados</small></article><article class="balance"><span>BALANCE</span><strong>{{ currency(income - expense) }}</strong><small>Ingresos menos gastos</small></article></div>
      <div class="table-card"><div class="table-heading"><div><h2>Presupuestos mensuales</h2><p>Compara tus gastos con el límite de cada categoría.</p></div><q-btn flat no-caps color="primary" icon="add" label="Añadir" @click="openDialog('budget')" /></div><div class="member-content"><div v-for="b in budgets" :key="b.id" class="budget-row"><div><strong>{{ b.category }}</strong><span>{{ b.month }}</span></div><div class="budget-numbers">{{ currency(budgetSpent(b)) }} / {{ currency(b.amount_cents) }}<q-linear-progress :aria-label="`Presupuesto de ${b.category}, ${b.month}`" :aria-valuetext="`${currency(budgetSpent(b))} de ${currency(b.amount_cents)}`" :value="Math.min(budgetSpent(b) / b.amount_cents, 1)" :color="budgetSpent(b) > b.amount_cents ? 'negative' : 'primary'" rounded size="6px" /></div></div><p v-if="!budgets.length" class="member-hint">Crea un presupuesto para comenzar a planificar.</p><p v-else class="member-hint">La categoría debe coincidir exactamente con la del gasto.</p></div></div>
      <div class="table-card"><div class="table-heading"><div><h2>Movimientos</h2><p>Historial de {{ activeHouse.name }}</p></div><q-badge class="count-badge">{{ transactions.length }} registros</q-badge></div><div class="table-scroll"><table><thead><tr><th>DESCRIPCIÓN</th><th>CATEGORÍA</th><th>FECHA</th><th>IMPORTE</th></tr></thead><tbody><tr v-for="t in transactions" :key="t.id"><td><strong>{{ t.description }}</strong><span class="movement-kind">{{ t.kind === 'income' ? 'Ingreso' : 'Gasto' }}</span></td><td><q-icon v-if="movementElement(t)" :name="movementElement(t).icon" size="18px" class="catalog-icon" /> {{ t.category }}<span v-if="movementElement(t)" class="movement-kind">{{ movementElement(t).name }}</span></td><td>{{ t.occurred_on }}</td><td :class="t.kind === 'income' ? 'income' : 'expense'">{{ t.kind === 'income' ? '+' : '−' }} {{ currency(t.amount_cents) }}</td></tr><tr v-if="!transactions.length"><td colspan="4" class="empty">Todavía no hay movimientos. Registra el primero para ver tu balance.</td></tr></tbody></table></div></div>
      <div v-if="isAdmin" class="table-card member-card"><div class="table-heading"><div><h2>Acceso a esta casa</h2><p>Los administradores tienen acceso a todas las casas.</p></div></div><div class="member-content"><div class="member-add"><q-select v-model="member" :options="availableUsers.map(u => ({ label: `${u.name} · ${u.email}`, value: u.id }))" emit-value map-options outlined dense label="Seleccionar usuario" class="member-select" /><q-btn unelevated no-caps class="primary-button" label="Asignar" :disable="!member || busy" @click="addMember" /></div><div v-for="m in memberships" :key="m.id" class="member-row"><span>{{ users.find(u => u.id === m.user_id)?.name || `Usuario ${m.user_id}` }}</span><q-btn flat dense no-caps color="negative" label="Retirar acceso" :aria-label="`Retirar acceso a ${users.find(u => u.id === m.user_id)?.name || `Usuario ${m.user_id}`}`" :disable="busy" @click="removeMember(m.id)" /></div><p v-if="!memberships.length" class="member-hint">No hay usuarios asignados todavía.</p></div></div>
    </template>
    <q-dialog :model-value="!!dialog" @update:model-value="v => { if (!v) dialog = '' }"><q-card class="dialog-card"><q-card-section class="dialog-header"><div><div class="card-kicker">{{ dialog === 'house' ? 'ESPACIOS' : dialog === 'budget' ? 'PLANIFICACIÓN' : 'MOVIMIENTOS' }}</div><h2>{{ dialog === 'house' ? 'Nueva casa' : dialog === 'budget' ? 'Presupuesto mensual' : 'Registrar movimiento' }}</h2><p>{{ dialog === 'house' ? 'Cada casa tendrá sus propios movimientos y accesos.' : dialog === 'budget' ? 'Establece un límite para una categoría y un mes.' : 'Añade un ingreso o gasto manualmente.' }}</p></div><q-btn flat round dense icon="close" aria-label="Cerrar ventana" @click="dialog = ''" /></q-card-section><q-card-section><q-banner v-if="error" class="dialog-error" role="alert" rounded>{{ error }}</q-banner><q-form v-if="dialog === 'house'" class="form-stack" @submit="createHouse"><label>Nombre<q-input aria-label="Nombre de la casa" v-model="houseForm.name" outlined maxlength="100" required /></label><label>Moneda (código de tres letras)<q-input aria-label="Moneda" v-model="houseForm.currency" outlined maxlength="3" required hint="Por ejemplo: USD, VES o EUR" /></label><q-btn type="submit" unelevated no-caps class="primary-button" label="Crear casa" :loading="busy" /></q-form><q-form v-else-if="dialog === 'budget'" class="form-stack" @submit="createBudget"><label>Categoría<q-select aria-label="Categoría del presupuesto" v-model="budgetForm.category" :options="expenseCategories" outlined use-input new-value-mode="add-unique" :rules="[value => !!value || 'Selecciona una categoría']" hint="Selecciona una categoría o escribe una existente" /></label><label>Mes<q-input aria-label="Mes del presupuesto" v-model="budgetForm.month" outlined type="month" required /></label><label>Límite en {{ activeHouse?.currency }}<q-input aria-label="Límite del presupuesto" v-model="budgetForm.amount" outlined inputmode="decimal" required hint="Hasta dos decimales" /></label><q-btn type="submit" unelevated no-caps class="primary-button" label="Guardar presupuesto" :loading="busy" /></q-form><q-form v-else class="form-stack" @submit="createMovement"><label>Tipo<q-select aria-label="Tipo de movimiento" v-model="movement.kind" :options="[{ label: 'Gasto', value: 'expense' }, { label: 'Ingreso', value: 'income' }]" emit-value map-options outlined /></label><label>Descripción<q-input aria-label="Descripción" v-model="movement.description" outlined maxlength="150" required /></label><label>Categoría<q-select aria-label="Categoría del movimiento" v-model="movement.category_key" :options="categories.map(c => ({ label: c.name, value: c.key, icon: c.icon }))" emit-value map-options outlined :rules="[value => !!value || 'Selecciona una categoría']"><template #prepend><q-icon :name="selectedCategory?.icon || 'category'" /></template><template #option="scope"><q-item v-bind="scope.itemProps"><q-item-section avatar><q-icon :name="scope.opt.icon" /></q-item-section><q-item-section>{{ scope.opt.label }}</q-item-section></q-item></template></q-select></label><label>Elemento<q-select aria-label="Elemento del movimiento" v-model="movement.element_key" :options="(selectedCategory?.elements || []).map(e => ({ label: e.name, value: e.key, icon: e.icon }))" emit-value map-options outlined :disable="!selectedCategory" :rules="[value => !!value || 'Selecciona un elemento']"><template #prepend><q-icon :name="selectedElement?.icon || 'label_outline'" /></template><template #option="scope"><q-item v-bind="scope.itemProps"><q-item-section avatar><q-icon :name="scope.opt.icon" /></q-item-section><q-item-section>{{ scope.opt.label }}</q-item-section></q-item></template></q-select></label><label>Importe en {{ activeHouse?.currency }}<q-input aria-label="Importe del movimiento" v-model="movement.amount" outlined inputmode="decimal" required hint="Hasta dos decimales" /></label><label>Fecha<q-input aria-label="Fecha del movimiento" v-model="movement.occurred_on" outlined type="date" required /></label><q-btn type="submit" unelevated no-caps class="primary-button" label="Guardar movimiento" :loading="busy" /></q-form></q-card-section></q-card></q-dialog>
  </div>
</template>

<style scoped>
.finance-top{display:flex;justify-content:space-between;align-items:end;gap:20px}.finance-top+.message{margin-top:24px}.house-bar{display:flex;align-items:center;justify-content:space-between;gap:20px;margin-top:35px;padding:20px 24px;border:1px solid #e8ebf1;background:#fff;border-radius:14px}.small-label,.finance-stats span{font-size:10px;letter-spacing:1px;font-weight:700;color:#9098aa}.house-select{min-width:200px;font-size:17px;font-weight:700}.finance-stats{display:grid;grid-template-columns:repeat(3,1fr);gap:16px;margin-top:18px}.finance-stats article{background:white;border:1px solid #e9ebf1;border-radius:14px;padding:24px;display:flex;flex-direction:column;gap:10px}.finance-stats strong{font:800 26px Manrope,sans-serif;color:#252b3a}.finance-stats small{color:#9aa1af}.finance-stats .balance{background:#525fcf;border-color:#525fcf}.finance-stats .balance span,.finance-stats .balance strong,.finance-stats .balance small{color:white}.finance-empty{margin-top:35px;padding:45px;border:1px solid #e9ebf1;background:white;border-radius:16px;color:#6672d4}.finance-empty h2{font-size:20px;color:#252937;margin-top:15px}.finance-empty p{color:#8b92a1;margin-top:8px}.movement-kind{display:block;font-size:11px;color:#99a0ae;margin-top:4px}.income{color:#17875e;font-weight:700}.expense{color:#d16a5a;font-weight:700}.member-content{padding:0 27px 25px}.member-add{display:flex;gap:10px;max-width:550px}.member-select{flex:1}.member-row{display:flex;justify-content:space-between;align-items:center;border-top:1px solid #f0f1f5;margin-top:14px;padding-top:14px}.member-hint{color:#929aaa;font-size:13px;margin-top:16px}@media(max-width:650px){.finance-top,.house-bar{align-items:stretch;flex-direction:column}.finance-stats{grid-template-columns:1fr}.member-add{flex-direction:column}}
</style>

<style scoped>
.budget-row{display:flex;justify-content:space-between;gap:20px;padding:14px 0;border-top:1px solid #f0f1f5}.budget-row span{display:block;color:#9aa1af;font-size:12px;margin-top:5px}.budget-numbers{width:220px;text-align:right;font-size:13px;font-weight:700}.budget-numbers .q-linear-progress{margin-top:9px}@media(max-width:650px){.budget-row{flex-direction:column}.budget-numbers{width:100%;text-align:left}}
.catalog-groups{display:grid;grid-template-columns:1fr 1fr;gap:24px;padding:0 27px 24px}.catalog-groups h3{font-size:13px;line-height:1.4;font-weight:700;margin:0 0 8px;color:#555f76}.catalog-elements{padding:5px 8px 12px 38px}.catalog-elements .q-chip{background:#f3f4fb;color:#495375}.catalog-icon{color:#5d69cb}@media(max-width:650px){.catalog-groups{grid-template-columns:1fr}}
</style>
