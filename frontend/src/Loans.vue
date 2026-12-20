<script setup>
import { dismissNotice } from './dismissNotice.js'
import { computed, reactive, ref, watch } from 'vue'
import { debtPayload, loanStatus, localDate, paymentLimit, paymentPayload } from './loans.js'
import MovementForm from './MovementForm.vue'
import { parseCents } from './financialPlan.js'

const props = defineProps({
  api: { type: Function, required: true },
  house: { type: Object, required: true },
  catalog: { type: Array, default: () => [] },
  budgets: { type: Array, default: () => [] },
  planLines: { type: Array, default: () => [] },
  debts: Boolean
})
const emit = defineEmits(['payment-saved', 'payment-removed', 'debt-removed', 'loan-removed'])
const resource = computed(() => props.debts ? 'debts' : 'loans')
const path = computed(() => `/houses/${props.house.id}/${resource.value}`)
const noun = computed(() => props.debts ? 'deuda' : 'préstamo')
const loans = ref([])
const loading = ref(true), busy = ref(false), error = ref(''), dialogError = ref(''), notice = ref('')
const dialog = ref(''), selected = ref(null)
const selectedPayment = ref(null)
const payment = reactive({ amount: '', paid_on: '', notes: '' })
const paymentReprices = computed(() => {
  if (!props.house.multicurrency || !selectedPayment.value) return false
  try { return parseCents(payment.amount) !== selectedPayment.value.amount_cents || payment.paid_on !== selectedPayment.value.paid_on } catch { return false }
})
const details = reactive({ person: '', amount: '', occurred_on: '', due_on: '', notes: '', monthly: '' })
let version = 0

const totals = computed(() => {
  const result = new Map()
  for (const item of loans.value) {
    const currency = item.currency || props.house.currency
    result.set(currency, (result.get(currency) || 0) + item.remaining_cents)
  }
  return [...result].map(([currency, amount]) => money(amount, currency))
})
const reminders = computed(() => loans.value.filter(loan => ['overdue', 'soon'].includes(loanStatus(loan).tone)).length)
const sortedLoans = computed(() => [...loans.value].sort((a, b) => {
  const aPaid = a.remaining_cents <= 0, bPaid = b.remaining_cents <= 0
  return Number(aPaid) - Number(bPaid) || (a.due_on || '9999').localeCompare(b.due_on || '9999')
}))
const dialogTitle = computed(() => {
  if (dialog.value === 'create') return 'Registrar deuda'
  if (dialog.value === 'create-loan') return 'Registrar préstamo'
  if (dialog.value === 'payment') return 'Registrar abono'
  if (dialog.value === 'delete-payment') return 'Eliminar abono'
  return `${dialog.value === 'delete' ? 'Eliminar' : 'Editar'} ${noun.value}`
})
const money = (amount, currency = props.house.currency) => `${currency} ${(amount / 100).toLocaleString('es-VE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`
const displayDate = value => value ? new Intl.DateTimeFormat('es-VE', { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' }).format(new Date(`${value}T00:00:00Z`)) : 'Sin fecha'
const person = loan => props.debts ? loan.creditor : loan.borrower
const recordLabel = loan => props.debts ? `deuda con ${loan.creditor}` : `préstamo de ${loan.borrower}`
function projection(loan) {
  const quota = loan.monthly_payment_cents
  if (!quota || loan.remaining_cents <= 0) return null
  const first = monthlySuggestion(loan)
  const skip = first === 0 ? 1 : 0
  const months = skip + (first ? 1 : 0) + Math.ceil(Math.max(0, loan.remaining_cents - first) / quota)
  const date = new Date(); date.setDate(1); date.setMonth(date.getMonth() + months - 1)
  const points = Array.from({ length: Math.min(months, 6) + 1 }, (_, i) => {
    const step = Math.round(i * months / Math.min(months, 6))
    const paid = step <= skip ? 0 : first + Math.max(0, step - skip - (first ? 1 : 0)) * quota
    return { step, balance: Math.max(0, loan.remaining_cents - paid) }
  })
  return { months, points, end: Number.isFinite(date.getTime()) ? new Intl.DateTimeFormat('es-VE', { month: 'long', year: 'numeric' }).format(date) : 'fecha fuera de rango' }
}
function monthlySuggestion(loan) {
  const month = localDate().slice(0, 7)
  const paid = (loan.payments || []).filter(item => item.paid_on.startsWith(month)).reduce((sum, item) => sum + item.amount_cents, 0)
  return Math.min(loan.remaining_cents, Math.max(0, (loan.monthly_payment_cents || 0) - paid))
}

async function load() {
  const request = ++version
  loading.value = true
  error.value = ''
  try {
    const data = await props.api(path.value)
    if (request === version) loans.value = data[resource.value]
  } catch (e) {
    if (request === version) error.value = e.message
  } finally {
    if (request === version) loading.value = false
  }
}

function openDialog(mode, loan = null, item = null) {
  selected.value = loan
  selectedPayment.value = item
  notice.value = ''
  dialogError.value = ''
  if (mode === 'payment') {
    Object.assign(payment, {
      amount: item ? (item.amount_cents / 100).toFixed(2) : props.debts && monthlySuggestion(loan) ? (monthlySuggestion(loan) / 100).toFixed(2) : '',
      paid_on: item?.paid_on || localDate(), notes: item?.notes || ''
    })
  } else if (mode === 'create' || mode === 'edit') {
    Object.assign(details, {
      person: loan ? person(loan) : '', amount: '', occurred_on: loan?.occurred_on || localDate(),
      due_on: loan?.due_on || '', notes: loan?.notes || '', monthly: loan?.monthly_payment_cents ? (loan.monthly_payment_cents / 100).toFixed(2) : ''
    })
  }
  dialog.value = mode
}

async function submit(action) {
  if (busy.value) return
  const request = version
  busy.value = true
  dialogError.value = ''
  try {
    const message = await action()
    if (request !== version) return
    dialog.value = ''
    notice.value = message
    await load()
  } catch (e) {
    if (request === version) dialogError.value = e.message
  } finally {
    busy.value = false
  }
}

async function savePayment() {
  const loan = selected.value
  const item = selectedPayment.value
  const url = `${path.value}/${loan.id}/payments`
  const { transaction } = await props.api(item ? `${url}/${item.id}` : url, {
    method: item ? 'PUT' : 'POST', body: JSON.stringify(paymentPayload(payment, loan, item))
  })
  if (transaction && selected.value === loan) emit('payment-saved', transaction)
  if (item) return 'Abono y movimiento actualizados.'
  return props.debts ? 'Abono registrado como gasto.' : 'Abono registrado como ingreso.'
}

async function deletePayment() {
  const loan = selected.value
  const { transaction_id } = await props.api(`${path.value}/${loan.id}/payments/${selectedPayment.value.id}`, {
    method: 'DELETE'
  })
  if (transaction_id) emit('payment-removed', transaction_id)
  return transaction_id ? 'Abono y movimiento eliminados.' : 'Abono eliminado.'
}

async function saveLoan(movement, loan) {
  if (!loan) { dialogError.value = 'Introduce los datos del préstamo.'; return }
  await submit(async () => {
    const { transaction } = await props.api(path.value, {
      method: 'POST', body: JSON.stringify({ ...movement, ...loan })
    })
    if (transaction) emit('payment-saved', transaction)
    return 'Préstamo y movimiento registrados.'
  })
}

async function saveDetails() {
  const loan = selected.value
  if (!props.debts && !details.person.trim()) throw new Error('Introduce el nombre de la persona.')
  const payload = props.debts ? debtPayload(details, loan) : {
    borrower: details.person.trim(), due_on: details.due_on || null, notes: details.notes.trim() || null
  }
  if (props.debts) {
    payload.monthly_payment_cents = details.monthly.trim() ? parseCents(details.monthly) : null
    if (payload.monthly_payment_cents === 0) throw new Error('La cuota mensual debe ser mayor que cero.')
  }
  await props.api(loan ? `${path.value}/${loan.id}` : path.value, {
    method: loan ? 'PUT' : 'POST', body: JSON.stringify(payload)
  })
  if (!loan) return 'Deuda registrada sin generar un ingreso.'
  return props.debts ? 'Deuda actualizada.' : 'Préstamo actualizado.'
}

async function deleteLoan() {
  const loan = selected.value
  await props.api(`${path.value}/${loan.id}`, { method: 'DELETE' })
  if (props.debts && selected.value === loan) emit('debt-removed', loan.id)
  if (!props.debts && selected.value === loan) emit('loan-removed', loan.id)
  return props.debts ? 'Deuda eliminada. Se conservaron los movimientos.' : 'Préstamo eliminado.'
}

watch(path, () => {
  loans.value = []
  selected.value = null
  dialog.value = ''
  notice.value = ''
  void load()
}, { immediate: true })
dismissNotice(notice)
</script>

<template>
  <section class="loans" :aria-label="debts ? 'Deudas' : 'Préstamos realizados'">
    <q-banner v-if="notice" class="loan-notice" role="status" rounded>{{ notice }}</q-banner>
    <div v-if="loading" class="loan-empty" role="status">Cargando {{ debts ? 'deudas' : 'préstamos' }}…</div>
    <div v-else-if="error" class="loan-empty" role="alert">
      <p>No se pudieron cargar {{ debts ? 'las deudas' : 'los préstamos' }}. {{ error }}</p>
      <q-btn flat no-caps color="primary" label="Reintentar" @click="load" />
    </div>
    <template v-else>
      <div class="loan-summary">
        <article><span>{{ debts ? 'Deudas registradas' : 'Préstamos registrados' }}</span><strong>{{ loans.length }}</strong></article>
        <article><span>Saldo pendiente</span><strong v-if="!totals.length">{{ money(0) }}</strong><strong v-for="total in totals" :key="total">{{ total }}</strong></article>
        <article><span>{{ debts ? 'Vencidas o próximas a vencer' : 'Vencidos o próximos a vencer' }}</span><strong>{{ reminders }}</strong></article>
      </div>
      <div class="loan-toolbar">
        <p class="reminder-note"><q-icon name="notifications_none" size="18px" /> Los avisos aparecen desde 7 días antes del vencimiento y mientras exista saldo pendiente.</p>
        <q-btn no-caps unelevated color="primary" icon="add" :label="debts ? 'Registrar deuda' : 'Registrar préstamo'"
          :disable="busy" @click="openDialog(debts ? 'create' : 'create-loan')" />
      </div>
      <div v-if="!loans.length" class="loan-empty">
        <q-icon :name="debts ? 'credit_card' : 'handshake'" size="30px" />
        <div v-if="debts">
          <strong>Todavía no hay deudas</strong>
          <p>Registra aquí un saldo pendiente. Si recibiste dinero prestado, crea un ingreso en Movimientos y marca «Es un préstamo recibido».</p>
        </div>
        <div v-else><strong>Todavía no hay préstamos</strong><p>Registra un préstamo aquí o desde un movimiento de gasto.</p></div>
      </div>
      <div v-else class="loan-list">
        <article v-for="loan in sortedLoans" :key="loan.id" class="loan-card">
          <div class="loan-top">
            <div>
              <h2>{{ person(loan) }}</h2>
              <p v-if="debts">{{ loan.transaction_id ? 'Dinero recibido' : 'Saldo inicial' }} el {{ displayDate(loan.occurred_on) }}</p>
              <p v-else>Entregado el {{ displayDate(loan.occurred_on) }}</p>
            </div>
            <span class="loan-status" :class="loanStatus(loan).tone">{{ loanStatus(loan).label }}</span>
          </div>
          <div class="loan-amounts">
            <div><span>{{ debts ? 'Importe inicial' : 'Prestado' }}</span><strong>{{ money(loan.amount_cents, loan.currency) }}</strong></div>
            <div><span>Abonado</span><strong>{{ money(loan.paid_cents, loan.currency) }}</strong></div>
            <div><span>{{ debts ? 'Por pagar' : 'Por cobrar' }}</span><strong>{{ money(loan.remaining_cents, loan.currency) }}</strong></div>
            <div><span>Vencimiento</span><strong>{{ displayDate(loan.due_on) }}</strong></div>
          </div>
          <p v-if="loan.notes" class="loan-notes">{{ loan.notes }}</p>
          <div v-if="debts && projection(loan)" class="projection">
            <strong>Estimación de pago</strong>
            <p>Cuota mensual: {{ money(loan.monthly_payment_cents, loan.currency) }} · {{ projection(loan).months }} meses · final estimado: {{ projection(loan).end }}</p>
            <div class="projection-bar" role="img" :aria-label="`Abonado ${money(loan.paid_cents, loan.currency)} de ${money(loan.amount_cents, loan.currency)}`"><span :style="{ width: `${Math.min(100, 100 * loan.paid_cents / loan.amount_cents)}%` }"></span></div>
            <div class="projection-chart" aria-label="Evolución estimada del saldo">
              <div v-for="point in projection(loan).points" :key="point.step" class="projection-point">
                <span>{{ money(point.balance, loan.currency) }}</span><div class="projection-column" :style="{ height: `${Math.max(2, point.balance / loan.remaining_cents * 80)}px` }"></div><small>{{ point.step === 0 ? 'Hoy' : `Mes ${point.step}` }}</small>
              </div>
            </div>
            <small>Proyección según la cuota pendiente de este mes y cuotas completas en los meses siguientes, sin intereses ni cargos adicionales. El último pago puede ser menor.</small>
          </div>
          <q-expansion-item :label="`Historial de abonos (${loan.payments.length})`" icon="history" dense>
            <div v-if="loan.payments.length" class="payments">
              <div v-for="item in loan.payments" :key="item.id" class="payment-row">
                <div>
                  <strong>{{ displayDate(item.paid_on) }}</strong>
                  <small v-if="item.notes">{{ item.notes }}</small>
                  <small v-if="!item.transaction_id">Sin movimiento vinculado</small>
                </div>
                <strong>{{ money(item.amount_cents, loan.currency) }}</strong>
                <div class="payment-actions">
                  <q-btn flat round color="primary" icon="edit" :disable="busy"
                    :aria-label="`Editar abono de ${person(loan)} del ${displayDate(item.paid_on)}`"
                    @click="openDialog('payment', loan, item)"><q-tooltip>Editar abono</q-tooltip></q-btn>
                  <q-btn flat round color="negative" icon="delete_outline" :disable="busy"
                    :aria-label="`Eliminar abono de ${person(loan)} del ${displayDate(item.paid_on)}`"
                    @click="openDialog('delete-payment', loan, item)"><q-tooltip>Eliminar abono</q-tooltip></q-btn>
                </div>
              </div>
            </div>
            <p v-else class="payment-empty">Aún no hay abonos registrados.</p>
          </q-expansion-item>
          <div class="loan-actions">
            <q-btn flat no-caps color="primary" icon="edit" label="Editar datos"
              :aria-label="`Editar ${recordLabel(loan)}`" @click="openDialog('edit', loan)" />
            <q-btn v-if="loan.remaining_cents > 0" unelevated no-caps color="primary" icon="add" label="Registrar abono"
              :disable="!!loan.currency && loan.currency !== house.currency"
              :aria-label="`Registrar abono ${debts ? 'a' : 'de'} ${person(loan)}`" @click="openDialog('payment', loan)" />
            <q-btn flat no-caps color="negative" icon="delete_outline" label="Eliminar"
              :aria-label="`Eliminar ${recordLabel(loan)}`" @click="openDialog('delete', loan)" />
          </div>
          <p v-if="loan.currency && loan.currency !== house.currency && loan.remaining_cents > 0" class="loan-notes">La moneda de este registro difiere de la moneda actual de la casa. No se pueden registrar abonos hasta resolver esa diferencia.</p>
        </article>
      </div>
    </template>

    <q-dialog aria-labelledby="loan-dialog-title" :model-value="!!dialog" :persistent="busy" @update:model-value="value => { if (!value && !busy) dialog = '' }">
      <q-card class="loan-dialog">
        <q-card-section class="dialog-heading">
          <div>
            <h2 id="loan-dialog-title">{{ dialogTitle }}</h2>
            <p>{{ selected ? person(selected) : house.name }}</p>
          </div>
          <q-btn flat round dense icon="close" aria-label="Cerrar" :disable="busy" @click="dialog = ''" />
        </q-card-section>
        <q-card-section>
          <q-banner v-if="dialogError" class="dialog-error" role="alert" rounded>{{ dialogError }}</q-banner>
          <MovementForm v-if="dialog === 'create-loan'" :house="house" :catalog="catalog" :budgets="budgets"
            :plan-lines="planLines" :busy="busy" force-loan @save="saveLoan" />
          <q-form v-if="dialog === 'payment'" class="loan-form" @submit="submit(savePayment)">
            <p class="dialog-hint" v-if="selectedPayment">Saldo máximo para este abono {{ money(paymentLimit(selected, selectedPayment), selected.currency) }}. Se actualizará el movimiento vinculado si existe.</p>
            <p class="dialog-hint" v-else>Saldo pendiente de {{ money(selected.remaining_cents, selected.currency) }}. El abono se registrará como {{ debts ? 'gasto' : 'ingreso' }} en Movimientos.</p>
            <q-input v-model="payment.amount" outlined inputmode="decimal" :label="`Importe en ${house.currency}`"
              aria-label="Importe del abono" required :disable="busy" hint="Hasta dos decimales" />
            <q-input v-model="payment.paid_on" outlined type="date" label="Fecha del abono" aria-label="Fecha del abono"
              :min="selected.occurred_on" :max="localDate()" stack-label required :disable="busy" />
            <q-banner v-if="paymentReprices" rounded>Al guardar, las equivalencias del movimiento se recalcularán con las tasas vigentes en la fecha indicada.</q-banner>
            <q-input v-model="payment.notes" outlined autogrow label="Notas (opcional)" aria-label="Notas" maxlength="500" :disable="busy" />
            <q-btn type="submit" unelevated no-caps color="primary" :label="selectedPayment ? 'Guardar cambios' : 'Guardar abono'" :loading="busy" />
          </q-form>
          <template v-else-if="dialog === 'delete-payment'">
            <p><strong>{{ money(selectedPayment.amount_cents, selected.currency) }} · {{ displayDate(selectedPayment.paid_on) }}</strong></p>
            <p v-if="selectedPayment.notes" class="dialog-hint">{{ selectedPayment.notes }}</p>
            <p>El saldo pendiente aumentará a {{ money(paymentLimit(selected, selectedPayment), selected.currency) }}.</p>
            <p>{{ selectedPayment.transaction_id ? 'También se eliminará el movimiento vinculado.' : 'Este abono no tiene un movimiento vinculado.' }} Esta acción no se puede deshacer.</p>
            <q-card-actions align="right">
              <q-btn flat no-caps label="Cancelar" :disable="busy" @click="dialog = ''" />
              <q-btn unelevated no-caps color="negative" label="Eliminar abono" :loading="busy" @click="submit(deletePayment)" />
            </q-card-actions>
          </template>
          <q-form v-else-if="dialog === 'edit' || dialog === 'create'" class="loan-form" @submit="submit(saveDetails)">
            <p v-if="dialog === 'create'" class="dialog-hint">Anota el saldo que ya debes. Esto no genera un ingreso. Para registrar también la entrada de dinero, usa Movimientos y marca «Es un préstamo recibido» al crear el ingreso.</p>
            <q-input v-model="details.person" outlined :label="debts ? 'Acreedor' : 'Persona que recibió el préstamo'"
              :aria-label="debts ? 'Acreedor' : 'Persona que recibió el préstamo'" maxlength="150" required :disable="busy" />
            <template v-if="dialog === 'create'">
              <q-input v-model="details.amount" outlined inputmode="decimal" :label="`Saldo inicial en ${house.currency}`"
                aria-label="Saldo inicial" required :disable="busy" hint="Hasta dos decimales" />
              <q-input v-model="details.occurred_on" outlined type="date" label="Fecha de la deuda" aria-label="Fecha de la deuda"
                stack-label :max="localDate()" required :disable="busy" />
            </template>
            <q-input v-model="details.due_on" outlined type="date" label="Fecha de vencimiento (opcional)" aria-label="Fecha de vencimiento"
              :min="details.occurred_on" stack-label :disable="busy" />
            <q-input v-model="details.notes" outlined autogrow label="Notas (opcional)" aria-label="Notas" maxlength="500" :disable="busy" />
            <q-input v-if="debts" v-model="details.monthly" outlined inputmode="decimal" :label="`Cuota mensual estimada en ${house.currency} (opcional)`" hint="Se utilizará para planificar los pagos" :disable="busy" />
            <q-btn type="submit" unelevated no-caps color="primary"
              :label="dialog === 'create' ? 'Guardar deuda' : 'Guardar cambios'" :loading="busy" />
          </q-form>
          <template v-else-if="dialog === 'delete'">
            <p class="dialog-hint">{{ displayDate(selected.occurred_on) }} · {{ money(selected.amount_cents, selected.currency) }}</p>
            <p>Se eliminarán {{ debts ? 'esta deuda' : 'este préstamo' }} y su historial de abonos. Se conservarán los movimientos registrados. Esta acción no se puede deshacer.</p>
            <q-card-actions align="right" class="q-mt-sm">
              <q-btn flat no-caps label="Cancelar" autofocus :disable="busy" @click="dialog = ''" />
              <q-btn unelevated no-caps color="negative" :label="`Eliminar ${noun}`" :loading="busy" @click="submit(deleteLoan)" />
            </q-card-actions>
          </template>
        </q-card-section>
      </q-card>
    </q-dialog>
  </section>
</template>

<style scoped>
.loans{margin-top:24px;color:#24354a;font-variant-numeric:tabular-nums}
.loan-summary{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:14px}
.loan-summary article,.loan-card,.loan-empty{background:#fff;border:1px solid #e5eaf0;border-radius:14px;padding:22px}
.loan-summary article{display:flex;flex-direction:column;gap:10px}
.loan-summary span,.loan-amounts span{font-size:12px;color:#66758a}
.loan-summary strong{font-size:22px;line-height:1.25;overflow-wrap:anywhere}
.loan-toolbar{display:flex;align-items:center;justify-content:space-between;gap:14px;margin:17px 0}
.loan-toolbar .q-btn{flex-shrink:0}
.loan-top>div,.payment-row>div,.dialog-heading>div{min-width:0;overflow-wrap:anywhere}
.reminder-note{display:flex;align-items:center;gap:8px;margin:0;color:#52637a;font-size:13px;line-height:1.5}
.loan-list{display:grid;gap:14px}
.loan-top,.payment-row,.dialog-heading{display:flex;justify-content:space-between;gap:16px}
.loan-top{align-items:start;flex-wrap:wrap}
.loan-top h2,.dialog-heading h2{font-size:18px;line-height:1.35;font-weight:800;margin:0;overflow-wrap:anywhere}
.loan-top p,.dialog-heading p{font-size:12px;color:#65758a;margin:5px 0 0}
.loan-status{border-radius:20px;padding:5px 10px;font-size:12px;font-weight:700;background:#edf1f8;color:#435772}
.loan-status.soon{background:#fff4dc;color:#815300}.loan-status.overdue{background:#fff0f0;color:#a53535}.loan-status.paid{background:#e8f6ee;color:#216b4d}
.loan-amounts{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:14px;margin:23px 0}
.loan-amounts div{display:flex;flex-direction:column;gap:6px;min-width:0}.loan-amounts strong{font-size:14px;overflow-wrap:anywhere}
.loan-notes,.payment-empty,.dialog-hint{color:#637188;font-size:13px;line-height:1.5;white-space:pre-wrap;overflow-wrap:anywhere}
.projection{background:#f4f7fc;border-radius:10px;padding:15px;margin:14px 0;font-size:13px}.projection p{margin:6px 0}.projection small{color:#59697f}.projection-bar{height:10px;background:#d9e2f1;border-radius:8px;overflow:hidden;margin:10px 0}.projection-bar span{display:block;height:100%;background:#5266a9}
.projection-chart{display:flex;align-items:end;gap:8px;overflow-x:auto;margin:16px 0}.projection-point{display:flex;flex:1;min-width:70px;align-items:center;flex-direction:column;justify-content:end;gap:5px;font-size:11px}.projection-column{width:32px;background:#5266a9;border-radius:4px 4px 0 0}
.payments{padding:0 8px}.payment-row{padding:12px 0;border-top:1px solid #edf0f5;font-size:13px}.payment-row small{display:block;color:#637188;white-space:pre-wrap;overflow-wrap:anywhere;margin-top:4px}
.payment-row{display:grid;grid-template-columns:minmax(0,1fr) auto auto;align-items:center}
.payment-actions{display:flex}
.payment-empty{padding:8px}.loan-actions{display:flex;justify-content:flex-end;flex-wrap:wrap;gap:8px;margin-top:12px}
.loan-empty{display:flex;gap:14px;align-items:start}.loan-empty p{margin:7px 0;color:#637188}
.loan-notice{background:#e8f6ee;color:#216b4d;margin-bottom:15px}
.loan-dialog{width:460px;max-width:95vw;border-radius:14px;padding:10px}.loan-form{display:grid;gap:16px}.dialog-error{background:#fff0f0;color:#a53535;margin-bottom:16px}.dialog-hint{margin:0}
@media(max-width:700px){.loan-toolbar{flex-direction:column-reverse;align-items:stretch}.loan-summary{grid-template-columns:1fr}.loan-amounts{grid-template-columns:repeat(2,minmax(0,1fr))}.loan-card,.loan-summary article,.loan-empty{padding:17px}.loan-actions{justify-content:stretch}.loan-actions .q-btn{flex:1}.payment-row{grid-template-columns:minmax(0,1fr) auto}.payment-actions{grid-column:1/-1;justify-content:flex-end}}
</style>

<style scoped>
.loan-card, .loan-summary article, .loan-empty { border: 1px solid #e5edf4; border-radius: 16px; box-shadow: 0 2px 12px rgba(23, 63, 94, .04); }
.projection { background: #f3f8fc; }
.projection-bar span, .projection-column { background: #0756a3; }
.loan-dialog { border-radius: 16px; }
@media (max-width: 700px) { .loan-amounts { gap: 12px; } .loan-actions .q-btn { min-height: 42px; } }
</style>
