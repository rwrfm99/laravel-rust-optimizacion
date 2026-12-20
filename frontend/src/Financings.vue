<script setup>
import { dismissNotice } from './dismissNotice.js'
import { computed, onMounted, reactive, ref, watch } from 'vue'
import { parseCents } from './financialPlan.js'

const props = defineProps({ api: { type: Function, required: true }, house: { type: Object, required: true }, catalog: { type: Array, required: true } })
const emit = defineEmits(['payment-saved', 'payment-removed'])
const items = ref([]), loading = ref(false), busy = ref(false), error = ref(''), notice = ref('')
const dialog = ref(''), selected = ref(null), selectedPayment = ref(null)
let version = 0
const today = () => { const d = new Date(); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}` }
const blank = () => ({ description: '', creditor: '', item_kind: 'product', category_key: null, element_key: null, occurred_on: today(), due_on: '', amount: '', monthly: '', notes: '' })
const form = reactive(blank())
const categories = computed(() => props.catalog.filter(c => c.kind === 'expense'))
const category = computed(() => categories.value.find(c => c.key === form.category_key))
const element = computed(() => category.value?.elements?.find(item => item.key === form.element_key))
const payment = reactive({ amount: '', paid_on: today(), notes: '' })
const paymentReprices = computed(() => {
  if (!props.house.multicurrency || !selectedPayment.value) return false
  try { return parseCents(payment.amount) !== selectedPayment.value.amount_cents || payment.paid_on !== selectedPayment.value.paid_on } catch { return false }
})
const money = (cents, currency = props.house.currency) => `${currency} ${(cents / 100).toLocaleString('es-ES', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`
const totals = computed(() => {
  const groups = new Map()
  for (const i of items.value) {
    const currency = i.currency || props.house.currency
    const current = groups.get(currency) || { currency, total: 0, paid: 0, remaining: 0 }
    current.total += i.amount_cents; current.paid += i.paid_cents; current.remaining += i.remaining_cents
    groups.set(currency, current)
  }
  return [...groups.values()]
})
async function load() {
  const request = ++version, id = props.house.id
  loading.value = true; error.value = ''
  try {
    const result = await props.api(`/houses/${id}/financings`)
    if (request === version && id === props.house.id) items.value = result.financings
  } catch (e) { if (request === version) error.value = e.message }
  finally { if (request === version) loading.value = false }
}
function openCreate(item = null) { selected.value = item; Object.assign(form, item ? { description: item.description, creditor: item.creditor, item_kind: item.item_kind, category_key: item.category_key, element_key: item.element_key, occurred_on: item.occurred_on, due_on: item.due_on || '', amount: (item.amount_cents / 100).toFixed(2), monthly: item.monthly_payment_cents ? (item.monthly_payment_cents / 100).toFixed(2) : '', notes: item.notes || '' } : blank()); error.value = ''; dialog.value = item ? 'edit' : 'create' }
function openDeleteFinancing(item) { selected.value = item; error.value = ''; dialog.value = 'delete-financing' }
function openPayment(item, existing = null) { selected.value = item; selectedPayment.value = existing; Object.assign(payment, { amount: existing ? (existing.amount_cents / 100).toFixed(2) : '', paid_on: existing?.paid_on || today(), notes: existing?.notes || '' }); error.value = ''; dialog.value = 'payment' }
function openDelete(item, existing) { selected.value = item; selectedPayment.value = existing; error.value = ''; dialog.value = 'delete-payment' }
function close() { if (!busy.value) { dialog.value = ''; error.value = '' } }
async function save() {
  if (busy.value) return
  busy.value = true; error.value = ''; notice.value = ''
  const houseId = props.house.id
  try {
    if (dialog.value === 'create' || dialog.value === 'edit') {
      const amount = parseCents(form.amount), monthly = form.monthly ? parseCents(form.monthly) : null
      if (amount <= 0 || (monthly !== null && monthly <= 0)) throw new Error('Los importes deben ser mayores que cero.')
      await props.api(`/houses/${houseId}/financings${dialog.value === 'edit' ? `/${selected.value.id}` : ''}`, { method: dialog.value === 'edit' ? 'PUT' : 'POST', body: JSON.stringify({ description: form.description.trim(), creditor: form.creditor.trim(), item_kind: form.item_kind, category_key: form.category_key, element_key: form.element_key, occurred_on: form.occurred_on, due_on: form.due_on || null, amount_cents: amount, monthly_payment_cents: monthly, notes: form.notes.trim() || null }) })
      notice.value = dialog.value === 'edit' ? 'Financiamiento actualizado.' : 'Financiamiento registrado.'
    } else if (dialog.value === 'delete-financing') {
      await props.api(`/houses/${houseId}/financings/${selected.value.id}`, { method: 'DELETE' })
      notice.value = 'Financiamiento eliminado.'
    } else if (dialog.value === 'delete-payment') {
      const result = await props.api(`/houses/${houseId}/financings/${selected.value.id}/payments/${selectedPayment.value.id}`, { method: 'DELETE' })
      if (houseId === props.house.id) emit('payment-removed', result.transaction_id)
      notice.value = 'Pago y gasto vinculado eliminados.'
    } else {
      const amount = parseCents(payment.amount)
      if (amount <= 0 || amount > selected.value.remaining_cents + (selectedPayment.value?.amount_cents || 0)) throw new Error('El importe debe ser mayor que cero y no superar el saldo pendiente.')
      const result = await props.api(`/houses/${houseId}/financings/${selected.value.id}/payments${selectedPayment.value ? `/${selectedPayment.value.id}` : ''}`, { method: selectedPayment.value ? 'PUT' : 'POST', body: JSON.stringify({ amount_cents: amount, paid_on: payment.paid_on, notes: payment.notes.trim() || null }) })
      if (result.transaction) emit('payment-saved', result.transaction)
      notice.value = selectedPayment.value ? 'Pago y gasto vinculado actualizados.' : 'Pago registrado como gasto.'
    }
    if (houseId === props.house.id) { dialog.value = ''; await load() }
    else notice.value = ''
  } catch (e) { if (houseId === props.house.id) error.value = e.message }
  finally { busy.value = false }
}
watch(() => props.house.id, () => { version++; items.value = []; dialog.value = ''; notice.value = ''; void load() })
onMounted(load)
dismissNotice(notice)
</script>

<template>
  <section class="financings" aria-label="Financiamientos de la casa">
    <div class="explanation"><q-icon name="info_outline" size="20px" /><p>El importe financiado no se registra como ingreso. Cada pago se registra como gasto en su fecha.</p><q-btn class="financing-create" unelevated no-caps color="primary" icon="add" label="Nuevo financiamiento" :disable="loading || busy" @click="openCreate()" /></div>
    <q-banner v-if="notice" class="success" role="status">{{ notice }}</q-banner>
    <div v-if="loading" class="empty" role="status">Cargando financiamientos…</div>
    <div v-else-if="error && !dialog" class="empty" role="alert"><p>No se pudieron cargar los financiamientos. {{ error }}</p><q-btn flat no-caps color="primary" label="Reintentar" @click="load" /></div>
    <template v-else>
      <div v-for="group in totals" :key="group.currency" class="totals"><div><span>Total a pagar</span><strong>{{ money(group.total, group.currency) }}</strong></div><div><span>Pagado</span><strong>{{ money(group.paid, group.currency) }}</strong></div><div><span>Pendiente</span><strong>{{ money(group.remaining, group.currency) }}</strong></div></div>
      <div v-if="!items.length" class="empty"><q-icon name="receipt_long" size="30px" /><h3>Aún no hay financiamientos</h3><p>Añade una compra o servicio para empezar a controlar sus pagos.</p></div>
      <div v-else class="list">
        <article v-for="item in items" :key="item.id" class="item">
          <div class="item-head"><div><span class="type">{{ item.item_kind === 'service' ? 'Servicio' : 'Producto' }}</span><h3>{{ item.description }}</h3><p>{{ item.creditor }} · {{ item.occurred_on }}</p></div><q-badge :color="item.remaining_cents ? 'blue-grey-1' : 'green-1'" :text-color="item.remaining_cents ? 'blue-grey-9' : 'green-9'">{{ item.remaining_cents ? 'Pendiente' : 'Pagado' }}</q-badge></div>
          <div class="amounts"><div><span>Total a pagar</span><strong>{{ money(item.amount_cents, item.currency) }}</strong></div><div><span>Pagado</span><strong>{{ money(item.paid_cents, item.currency) }}</strong></div><div><span>Pendiente</span><strong>{{ money(item.remaining_cents, item.currency) }}</strong></div><div v-if="item.monthly_payment_cents"><span>Cuota mensual de referencia</span><strong>{{ money(item.monthly_payment_cents, item.currency) }}</strong></div></div>
          <div class="financing-progress"><div class="progress-label"><span>Progreso de pago</span><strong>{{ Math.round(Math.min(1, Math.max(0, item.paid_cents / item.amount_cents)) * 100) }} %</strong></div><q-linear-progress rounded size="10px" color="positive" track-color="blue-grey-1" :value="Math.min(1, Math.max(0, item.paid_cents / item.amount_cents))" :aria-label="`Progreso de pago de ${item.description}`" :aria-valuetext="`${money(item.paid_cents, item.currency)} pagados de ${money(item.amount_cents, item.currency)}`" /></div>
          <p v-if="item.currency !== house.currency" class="payment-note">La moneda de este financiamiento es {{ item.currency }}, distinta de la moneda actual de la casa. No se pueden registrar ni editar pagos sin conversión.</p>
          <p v-if="item.payments?.length" class="payment-note">Para modificar o eliminar el financiamiento, primero corrige o elimina sus pagos registrados.</p>
          <div v-else><q-btn flat dense no-caps color="primary" icon="edit" label="Editar" :disable="busy" @click="openCreate(item)" /><q-btn flat dense no-caps color="negative" icon="delete_outline" label="Eliminar" :disable="busy" @click="openDeleteFinancing(item)" /></div>
          <div class="actions"><span v-if="item.due_on">Vencimiento: {{ item.due_on }}</span><q-btn v-if="item.remaining_cents" outline no-caps color="primary" icon="add" label="Registrar pago" :disable="busy || item.currency !== house.currency" @click="openPayment(item)" /></div>
          <q-expansion-item v-if="item.payments?.length" dense label="Ver pagos registrados"><div v-for="p in item.payments" :key="p.id" class="payment-row"><span>{{ p.paid_on }}<span v-if="p.notes"> · {{ p.notes }}</span></span><strong>{{ money(p.amount_cents, item.currency) }}</strong><div><q-btn flat round dense icon="edit" color="primary" :disable="busy || item.currency !== house.currency" :aria-label="`Editar pago del ${p.paid_on}`" @click="openPayment(item, p)" /><q-btn flat round dense icon="delete_outline" color="negative" :disable="busy" :aria-label="`Eliminar pago del ${p.paid_on}`" @click="openDelete(item, p)" /></div></div></q-expansion-item>
        </article>
      </div>
    </template>
    <q-dialog :model-value="!!dialog" :persistent="busy" @update:model-value="v => { if (!v) close() }">
      <q-card class="editor"><q-card-section class="editor-heading"><div><h2>{{ dialog === 'create' ? 'Nuevo financiamiento' : dialog === 'edit' ? 'Editar financiamiento' : dialog === 'delete-financing' ? 'Eliminar financiamiento' : dialog === 'delete-payment' ? 'Eliminar pago' : selectedPayment ? 'Editar pago' : 'Registrar pago' }}</h2><p>{{ dialog === 'create' ? 'Registra el compromiso de una compra o un servicio.' : selected?.description }}</p></div><q-btn flat round dense icon="close" aria-label="Cerrar" :disable="busy" @click="close" /></q-card-section>
        <q-card-section><q-banner v-if="error" class="error" role="alert">{{ error }}</q-banner><q-form class="form" @submit="save">
          <template v-if="dialog === 'create' || dialog === 'edit'"><q-input v-model="form.description" outlined label="Producto o servicio" maxlength="150" required /><q-input v-model="form.creditor" outlined label="Proveedor o entidad" maxlength="150" required /><q-select v-model="form.item_kind" outlined label="Tipo" :options="[{label:'Producto',value:'product'},{label:'Servicio',value:'service'}]" emit-value map-options /><q-select :model-value="form.category_key" :options="categories" option-value="key" option-label="name" label="Categoría del gasto" emit-value map-options outlined :rules="[v => !!v || 'Selecciona una categoría']" @update:model-value="v => { form.category_key = v; form.element_key = null }">
            <template #prepend><q-icon :name="category?.icon || 'category'" aria-hidden="true" /></template>
            <template #option="scope"><q-item v-bind="scope.itemProps"><q-item-section avatar><q-icon :name="scope.opt.icon || 'category'" aria-hidden="true" /></q-item-section><q-item-section>{{ scope.opt.name }}</q-item-section></q-item></template>
          </q-select><q-select v-model="form.element_key" :options="category?.elements || []" option-value="key" option-label="name" label="Elemento del gasto" emit-value map-options outlined :disable="!category" :rules="[v => !!v || 'Selecciona un elemento']">
            <template #prepend><q-icon :name="element?.icon || 'label_outline'" aria-hidden="true" /></template>
            <template #option="scope"><q-item v-bind="scope.itemProps"><q-item-section avatar><q-icon :name="scope.opt.icon || 'label_outline'" aria-hidden="true" /></q-item-section><q-item-section>{{ scope.opt.name }}</q-item-section></q-item></template>
            <template #no-option><q-item><q-item-section>Esta categoría no tiene elementos.</q-item-section></q-item></template>
          </q-select><q-input v-model="form.amount" outlined inputmode="decimal" :label="`Total a pagar (${dialog === 'edit' ? selected.currency : house.currency})`" hint="Incluye los intereses y comisiones que conozcas." required /><q-input v-model="form.monthly" outlined inputmode="decimal" :label="`Cuota mensual prevista (${dialog === 'edit' ? selected.currency : house.currency}, opcional)`" hint="Se estima en el presupuesto desde el mes de adquisición; no registra pagos." /><q-input v-model="form.occurred_on" outlined type="date" label="Fecha de adquisición" stack-label :max="today()" required /><q-input v-model="form.due_on" outlined type="date" label="Vencimiento (opcional)" stack-label :min="form.occurred_on" /><q-input v-model="form.notes" outlined type="textarea" label="Notas (opcional)" maxlength="500" /></template>
          <template v-else-if="dialog === 'delete-financing'"><p>¿Eliminar el financiamiento de {{ selected.description }}? Solo es posible si no tiene pagos registrados.</p></template>
          <template v-else-if="dialog === 'delete-payment'"><p>¿Eliminar el pago de {{ money(selectedPayment.amount_cents, selected.currency) }} del {{ selectedPayment.paid_on }}? También se eliminará el gasto vinculado.</p></template>
          <template v-else><p>Pendiente: <strong>{{ money(selected.remaining_cents, selected.currency) }}</strong></p><q-input v-model="payment.amount" outlined inputmode="decimal" :label="`Importe pagado (${selected.currency})`" required /><q-input v-model="payment.paid_on" outlined type="date" label="Fecha del pago" stack-label :min="selected.occurred_on" :max="today()" required /><q-input v-model="payment.notes" outlined label="Notas (opcional)" maxlength="500" /><p class="payment-note">Este pago se registrará como un gasto de la casa.</p></template>
          <q-banner v-if="dialog === 'payment' && paymentReprices" rounded>Al guardar, las equivalencias del movimiento se recalcularán con las tasas vigentes en la fecha indicada.</q-banner>
          <q-btn type="submit" unelevated no-caps :color="dialog.startsWith('delete') ? 'negative' : 'primary'" :label="dialog === 'create' ? 'Guardar financiamiento' : dialog === 'edit' ? 'Guardar cambios' : dialog === 'delete-financing' ? 'Eliminar financiamiento' : dialog === 'delete-payment' ? 'Eliminar pago y gasto' : selectedPayment ? 'Guardar cambios' : 'Registrar pago'" :loading="busy" />
        </q-form></q-card-section>
      </q-card>
    </q-dialog>
  </section>
</template>

<style scoped>
.explanation { flex-wrap: wrap; }
.explanation p { flex: 1 1 240px; }
.financing-create { margin-left: auto; }
.financing-progress { margin:0 0 20px; }.progress-label { display:flex; justify-content:space-between; gap:12px; margin-bottom:8px; color:#52677f; font-size:12px; }.progress-label strong { color:#16804a; }
.financings { display:grid; gap:18px; color:#25364b; }.intro { display:flex; justify-content:space-between; align-items:center; gap:18px; }.intro h2 { margin:0; font-size:20px; }.intro p,.item-head p { color:#617187; margin:5px 0 0; font-size:13px; }.explanation { display:flex; gap:10px; align-items:flex-start; padding:14px 16px; background:#eaf7fc; color:#365476; border-radius:10px; }.explanation p { margin:0; font-size:13px; }.totals { display:grid; grid-template-columns:repeat(3,minmax(0,1fr)); gap:12px; }.totals div,.item,.empty { background:#fff; border:1px solid #e2e8f1; border-radius:12px; }.totals div { padding:18px; display:grid; gap:7px; }.totals span,.amounts span { color:#62748a; font-size:12px; }.totals strong { font-size:20px; overflow-wrap:anywhere; }.list { display:grid; gap:14px; }.item { padding:20px; }.item-head { display:flex; justify-content:space-between; gap:12px; }.item-head h3 { margin:4px 0 0; font-size:17px; }.type { color:#4c6290; font-size:12px; }.amounts { display:flex; flex-wrap:wrap; gap:18px 40px; margin:20px 0; }.amounts div { display:grid; gap:5px; }.actions { display:flex; justify-content:space-between; align-items:center; gap:12px; font-size:12px; color:#62748a; }.actions .q-btn { margin-left:auto; }.payment-row { display:flex; justify-content:space-between; gap:15px; padding:8px; border-top:1px solid #edf1f6; font-size:13px; }.empty { padding:30px; text-align:center; color:#617187; }.empty h3 { margin:10px 0 4px; font-size:16px; color:#25364b; }.empty p { margin:4px 0; }.editor { width:570px; max-width:95vw; }.editor-heading { display:flex; justify-content:space-between; align-items:start; }.editor-heading h2 { margin:0; font-size:20px; }.editor-heading p { color:#62748a; margin:5px 0 0; }.form { display:grid; gap:14px; }.form p { margin:0; }.payment-note { color:#52677f; font-size:13px; }.error { background:#fff0f0; color:#a53535; margin-bottom:14px; }.success { background:#eaf9f1; color:#287954; }
@media(max-width:600px) { .intro { align-items:flex-start; flex-direction:column; }.totals { grid-template-columns:1fr; }.amounts { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); }.item { padding:16px; } }
</style>

<style scoped>
.totals div, .item, .empty { border-color: #e5edf4; border-radius: 16px; box-shadow: 0 2px 12px rgba(23, 63, 94, .04); }
.totals div { padding: 15px 17px; }
.item { padding: 20px; }
.explanation { background: #eff7fc; border: 1px solid #dcecf6; border-radius: 14px; }
.editor { border-radius: 16px; }
@media (min-width: 1200px) { .list { grid-template-columns: repeat(2, minmax(0, 1fr)); align-items: start; } }
@media (max-width: 600px) { .totals { grid-template-columns: repeat(2, minmax(0, 1fr)); } .item { padding: 16px; } .actions { flex-wrap: wrap; } .payment-row { flex-wrap: wrap; } }
</style>
