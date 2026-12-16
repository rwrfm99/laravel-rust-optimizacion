<script setup>
import { computed, onMounted, reactive, ref, watch } from 'vue'
import { parseCents } from './financialPlan.js'
import { loanStatus, localDate } from './loans.js'

const props = defineProps({
  api: { type: Function, required: true },
  house: { type: Object, required: true }
})
const emit = defineEmits(['payment-saved'])
const loans = ref([])
const loading = ref(true), busy = ref(false), error = ref(''), dialogError = ref(''), notice = ref('')
const dialog = ref(''), selected = ref(null)
const payment = reactive({ amount: '', paid_on: localDate(), notes: '' })
const details = reactive({ borrower: '', due_on: '', notes: '' })
let version = 0
const totalRemaining = computed(() => loans.value.reduce((sum, item) => sum + item.remaining_cents, 0))
const reminders = computed(() => loans.value.filter(loan => ['overdue', 'soon'].includes(loanStatus(loan).tone)).length)
const sortedLoans = computed(() => [...loans.value].sort((a, b) => {
  const aPaid = a.remaining_cents <= 0, bPaid = b.remaining_cents <= 0
  return Number(aPaid) - Number(bPaid) || (a.due_on || '9999').localeCompare(b.due_on || '9999')
}))
const money = amount => `${props.house.currency} ${(amount / 100).toLocaleString('es-VE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`
const displayDate = value => value ? new Intl.DateTimeFormat('es-VE', { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' }).format(new Date(`${value}T00:00:00Z`)) : 'Sin fecha'

async function load() {
  const request = ++version, id = props.house.id
  loading.value = true
  error.value = ''
  try {
    const data = await props.api(`/houses/${id}/loans`)
    if (request === version && props.house.id === id) loans.value = data.loans
  } catch (e) {
    if (request === version && props.house.id === id) error.value = e.message
  } finally {
    if (request === version) loading.value = false
  }
}
function openPayment(loan) {
  selected.value = loan
  Object.assign(payment, { amount: '', paid_on: localDate(), notes: '' })
  dialogError.value = ''
  dialog.value = 'payment'
}
function openDetails(loan) {
  selected.value = loan
  Object.assign(details, { borrower: loan.borrower, due_on: loan.due_on || '', notes: loan.notes || '' })
  dialogError.value = ''
  dialog.value = 'edit'
}
function openDelete(loan) {
  selected.value = loan
  dialogError.value = ''
  dialog.value = 'delete'
}
async function savePayment() {
  if (busy.value) return
  busy.value = true
  dialogError.value = ''
  try {
    const cents = parseCents(payment.amount)
    if (cents <= 0) throw new Error('Introduce un importe mayor que cero.')
    if (cents > selected.value.remaining_cents) throw new Error('El abono no puede superar el saldo pendiente.')
    const result = await props.api(`/houses/${props.house.id}/loans/${selected.value.id}/payments`, {
      method: 'POST',
      body: JSON.stringify({ amount_cents: cents, paid_on: payment.paid_on, notes: payment.notes.trim() || null })
    })
    dialog.value = ''
    notice.value = 'Abono registrado como ingreso.'
    if (result.transaction) emit('payment-saved', result.transaction)
    await load()
  } catch (e) { dialogError.value = e.message } finally { busy.value = false }
}
async function saveDetails() {
  if (busy.value) return
  busy.value = true
  dialogError.value = ''
  try {
    const borrower = details.borrower.trim()
    if (!borrower) throw new Error('Introduce el nombre de la persona.')
    await props.api(`/houses/${props.house.id}/loans/${selected.value.id}`, {
      method: 'PUT',
      body: JSON.stringify({ borrower, due_on: details.due_on || null, notes: details.notes.trim() || null })
    })
    dialog.value = ''
    notice.value = 'Préstamo actualizado.'
    await load()
  } catch (e) { dialogError.value = e.message } finally { busy.value = false }
}
async function deleteLoan() {
  if (busy.value) return
  busy.value = true
  dialogError.value = ''
  try {
    await props.api(`/houses/${props.house.id}/loans/${selected.value.id}`, { method: 'DELETE' })
    dialog.value = ''
    notice.value = 'Préstamo eliminado.'
    await load()
  } catch (e) { dialogError.value = e.message } finally { busy.value = false }
}watch(() => props.house.id, () => {
  loans.value = []
  dialog.value = ''
  notice.value = ''
  void load()
})
onMounted(load)
</script>

<template>
  <section class="loans" aria-label="Préstamos realizados">
    <q-banner v-if="notice" class="loan-notice" role="status" rounded>{{ notice }}</q-banner>
    <div v-if="loading" class="loan-empty" role="status">Cargando préstamos…</div>
    <div v-else-if="error" class="loan-empty" role="alert">
      <p>No se pudieron cargar los préstamos. {{ error }}</p>
      <q-btn flat no-caps color="primary" label="Reintentar" @click="load" />
    </div>
    <template v-else>
      <div class="loan-summary">
        <article><span>Préstamos registrados</span><strong>{{ loans.length }}</strong></article>
        <article><span>Saldo pendiente</span><strong>{{ money(totalRemaining) }}</strong></article>
        <article><span>Vencidos o próximos a vencer</span><strong>{{ reminders }}</strong></article>
      </div>
      <p class="reminder-note"><q-icon name="notifications_none" size="18px" /> Los avisos aparecen aquí desde 7 días antes del vencimiento y mientras exista saldo pendiente.</p>
      <div v-if="!loans.length" class="loan-empty">
        <q-icon name="handshake" size="30px" />
        <div><strong>Todavía no hay préstamos</strong><p>Registra un préstamo desde un movimiento de gasto.</p></div>
      </div>
      <div v-else class="loan-list">
        <article v-for="loan in sortedLoans" :key="loan.id" class="loan-card">
          <div class="loan-top">
            <div><h2>{{ loan.borrower }}</h2><p>Entregado el {{ displayDate(loan.occurred_on) }}</p></div>
            <span class="loan-status" :class="loanStatus(loan).tone">{{ loanStatus(loan).label }}</span>
          </div>
          <div class="loan-amounts">
            <div><span>Prestado</span><strong>{{ money(loan.amount_cents) }}</strong></div>
            <div><span>Abonado</span><strong>{{ money(loan.paid_cents) }}</strong></div>
            <div><span>Por cobrar</span><strong>{{ money(loan.remaining_cents) }}</strong></div>
            <div><span>Vencimiento</span><strong>{{ displayDate(loan.due_on) }}</strong></div>
          </div>
          <p v-if="loan.notes" class="loan-notes">{{ loan.notes }}</p>
          <q-expansion-item :label="`Historial de abonos (${loan.payments.length})`" icon="history" dense>
            <div v-if="loan.payments.length" class="payments">
              <div v-for="item in loan.payments" :key="item.id" class="payment-row">
                <div><strong>{{ displayDate(item.paid_on) }}</strong><small v-if="item.notes">{{ item.notes }}</small></div>
                <strong>{{ money(item.amount_cents) }}</strong>
              </div>
            </div>
            <p v-else class="payment-empty">Aún no hay abonos registrados.</p>
          </q-expansion-item>
          <div class="loan-actions">
            <q-btn flat no-caps color="primary" icon="edit" label="Editar datos" :aria-label="`Editar préstamo de ${loan.borrower}`" @click="openDetails(loan)" />
            <q-btn v-if="loan.remaining_cents > 0" unelevated no-caps color="primary" icon="add" label="Registrar abono" :aria-label="`Registrar abono de ${loan.borrower}`" @click="openPayment(loan)" />
            <q-btn flat no-caps color="negative" icon="delete_outline" label="Eliminar" :aria-label="`Eliminar préstamo de ${loan.borrower}`" @click="openDelete(loan)" />
          </div>
        </article>
      </div>
    </template>

    <q-dialog :model-value="!!dialog" :persistent="busy" @update:model-value="value => { if (!value && !busy) dialog = '' }">
      <q-card class="loan-dialog">
        <q-card-section class="dialog-heading">
          <div><h2>{{ dialog === 'payment' ? 'Registrar abono' : dialog === 'delete' ? 'Eliminar préstamo' : 'Editar préstamo' }}</h2><p>{{ selected?.borrower }}</p></div>
          <q-btn flat round dense icon="close" aria-label="Cerrar" :disable="busy" @click="dialog = ''" />
        </q-card-section>
        <q-card-section>
          <q-banner v-if="dialogError" class="dialog-error" role="alert" rounded>{{ dialogError }}</q-banner>
          <q-form v-if="dialog === 'payment'" class="loan-form" @submit="savePayment">
            <p class="dialog-hint">Saldo pendiente {{ selected ? money(selected.remaining_cents) : '' }}. Se registrará un movimiento de ingreso por el importe abonado.</p>
            <q-input v-model="payment.amount" outlined inputmode="decimal" :label="`Importe en ${house.currency}`" required :disable="busy" hint="Hasta dos decimales" />
            <q-input v-model="payment.paid_on" outlined type="date" label="Fecha del abono" stack-label required :disable="busy" />
            <q-input v-model="payment.notes" outlined type="textarea" label="Notas (opcional)" maxlength="500" :disable="busy" />
            <q-btn type="submit" unelevated no-caps color="primary" label="Guardar abono" :loading="busy" />
          </q-form>
          <q-form v-else-if="dialog === 'edit'" class="loan-form" @submit="saveDetails">
            <q-input v-model="details.borrower" outlined label="Persona que recibió el préstamo" maxlength="150" required :disable="busy" />
            <q-input v-model="details.due_on" outlined type="date" label="Fecha de vencimiento (opcional)" stack-label :disable="busy" />
            <q-input v-model="details.notes" outlined type="textarea" label="Notas (opcional)" maxlength="500" :disable="busy" />
            <q-btn type="submit" unelevated no-caps color="primary" label="Guardar cambios" :loading="busy" />
          </q-form>
          <template v-else-if="dialog === 'delete'">
            <p><strong>{{ selected?.borrower }}</strong></p>
            <p class="dialog-hint">Prestado el {{ displayDate(selected?.occurred_on) }} · {{ selected ? money(selected.amount_cents) : '' }}</p>
            <p>¿Eliminar este préstamo y todos sus abonos? Esta acción no se puede deshacer.</p>
            <q-card-actions align="right" class="q-mt-sm">
              <q-btn flat no-caps label="Cancelar" :disable="busy" @click="dialog = ''" />
              <q-btn unelevated no-caps color="negative" label="Eliminar préstamo" :loading="busy" @click="deleteLoan" />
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
.reminder-note{display:flex;align-items:center;gap:8px;margin:17px 0;color:#52637a;font-size:13px;line-height:1.5}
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
.payments{padding:0 8px}.payment-row{padding:12px 0;border-top:1px solid #edf0f5;font-size:13px}.payment-row small{display:block;color:#637188;white-space:pre-wrap;overflow-wrap:anywhere;margin-top:4px}
.payment-empty{padding:8px}.loan-actions{display:flex;justify-content:flex-end;flex-wrap:wrap;gap:8px;margin-top:12px}
.loan-empty{display:flex;gap:14px;align-items:start}.loan-empty p{margin:7px 0;color:#637188}
.loan-notice{background:#e8f6ee;color:#216b4d;margin-bottom:15px}
.loan-dialog{width:460px;max-width:95vw;border-radius:14px;padding:10px}.loan-form{display:grid;gap:16px}.dialog-error{background:#fff0f0;color:#a53535;margin-bottom:16px}.dialog-hint{margin:0}
@media(max-width:700px){.loan-summary{grid-template-columns:1fr}.loan-amounts{grid-template-columns:repeat(2,minmax(0,1fr))}.loan-card,.loan-summary article,.loan-empty{padding:17px}.loan-actions{justify-content:stretch}.loan-actions .q-btn{flex:1}}
</style>
