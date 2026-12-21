<script setup>
import { dismissNotice } from './dismissNotice.js'
import { computed, onMounted, reactive, ref, watch } from 'vue'
import ModuleHelp from './ModuleHelp.vue'
import {
  bankingSmsApiBaseUrl,
  configureBankingSms,
  disconnectBankingSms,
  discardPendingBankingSmsHistory,
  getBankingSmsStatus,
  importBankingSmsHistory,
  isBankingSmsAvailable,
  requestBankingSmsHistoryPermission,
  requestBankingSmsReceivePermission,
  setBankingSmsEnabled,
  syncBankingSmsNow
} from './services/banking-sms.js'
import { formatDateTime, localDateFromIso, money, operationLabel, sourceLabel, statusInfo } from './bankingFormat.js'
import { identifyCubanBank } from './bankIdentification.js'
import { authenticateBankUssd, queryBankBalanceUssd, requestBankingUssdPermission } from './services/banking-ussd.js'

const props = defineProps({ api: { type: Function, required: true }, selectedHouseId: { type: [String, Number], default: null } })
const selectedHouseId = computed(() => props.selectedHouseId)
const native = isBankingSmsAvailable()
const androidAppDownload = `${import.meta.env.BASE_URL}nomia-familiar-android.apk`

const loading = ref(true), busy = ref(false), error = ref(''), notice = ref('')
const devices = ref([]), events = ref([]), balances = ref([]), houses = ref([]), catalog = ref([])
const smsStatus = ref({ available: false })
const dialog = ref('')
const linkForm = reactive({ name: 'Teléfono Android', house: null })
const confirmForm = reactive({ event: null, kind: 'expense', normalKind: 'expense', paymentType: 'transaction', paymentTargetId: null, categoryKey: null, elementKey: null, description: '', occurredOn: '' })
const paymentTargets = ref({ loan: [], debt: [], financing: [] })
const dismissForm = reactive({ event: null, note: '' })
const historyForm = reactive({ from: '', to: '', limit: 200, onlyUnifiedBalances: false })
const unlinkTarget = ref(null)
const accounts = ref([])
const editingAccount = ref(null)
const fincimexBalanceEvent = ref(null)
const accountForm = reactive({ house: null, name: '', bank_code: 'BANMET', card_first6: '', card_last4: '' })
const cardPrefix = ref('')
const ussdResponse = ref(''), ussdUpdatedAt = ref(''), ussdAuthNotice = ref('')
const ussdBankCode = ref('03')
const ussdBankOptions = [
  { label: 'Banco Metropolitano (BANMET)', value: '03' },
  { label: 'BANDEC', value: '02' },
  { label: 'Banco Popular de Ahorro (BPA)', value: '01' }
]
const bankFilter = ref(null), operationFilter = ref(null), accountFilter = ref(null)
const visibleDevices = computed(() => devices.value.filter(device => Number(device.house_id) === Number(selectedHouseId.value)))
const visibleEvents = computed(() => events.value.filter(event => Number(event.house_id) === Number(selectedHouseId.value)))
const visibleBalances = computed(() => balances.value.filter(balance => Number(balance.house_id) === Number(selectedHouseId.value)))
const visibleAccounts = computed(() => accounts.value.filter(account => Number(account.house_id) === Number(selectedHouseId.value)))
const configuredDevice = computed(() => devices.value.find(device => Number(device.id) === Number(smsStatus.value.deviceId)) ?? null)
const showSmsControls = computed(() => native && (!smsStatus.value.deviceId || Number(configuredDevice.value?.house_id) === Number(selectedHouseId.value)))
const bankOptions = computed(() => [...new Set(visibleEvents.value.map(event => event.bank_code))].sort())
const operationOptions = computed(() => [...new Set(visibleEvents.value.map(event => event.operation))].map(value => ({ label: operationLabel(value), value })))
const accountOptions = computed(() => visibleAccounts.value.map(a => ({ label: `${a.name} · ${a.card_first6}••••${a.card_last4}`, value: a.id })))
const filteredEvents = computed(() => visibleEvents.value.filter(event => {
  const account = visibleAccounts.value.find(a => a.id === accountFilter.value)
  const unnumberedFincimexMatches = account && event.bank_code === 'FINCIMEX' && !event.card_first6 && !event.card_last4
    && visibleAccounts.value.filter(a => Number(a.house_id) === Number(event.house_id) && a.bank_code === 'FINCIMEX').length === 1
    && account.house_id === event.house_id && account.bank_code === 'FINCIMEX'
  const matchesAccount = !accountFilter.value || (account && event.house_id === account.house_id && event.bank_code === account.bank_code && event.card_first6 && event.card_first6 === account.card_first6 && event.card_last4 === account.card_last4) || unnumberedFincimexMatches
  return matchesAccount && (!bankFilter.value || event.bank_code === bankFilter.value) && (!operationFilter.value || event.operation === operationFilter.value)
}))
const bankName = code => ({ BANMET: 'Banco Metropolitano', BANDEC: 'BANDEC', BPA: 'BPA', FINCIMEX: 'FINCIMEX', UNKNOWN: 'Banco no identificado' }[code] || code)
const accountBalances = account => {
  const ambiguous = visibleAccounts.value.filter(other => other.house_id === account.house_id && other.bank_code === account.bank_code && other.card_last4 === account.card_last4).length !== 1
  const uniqueFincimex = account.bank_code === 'FINCIMEX' && visibleAccounts.value.filter(other => other.house_id === account.house_id && other.bank_code === 'FINCIMEX').length === 1
  const matches = visibleBalances.value.filter(b => b.house_id === account.house_id && b.bank_code === account.bank_code && (
    (b.card_last4 === account.card_last4 && (b.card_first6 ? b.card_first6 === account.card_first6 : !ambiguous))
    || (uniqueFincimex && !b.card_first6 && !b.card_last4)
  ))
  const latest = new Map()
  for (const balance of matches) {
    const previous = latest.get(balance.currency)
    if (!previous || new Date(balance.sms_received_at) > new Date(previous.sms_received_at)) latest.set(balance.currency, balance)
  }
  return { ambiguous: ambiguous && !latest.size, values: [...latest.values()] }
}

const pendingCount = computed(() => visibleEvents.value.filter(event => event.status === 'pending_review').length)
const confirmCategories = computed(() => catalog.value.filter(item => item.kind === confirmForm.kind))
const confirmCategory = computed(() => confirmCategories.value.find(item => item.key === confirmForm.categoryKey) ?? null)
const confirmElements = computed(() => confirmCategory.value?.elements ?? [])
const paymentTypeOptions = [
  { label: 'Movimiento normal', value: 'transaction', icon: 'receipt_long' },
  { label: 'Abono a préstamo realizado', value: 'loan', icon: 'handshake' },
  { label: 'Pago de deuda', value: 'debt', icon: 'credit_card' },
  { label: 'Cuota de financiamiento', value: 'financing', icon: 'payments' }
]
const localToday = () => { const date = new Date(); return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}` }
const paymentTargetOptions = computed(() => (paymentTargets.value[confirmForm.paymentType] ?? [])
  .filter(item => item.remaining_cents > 0)
  .map(item => {
    const label = confirmForm.paymentType === 'loan' ? item.borrower
      : confirmForm.paymentType === 'debt' ? item.creditor
        : `${item.description} · ${item.creditor}`
    return { ...item, label: `${label} · Pendiente ${money(item.remaining_cents, item.currency)}` }
  }))
const houseOptions = computed(() => houses.value.map(house => ({ label: house.name, id: house.id })))
watch(selectedHouseId, () => { accountFilter.value = null; bankFilter.value = null; operationFilter.value = null })

function changeConfirmCategory(key) {
  if (key === confirmForm.categoryKey) return
  confirmForm.categoryKey = key
  confirmForm.elementKey = null
}
function changeConfirmKind(kind) {
  if (kind === confirmForm.kind) return
  confirmForm.kind = kind
  confirmForm.normalKind = kind
  confirmForm.categoryKey = null
  confirmForm.elementKey = null
}
function changePaymentType(type) {
  confirmForm.paymentType = type
  confirmForm.paymentTargetId = null
  confirmForm.categoryKey = null
  confirmForm.elementKey = null
  confirmForm.kind = type === 'transaction' ? confirmForm.normalKind : type === 'loan' ? 'income' : 'expense'
}

async function run(action) { busy.value = true; error.value = ''; notice.value = ''; try { await action() } catch (e) { error.value = e.message } finally { busy.value = false } }
async function load() {
  const [deviceData, eventData, balanceData] = await Promise.all([
    props.api('/banking/devices'), props.api('/banking/sms/events'), props.api('/banking/sms/balances')
  ])
  devices.value = deviceData.devices; events.value = eventData.events; balances.value = balanceData.balances
}
async function refreshSmsStatus() { if (native) smsStatus.value = await getBankingSmsStatus() }
async function loadAccounts() {
  const data = await props.api('/houses')
  houses.value = data.houses
  const results = await Promise.all(houses.value.map(house => props.api(`/houses/${house.id}/bank-accounts`)))
  accounts.value = results.flatMap((result, index) => result.accounts.map(account => ({ ...account, house_name: houses.value[index].name, house_id: houses.value[index].id })))
}
onMounted(async () => { await refreshSmsStatus().catch(() => {}); await run(async () => { await load(); await loadAccounts() }); loading.value = false })
function openAccount(account = null) { fincimexBalanceEvent.value = null; editingAccount.value = account; cardPrefix.value = ''; Object.assign(accountForm, { house: account ? houseOptions.value.find(house => Number(house.id) === Number(account.house_id)) : houseOptions.value.find(house => Number(house.id) === Number(selectedHouseId.value)) ?? null, name: account?.name ?? '', bank_code: account?.bank_code ?? null, card_first6: account?.card_first6 ?? '', card_last4: account?.card_last4 ?? '' }); error.value = ''; dialog.value = 'account' }
function openFincimexAccount(event) {
  openAccount()
  fincimexBalanceEvent.value = event
  accountForm.house = houseOptions.value.find(house => house.id === event.house_id) ?? null
  accountForm.name = 'Tarjeta Clásica'
  accountForm.bank_code = 'FINCIMEX'
}
function identifyAccountBank(value) {
  cardPrefix.value = value
  if (/^\d{8}$/.test(value)) {
    accountForm.card_first6 = value.slice(0, 6)
    const bank = identifyCubanBank(value)
    if (bank && accountForm.bank_code !== 'FINCIMEX') accountForm.bank_code = bank
  }
}
async function createAccount() { await run(async () => {
  if (!accountForm.house?.id) throw new Error('Selecciona una casa.')
  const payload = { name: accountForm.name.trim(), card_first6: accountForm.card_first6, card_last4: accountForm.card_last4 }
  if (fincimexBalanceEvent.value) {
    await props.api(`/banking/sms/events/${fincimexBalanceEvent.value.id}/account`, { method: 'POST', body: JSON.stringify(payload) })
    fincimexBalanceEvent.value = null
    dialog.value = ''; await Promise.all([load(), loadAccounts()]); notice.value = 'Cuenta FINCIMEX configurada; el saldo SMS quedó asociado.'
    return
  }
  const base = `/houses/${accountForm.house.id}/bank-accounts`
  await props.api(editingAccount.value ? `${base}/${editingAccount.value.id}` : base, { method: editingAccount.value ? 'PUT' : 'POST', body: JSON.stringify({ ...payload, bank_code: accountForm.bank_code }) })
  dialog.value = ''; await loadAccounts(); notice.value = 'Cuenta configurada correctamente.'
}) }

function deviceState(device) {
  if (device.revoked_at) return { label: 'Revocado', color: 'negative' }
  if (device.expires_at && new Date(device.expires_at).getTime() < Date.now()) return { label: 'Caducado', color: 'warning' }
  return { label: 'Activo', color: 'positive' }
}
const permissionLabel = value => ({ granted: 'Concedido', denied: 'Denegado', limited: 'Limitado', prompt: 'Por solicitar' }[value] || 'Desconocido')

async function openLink() {
  await run(async () => {
    if (!houses.value.length) houses.value = (await props.api('/houses')).houses
    if (!linkForm.house || Number(linkForm.house.id) !== Number(selectedHouseId.value)) linkForm.house = houseOptions.value.find(house => Number(house.id) === Number(selectedHouseId.value)) ?? null
    error.value = ''; dialog.value = 'link'
  })
}
async function queryBalanceByUssd() { await run(async () => {
  ussdResponse.value = ''; ussdUpdatedAt.value = ''
  const permission = await requestBankingUssdPermission()
  if (!permission.granted) throw new Error('Se necesita permiso de llamadas para enviar la consulta USSD.')
  const result = await queryBankBalanceUssd()
  if (!result.response?.trim()) throw new Error('El operador devolvió una respuesta vacía. Comprueba que la sesión bancaria esté autenticada.')
  ussdResponse.value = result.response.trim()
  ussdUpdatedAt.value = new Date().toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
}) }
async function authenticateByUssd() { await run(async () => {
  ussdAuthNotice.value = ''
  const permission = await requestBankingUssdPermission()
  if (!permission.granted) throw new Error('Se necesita permiso de llamadas para autenticarte por USSD.')
  await authenticateBankUssd(ussdBankCode.value)
  ussdAuthNotice.value = 'Completa la autenticación en la ventana USSD del operador. Al volver a esta app, pulsa “Consultar saldo”.'
}) }
async function linkDevice() { await run(async () => {
  const data = await props.api('/banking/devices', { method: 'POST', body: JSON.stringify({ name: linkForm.name, house_id: linkForm.house?.id ?? null }) })
  // El token viaja cifrado al plugin nativo; nunca se muestra en pantalla.
  try { await configureBankingSms({ apiBaseUrl: bankingSmsApiBaseUrl(), deviceId: data.device.id, token: data.token }) }
  catch (e) {
    try { await props.api(`/banking/devices/${data.device.id}`, { method: 'DELETE' }) }
    catch { throw new Error('No se pudo configurar el teléfono ni revocar el dispositivo creado. Revócalo desde la lista de dispositivos.') }
    throw new Error('No se pudo configurar el teléfono; se revocó el dispositivo creado. Inténtalo de nuevo.')
  }
  dialog.value = ''
  notice.value = 'Dispositivo vinculado y configurado en este teléfono.'
  await load(); await refreshSmsStatus()
}) }
function openUnlink(device) { unlinkTarget.value = device; error.value = ''; dialog.value = 'unlink' }
async function unlinkDevice() { await run(async () => {
  const device = unlinkTarget.value
  await props.api(`/banking/devices/${device.id}`, { method: 'DELETE' })
  if (native && smsStatus.value.deviceId === device.id) await disconnectBankingSms().catch(() => {})
  dialog.value = ''; unlinkTarget.value = null; notice.value = 'Dispositivo desconectado y credencial revocada.'
  await load(); await refreshSmsStatus()
}) }

async function requestReceive() { await run(async () => { await requestBankingSmsReceivePermission(); await refreshSmsStatus() }) }
function openHistory() { error.value = ''; Object.assign(historyForm, { from: '', to: '', limit: 200, onlyUnifiedBalances: false }); dialog.value = 'history' }
function openDiscardHistory() { error.value = ''; dialog.value = 'discardHistory' }
async function discardHistory() { await run(async () => {
  const result = await discardPendingBankingSmsHistory()
  dialog.value = ''
  await refreshSmsStatus()
  notice.value = `${result.removed ?? 0} eventos importados pendientes descartados.`
}) }
async function importHistory() { await run(async () => {
  const permission = await requestBankingSmsHistoryPermission()
  if (!permission.granted) { error.value = 'La importación del historial necesita su propio permiso de lectura de SMS.'; return }
  const result = await importBankingSmsHistory({ from: historyForm.from || null, to: historyForm.to || null, limit: historyForm.limit, onlyUnifiedBalances: historyForm.onlyUnifiedBalances })
  dialog.value = ''
  await load(); await refreshSmsStatus()
  notice.value = `SMS reconocidos: ${result.imported ?? 0}. Pendientes en el dispositivo: ${smsStatus.value?.pendingCount ?? result.pendingCount ?? 0}. Con error: ${smsStatus.value?.failedCount ?? result.failedCount ?? 0}. Omitidos: ${result.skipped ?? 0}.`
}) }
async function toggleCapture(enabled) { await run(async () => {
  await setBankingSmsEnabled(enabled)
  await refreshSmsStatus()
  notice.value = enabled ? 'Lectura de mensajes nuevos activada.' : 'Lectura de mensajes nuevos desactivada.'
}) }
async function syncNow() { await run(async () => {
  await syncBankingSmsNow()
  notice.value = 'Sincronización solicitada; los pendientes se enviarán cuando haya red.'
  await refreshSmsStatus()
}) }

async function openConfirm(event) {
  await run(async () => {
    if (Number(event.house_id) !== Number(selectedHouseId.value)) throw new Error('La operación no pertenece a la casa seleccionada.')
    if (!catalog.value.length) catalog.value = (await props.api('/catalog')).categories
    const [loans, debts, financings] = await Promise.all([
      props.api(`/houses/${event.house_id}/loans`),
      props.api(`/houses/${event.house_id}/debts`),
      props.api(`/houses/${event.house_id}/financings`)
    ])
    const kind = event.operation === 'transfer_received' || event.operation === 'refund' ? 'income' : 'expense'
    const suggestedCategory = event.operation === 'mobile_plan_payment'
      ? catalog.value.find(item => item.kind === 'expense' && ['comunicaciones', 'comunicacion', 'telefonia'].includes(item.name.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().trim()))?.key ?? null
      : null
    const eventHouseId = Number(event.house_id)
    const houseCurrency = houses.value.find(house => Number(house.id) === eventHouseId)?.currency
    paymentTargets.value = {
      loan: loans.loans.filter(item => Number(item.house_id) === eventHouseId && item.currency === houseCurrency),
      debt: debts.debts.filter(item => Number(item.house_id) === eventHouseId && item.currency === houseCurrency),
      financing: financings.financings.filter(item => Number(item.house_id) === eventHouseId && item.currency === houseCurrency)
    }
    Object.assign(confirmForm, { event, kind, normalKind: kind, paymentType: 'transaction', paymentTargetId: null, categoryKey: suggestedCategory, elementKey: null, description: '', occurredOn: event.operation_date || localDateFromIso(event.occurred_at) || localDateFromIso(event.sms_received_at) || '' })
    error.value = ''; dialog.value = 'confirm'
  })
}
async function confirmEvent() { await run(async () => {
  const result = await props.api(`/banking/sms/events/${confirmForm.event.id}/confirm`, {
    method: 'POST',
    body: JSON.stringify({
      kind: confirmForm.kind,
      category_key: confirmForm.paymentType === 'transaction' ? confirmForm.categoryKey : null,
      element_key: confirmForm.paymentType === 'transaction' ? confirmForm.elementKey : null,
      description: confirmForm.paymentType === 'transaction' ? confirmForm.description || null : null,
      occurred_on: confirmForm.occurredOn || null,
      payment_type: confirmForm.paymentType === 'transaction' ? null : confirmForm.paymentType,
      payment_target_id: confirmForm.paymentType === 'transaction' ? null : confirmForm.paymentTargetId
    })
  })
  dialog.value = ''; confirmForm.event = null
  notice.value = result.payment_type === 'loan' ? 'Abono del préstamo y movimiento vinculados.'
    : result.payment_type === 'debt' ? 'Pago de deuda y movimiento vinculados.'
      : result.payment_type === 'financing' ? 'Cuota del financiamiento y gasto vinculados.'
        : 'Evento confirmado y registrado en Movimientos.'
  await load()
}) }
function openDismiss(event) { Object.assign(dismissForm, { event, note: '' }); error.value = ''; dialog.value = 'dismiss' }
async function dismissEvent() { await run(async () => {
  await props.api(`/banking/sms/events/${dismissForm.event.id}/dismiss`, { method: 'POST', body: JSON.stringify({ note: dismissForm.note || null }) })
  dialog.value = ''; dismissForm.event = null; notice.value = 'Evento descartado; queda registrado en la auditoría.'
  await load()
}) }
dismissNotice(notice)
</script>

<template>
  <section class="banking">
    <teleport to="#module-heading-target">
      <div class="bank-navbar-heading"><h1>Sincronización PAGOxMOVIL</h1><p>Revisa tus operaciones por SMS.</p></div>
    </teleport>
    <ModuleHelp module="bancos" />
    <q-banner v-if="error && !dialog" class="alert" role="alert" rounded>{{ error }}<q-btn flat no-caps label="Reintentar" @click="run(load)" /></q-banner>
    <q-banner v-if="notice" class="success" role="status" rounded>{{ notice }}</q-banner>
    <q-banner v-if="!native" class="info" rounded>
      <template #avatar><q-icon name="phone_android" /></template>
      La lectura de SMS y la sincronización automática solo están disponibles en la aplicación Android. Descárgala e instálala en tu teléfono para vincularlo y usar este módulo.
    </q-banner>

    <div v-if="native" class="panel ussd-balance-panel">
      <div class="panel-heading"><div><h2>Consultar todas las cuentas por USSD</h2><p>Autentícate primero en el banco desde esta app. El PIN se introduce en la ventana segura del operador.</p></div></div><q-select v-model="ussdBankCode" :options="ussdBankOptions" emit-value map-options outlined label="Banco de la SIM" class="ussd-bank-select" /><div class="ussd-actions"><q-btn outline no-caps color="primary" icon="lock_open" label="Autenticar en el banco" :loading="busy" @click="authenticateByUssd" /><q-btn unelevated no-caps color="primary" icon="dialpad" label="Consultar todas las cuentas" :loading="busy" @click="queryBalanceByUssd" /></div><q-banner v-if="ussdAuthNotice" class="info" role="status" rounded>{{ ussdAuthNotice }}</q-banner>
      <q-banner v-if="ussdResponse" class="success" role="status" rounded><template #avatar><q-icon name="account_balance_wallet" /></template><div><strong>Respuesta del banco · {{ ussdUpdatedAt }}</strong><pre class="ussd-response">{{ ussdResponse }}</pre><small>Esta respuesta solo se muestra en el dispositivo; no se guarda ni se envía a tu servidor.</small></div></q-banner>
      <p class="hint note">Requiere señal celular, la SIM bancaria seleccionada como SIM predeterminada de llamadas y Android 8 o posterior. La app no solicita ni guarda el PIN bancario.</p>
    </div>

    <div class="panel">
      <div class="panel-heading">
        <div><h2>Dispositivos vinculados</h2><p>Cada teléfono se vincula a una casa y solo puede enviar eventos de esa casa.</p></div>
        <q-btn v-if="native" unelevated no-caps color="primary" icon="add" label="Vincular dispositivo" :disable="busy" @click="openLink" />
        <q-btn v-else tag="a" :href="androidAppDownload" download="nomia-familiar-android.apk" unelevated no-caps color="primary" icon="download" label="Descargar aplicación Android" />
      </div>
      <div v-if="loading" class="empty" role="status">Cargando…</div>
      <div v-else-if="!visibleDevices.length" class="empty">No hay dispositivos vinculados a esta casa.</div>
      <template v-else>
        <div v-for="device in visibleDevices" :key="device.id" class="device-row">
          <div class="device-main">
            <strong>{{ device.name }}</strong>
            <small>{{ device.house_name }} · {{ device.pending_events }} pendiente(s) · Último envío: {{ device.last_seen_at ? formatDateTime(device.last_seen_at) : 'nunca' }}</small>
          </div>
          <q-badge :color="deviceState(device).color">{{ deviceState(device).label }}</q-badge>
          <q-btn flat dense no-caps color="negative" :aria-label="`Desconectar ${device.name}`" @click="openUnlink(device)">Desconectar</q-btn>
        </div>
      </template>
      <p class="hint note">Los dispositivos caducan a los 90 días; vuelve a vincularlos cuando expirezcan.</p>
    </div>

    <div v-if="showSmsControls" class="panel">
      <div class="panel-heading">
        <div><h2>Lectura de SMS en este teléfono</h2>
        <p>La lectura ocurre solo en el dispositivo, con tu consentimiento explícito. Solo se procesan mensajes financieros reconocidos de PAGOxMOVIL; nunca se guardan ni transmiten el texto completo, códigos, claves ni mensajes de otros remitentes.</p></div>
      </div>
      <q-banner v-if="smsStatus.needsReauth" class="alert" role="alert" rounded>
        <template #avatar><q-icon name="lock_reset" /></template>
        El servidor rechazó la credencial de este dispositivo. Vuelve a vincular el dispositivo para reanudar la sincronización.
      </q-banner>
      <q-banner v-if="smsStatus.lastError" class="alert" role="alert" rounded>Último error de sincronización: {{ smsStatus.lastError }}</q-banner>
      <q-banner v-if="smsStatus.latestFailureReason" class="alert" role="alert" rounded>Último SMS con error: {{ smsStatus.latestFailureReason }}</q-banner>
      <div class="status-grid">
        <div class="status-cell"><span>Permiso de SMS nuevos</span><strong>{{ permissionLabel(smsStatus.receivePermission) }}</strong></div>
        <div class="status-cell"><span>Permiso de historial</span><strong>{{ permissionLabel(smsStatus.historyPermission) }}</strong></div>
        <div class="status-cell"><span>Estado de captura</span><strong>{{ smsStatus.configured ? (smsStatus.enabled ? 'Activada' : 'Desactivada') : 'Sin configurar' }}</strong></div>
        <div class="status-cell"><span>Pendientes en el dispositivo</span><strong>{{ smsStatus.pendingCount ?? 0 }}</strong></div>
        <div class="status-cell"><span>SMS con error</span><strong>{{ smsStatus.failedCount ?? 0 }}</strong></div>
        <div class="status-cell"><span>Última sincronización</span><strong>{{ smsStatus.lastSyncAt ? formatDateTime(smsStatus.lastSyncAt) : 'nunca' }}</strong></div>
      </div>
      <p class="hint note">Conceder un permiso no significa que se haya recibido un SMS válido. La sincronización puede retrasarse sin red, por Doze o por restricciones del fabricante.</p>
      <div class="actions">
        <q-btn v-if="smsStatus.configured && smsStatus.receivePermission !== 'granted'" unelevated no-caps color="primary" icon="sms" label="Permitir SMS nuevos" :disable="busy" @click="requestReceive" />
        <q-toggle v-if="smsStatus.configured" label="Leer mensajes nuevos" :model-value="!!smsStatus.enabled" :disable="busy || smsStatus.receivePermission !== 'granted'" @update:model-value="toggleCapture" />
        <q-btn v-if="smsStatus.configured" outline no-caps color="primary" icon="history" label="Importar historial…" :disable="busy" @click="openHistory" />
        <q-btn v-if="smsStatus.configured && smsStatus.pendingCount" flat no-caps color="negative" icon="delete_sweep" label="Descartar importación pendiente" :disable="busy" @click="openDiscardHistory" />
        <q-btn v-if="smsStatus.configured" outline no-caps color="primary" icon="sync" label="Sincronizar ahora" :disable="busy" @click="syncNow" />
      </div>
    </div>

    <div class="panel">
      <div class="panel-heading"><div><h2>Saldos de cuentas</h2><p>Solo ves las cuentas de tu usuario. El último saldo informado por SMS no es un saldo bancario en tiempo real.</p></div><q-btn outline no-caps color="primary" icon="add" label="Configurar cuenta" :disable="busy" @click="openAccount()" /></div>
      <div v-if="visibleAccounts.length" class="balance-grid">
        <article v-for="account in visibleAccounts" :key="account.id" class="balance-card">
          <div class="balance-card-heading"><q-icon name="account_balance" size="22px" /><strong>{{ account.name }} · {{ bankName(account.bank_code) }}</strong></div>
          <span>{{ account.house_name }} · {{ account.card_first6 }}••••{{ account.card_last4 }}</span>
          <q-btn flat dense no-caps color="primary" icon="edit" label="Editar cuenta" :disable="busy" @click="openAccount(account)" />
          <small>Los SMS antiguos sin primeros seis dígitos se asocian por coincidencia parcial cuando hay una sola cuenta posible.</small>
          <small v-if="accountBalances(account).ambiguous">No se puede identificar el saldo: otra cuenta comparte los últimos cuatro dígitos.</small>
          <small v-else-if="!accountBalances(account).values.length">Aún no hay saldo identificado para esta cuenta.</small>
          <template v-else v-for="balance in accountBalances(account).values" :key="balance.id"><small>Saldo disponible informado</small><strong class="balance-value">{{ money(balance.available_balance_cents, balance.currency) }}</strong><small>Recibido {{ formatDateTime(balance.sms_received_at) }}</small></template>
        </article>
      </div>
    </div>

    <div class="panel">
      <div class="panel-heading"><div><h2>Operaciones recibidas</h2><p>Solo se muestran las operaciones de {{ houseOptions.find(house => Number(house.id) === Number(selectedHouseId))?.label || 'esta casa' }}. Cada operación se registra en la casa vinculada al dispositivo que la recibió.</p></div>
      <q-badge v-if="pendingCount" color="warning">{{ pendingCount }} por revisar</q-badge></div>
      <div class="event-filters" v-if="visibleEvents.length">
        <q-select v-model="accountFilter" outlined dense clearable emit-value map-options :options="accountOptions" label="Cuenta" />
        <q-select v-model="bankFilter" outlined dense clearable :options="bankOptions" label="Banco" />
        <q-select v-model="operationFilter" outlined dense clearable emit-value map-options :options="operationOptions" label="Tipo de operación" />
      </div>
      <p v-if="accountFilter" class="hint">Se muestran solo SMS que identifican la cuenta con los primeros seis y últimos cuatro dígitos. Los demás quedan sin asignar.</p>
      <div v-if="loading" class="empty" role="status">Cargando…</div>
      <div v-else-if="!visibleEvents.length" class="empty">Aún no hay eventos de SMS para esta casa.</div>
      <div v-else-if="!filteredEvents.length" class="empty">No hay operaciones para los filtros seleccionados.</div>
      <template v-else>
      <div v-for="event in filteredEvents" :key="event.id" class="event-row">
        <div class="event-main">
          <div class="event-title">
            <strong>{{ operationLabel(event.operation) }}</strong>
            <q-badge :color="statusInfo(event.status).color" :icon="statusInfo(event.status).icon">{{ statusInfo(event.status).label }}</q-badge>
          </div>
          <small>
            {{ event.house_name }} · {{ event.bank_code }}<template v-if="event.card_last4"> · ••••{{ event.card_last4 }}</template> · {{ sourceLabel(event.source) }} · recibido {{ formatDateTime(event.sms_received_at) }}
            <template v-if="event.review_note"> · {{ event.review_note }}</template>
          </small>
          <small v-if="event.sms_detail">Detalle: {{ event.sms_detail }}</small>
          <small v-if="event.external_reference">Referencia: {{ event.external_reference }}</small>
          <small v-if="event.operation_date">Fecha de operación: {{ event.operation_date }}</small>
          <small v-else-if="event.occurred_at">Fecha de operación: {{ formatDateTime(event.occurred_at) }}</small>
        </div>
        <div class="event-amount">
          <strong v-if="event.amount_cents !== null">{{ money(event.amount_cents, event.currency) }}</strong>
          <span v-if="event.available_balance_cents !== null" class="hint">Saldo informado: {{ money(event.available_balance_cents, event.currency) }}</span>
        </div>
        <div v-if="event.status === 'pending_review'" class="event-actions">
          <q-btn unelevated no-caps color="primary" icon="check" label="Revisar y confirmar" :disable="busy" :aria-label="`Confirmar ${operationLabel(event.operation)}`" @click="openConfirm(event)" />
          <q-btn flat no-caps color="negative" icon="close" label="Descartar" :disable="busy" :aria-label="`Descartar ${operationLabel(event.operation)}`" @click="openDismiss(event)" />
        </div>
      <div v-else-if="event.bank_code === 'FINCIMEX' && event.operation === 'balance_snapshot' && !event.card_last4 && visibleAccounts.filter(account => Number(account.house_id) === Number(event.house_id) && account.bank_code === 'FINCIMEX').length !== 1" class="event-actions">
          <q-btn outline no-caps color="primary" icon="credit_card" label="Configurar cuenta" :disable="busy" @click="openFincimexAccount(event)" />
        </div>
      </div>
      </template>
    </div>

    <q-dialog :model-value="!!dialog" @update:model-value="v => { if (!v && !busy) dialog = '' }">
      <q-card class="editor">
        <q-card-section class="editor-title">
          <div>
            <h2 v-if="dialog === 'link'">Vincular dispositivo</h2>
            <h2 v-else-if="dialog === 'unlink'">Desconectar dispositivo</h2>
            <h2 v-else-if="dialog === 'history'">Importar historial de SMS</h2>
            <h2 v-else-if="dialog === 'discardHistory'">Descartar importación pendiente</h2>
            <h2 v-else-if="dialog === 'confirm'">Confirmar operación</h2>
            <h2 v-else-if="dialog === 'dismiss'">Descartar operación</h2>
            <h2 v-else-if="dialog === 'account'">{{ editingAccount ? 'Editar cuenta' : 'Configurar cuenta' }}</h2>
            <p v-if="dialog === 'link'">El teléfono queda autorizado a enviar eventos de la casa elegida. El token se guarda cifrado en el dispositivo.</p>
            <p v-else-if="dialog === 'unlink'">Se revocará la credencial del dispositivo y se detendrá la sincronización. Los eventos ya recibidos se conservan para auditoría.</p>
            <p v-else-if="dialog === 'history'">Se leerán mensajes reconocidos de PAGOxMOVIL y FINCIMEX en el rango elegido, en el dispositivo. Las operaciones financieras quedarán pendientes de revisión.</p>
            <p v-else-if="dialog === 'discardHistory'">Se quitarán solo los eventos importados del historial que siguen pendientes en este teléfono. Los SMS originales permanecen en Mensajes.</p>
            <p v-else-if="dialog === 'confirm'">Revisa los datos y elige categoría y fecha antes de registrar el movimiento.</p>
            <p v-else-if="dialog === 'dismiss'">El evento se marca como descartado y no se registra ningún movimiento.</p>
            <p v-else-if="dialog === 'account'">Indica un nombre y los primeros seis y últimos cuatro dígitos de la tarjeta. El número completo no se guarda.</p>
          </div>
          <q-btn flat round dense icon="close" aria-label="Cerrar" :disable="busy" @click="dialog = ''" />
        </q-card-section>
        <q-card-actions v-if="dialog === 'confirm'" class="confirm-help">
          <ModuleHelp module="confirmar-banco" />
        </q-card-actions>
        <q-card-section>
          <q-banner v-if="error" class="alert" role="alert" rounded>{{ error }}</q-banner>
          <q-form v-if="dialog === 'account'" class="editor-form" @submit="createAccount">
            <q-select v-model="accountForm.house" outlined :options="houseOptions" label="Casa" hint="La cuenta se configura para la casa seleccionada." disable :rules="[v => !!v || 'Selecciona una casa']" />
            <q-input v-model="accountForm.name" outlined label="Nombre de la cuenta" maxlength="100" :rules="[v => !!v?.trim() || 'Indica un nombre']" />
            <q-input v-if="accountForm.bank_code !== 'FINCIMEX'" :model-value="cardPrefix" @update:model-value="identifyAccountBank" outlined label="Primeros ocho dígitos para identificar el banco" inputmode="numeric" maxlength="8" :hint="cardPrefix?.length === 8 && !identifyCubanBank(cardPrefix) ? 'Código no reconocido; selecciona el banco manualmente.' : 'Opcional. Si el código es reconocido, se selecciona el banco. Solo se guardan los primeros seis.'" />
            <q-banner v-else rounded class="info">El SMS de FINCIMEX no incluye el número de tarjeta. Configura los primeros seis y últimos cuatro dígitos para asociar este saldo.</q-banner>
            <q-select v-model="accountForm.bank_code" outlined emit-value map-options :options="[{label: 'Banco Metropolitano', value: 'BANMET'}, {label: 'BANDEC', value: 'BANDEC'}, {label: 'BPA', value: 'BPA'}, {label: 'FINCIMEX', value: 'FINCIMEX'}]" label="Banco" :rules="[v => !!v || 'Selecciona un banco']" />
            <q-input v-model="accountForm.card_first6" outlined label="Primeros seis dígitos" inputmode="numeric" maxlength="6" :rules="[v => /^\d{6}$/.test(v) || 'Indica seis dígitos']" />
            <q-input v-model="accountForm.card_last4" outlined label="Últimos cuatro dígitos" inputmode="numeric" maxlength="4" :rules="[v => /^\d{4}$/.test(v) || 'Indica cuatro dígitos']" />
            <q-btn type="submit" unelevated no-caps color="primary" label="Guardar cuenta" :loading="busy" />
          </q-form>
          <q-form v-else-if="dialog === 'link'" class="editor-form" @submit="linkDevice">
            <q-input v-model="linkForm.name" outlined label="Nombre del dispositivo" maxlength="100" required />
            <q-select v-model="linkForm.house" outlined :options="houseOptions" label="Casa" hint="Solo puedes vincular casas a las que tienes acceso" />
            <q-btn type="submit" unelevated no-caps color="primary" label="Vincular" :loading="busy" />
          </q-form>
          <q-form v-else-if="dialog === 'unlink'" class="editor-form" @submit="unlinkDevice">
            <p class="hint">¿Desconectar <strong>{{ unlinkTarget?.name }}</strong> ({{ unlinkTarget?.house_name }})?</p>
            <q-btn type="submit" unelevated no-caps color="negative" label="Desconectar" :loading="busy" />
          </q-form>
          <q-form v-else-if="dialog === 'history'" class="editor-form" @submit="importHistory">
            <q-toggle v-model="historyForm.onlyUnifiedBalances" label="Solo consultas unificadas de cuentas" />
            <p class="hint">Usa esta opción para recuperar cuentas y saldos sin importar operaciones anteriores.</p>
            <q-input v-model="historyForm.from" outlined label="Desde (opcional)" type="date" />
            <q-input v-model="historyForm.to" outlined label="Hasta (opcional)" type="date" />
            <q-input v-model.number="historyForm.limit" outlined label="Máximo de mensajes" type="number" min="1" max="500" hint="Entre 1 y 500" />
            <q-btn type="submit" unelevated no-caps color="primary" label="Importar" :loading="busy" />
          </q-form>
          <q-form v-else-if="dialog === 'discardHistory'" class="editor-form" @submit="discardHistory">
            <q-btn type="submit" unelevated no-caps color="negative" label="Descartar eventos importados" :loading="busy" />
          </q-form>
          <q-form v-else-if="dialog === 'confirm'" class="editor-form" @submit="confirmEvent">
            <q-banner v-if="confirmForm.event?.operation === 'refund'" rounded class="info">Revisa el movimiento anterior antes de registrar esta devolución para evitar duplicados.</q-banner>
            <q-banner v-if="confirmForm.event?.operation === 'atm_withdrawal'" rounded class="info">La extracción mueve dinero de la cuenta a efectivo. Este formulario registra un movimiento; revisa cómo reflejar ambos saldos.</q-banner>
            <div class="event-summary">
              <strong>{{ operationLabel(confirmForm.event?.operation) }}</strong>
              <span v-if="confirmForm.event?.amount_cents !== null && confirmForm.event?.amount_cents !== undefined">{{ money(confirmForm.event.amount_cents, confirmForm.event.currency) }}</span>
              <span class="hint">{{ confirmForm.event?.house_name }} · {{ confirmForm.event?.bank_code }} · recibido {{ formatDateTime(confirmForm.event?.sms_received_at) }}</span>
            </div>
            <q-select :model-value="confirmForm.paymentType" outlined :options="paymentTypeOptions" option-value="value" option-label="label" emit-value map-options label="Registrar como" aria-label="Destino de la operación" :disable="busy" @update:model-value="changePaymentType">
              <template #prepend><q-icon :name="paymentTypeOptions.find(item => item.value === confirmForm.paymentType)?.icon || 'receipt_long'" /></template>
              <template #option="scope">
                <q-item v-bind="scope.itemProps">
                  <q-item-section avatar><q-icon :name="scope.opt.icon" /></q-item-section>
                  <q-item-section>{{ scope.opt.label }}</q-item-section>
                </q-item>
              </template>
            </q-select>
            <template v-if="confirmForm.paymentType === 'transaction'">
              <q-radio :model-value="confirmForm.kind" val="income" label="Ingreso" @update:model-value="changeConfirmKind" />
              <q-radio :model-value="confirmForm.kind" val="expense" label="Gasto" @update:model-value="changeConfirmKind" />
              <q-select :model-value="confirmForm.categoryKey" outlined :options="confirmCategories" option-value="key" option-label="name" emit-value map-options label="Categoría" aria-label="Categoría de la operación" :disable="busy" :rules="[value => !!value || 'Selecciona una categoría']" hide-bottom-space @update:model-value="changeConfirmCategory">
                <template #prepend><q-icon :name="confirmCategory?.icon || 'category'" /></template>
                <template #option="scope">
                  <q-item v-bind="scope.itemProps">
                    <q-item-section avatar><q-icon :name="scope.opt.icon" /></q-item-section>
                    <q-item-section>{{ scope.opt.name }}</q-item-section>
                  </q-item>
                </template>
              </q-select>
              <q-select :model-value="confirmForm.elementKey" outlined :options="confirmElements" option-value="key" option-label="name" emit-value map-options label="Elemento" aria-label="Elemento de la operación" :disable="busy || !confirmCategory" :rules="[value => !!value || 'Selecciona un elemento']" hide-bottom-space @update:model-value="confirmForm.elementKey = $event">
                <template #prepend><q-icon :name="confirmElements.find(item => item.key === confirmForm.elementKey)?.icon || 'label_outline'" /></template>
                <template #option="scope">
                  <q-item v-bind="scope.itemProps">
                    <q-item-section avatar><q-icon :name="scope.opt.icon" /></q-item-section>
                    <q-item-section>{{ scope.opt.name }}</q-item-section>
                  </q-item>
                </template>
                <template #no-option><q-item><q-item-section>Esta categoría no tiene elementos disponibles.</q-item-section></q-item></template>
              </q-select>
              <q-input v-model="confirmForm.description" outlined label="Descripción (opcional)" maxlength="150" hint="Si se deja vacía se usa la operación del SMS" />
            </template>
            <template v-else>
              <q-select :model-value="confirmForm.paymentTargetId" outlined :options="paymentTargetOptions" option-value="id" option-label="label" emit-value map-options :label="confirmForm.paymentType === 'loan' ? 'Préstamo' : confirmForm.paymentType === 'debt' ? 'Deuda' : 'Financiamiento'" :aria-label="`Seleccionar ${confirmForm.paymentType === 'loan' ? 'préstamo' : confirmForm.paymentType === 'debt' ? 'deuda' : 'financiamiento'} de la casa`" :disable="busy" :rules="[value => !!value || 'Selecciona el concepto al que corresponde el pago']" hide-bottom-space @update:model-value="confirmForm.paymentTargetId = $event">
                <template #prepend><q-icon :name="confirmForm.paymentType === 'loan' ? 'handshake' : confirmForm.paymentType === 'debt' ? 'credit_card' : 'payments'" /></template>
                <template #option="scope">
                  <q-item v-bind="scope.itemProps">
                    <q-item-section avatar><q-icon :name="confirmForm.paymentType === 'loan' ? 'handshake' : confirmForm.paymentType === 'debt' ? 'credit_card' : 'payments'" /></q-item-section>
                    <q-item-section>{{ scope.opt.label }}</q-item-section>
                  </q-item>
                </template>
                <template #no-option><q-item><q-item-section>No hay conceptos con saldo pendiente en esta casa.</q-item-section></q-item></template>
              </q-select>
              <q-banner rounded class="info">El pago se registrará con el importe y la fecha de esta operación, se vinculará al concepto seleccionado y generará un solo movimiento con la categoría contable correspondiente.</q-banner>
            </template>
            <q-input v-model="confirmForm.occurredOn" outlined label="Fecha del movimiento" type="date" :max="confirmForm.paymentType === 'transaction' ? undefined : localToday()" :hint="confirmForm.paymentType === 'transaction' ? 'Indica la fecha de la operación; la recepción del SMS puede ser posterior.' : 'La fecha del pago no puede ser futura.'" required />
            <q-btn type="submit" unelevated no-caps color="primary" label="Confirmar y registrar" :loading="busy" />
          </q-form>
          <q-form v-else-if="dialog === 'dismiss'" class="editor-form" @submit="dismissEvent">
            <q-input v-model="dismissForm.note" outlined label="Motivo (opcional)" maxlength="300" type="textarea" />
            <q-btn type="submit" unelevated no-caps color="negative" label="Descartar evento" :loading="busy" />
          </q-form>
        </q-card-section>
      </q-card>
    </q-dialog>
  </section>
</template>

<style scoped>
.ussd-response{margin:12px 0 8px;white-space:pre-wrap;overflow-wrap:anywhere;font:600 14px/1.55 inherit;color:inherit}
.heading { display: flex; align-items: center; justify-content: space-between; gap: 18px; }
.heading h1 { font-size: 23px; line-height: 1.3; letter-spacing: 0; color: #24354a; margin: 0; }
.heading p, .panel-heading p, .editor-title p { color: #687285; line-height: 1.6; margin-top: 9px; }
.alert, .success, .info { margin-top: 20px; background: #fff1f0; color: #a53535; }
.success { background: #eaf9f1; color: #287954; }
.info { background: #eef4fb; color: #33587a; }
.panel { background: #fff; border: 1px solid #e6e9f0; border-radius: 14px; margin-top: 18px; padding: 20px; }
.panel-heading { display: flex; align-items: start; justify-content: space-between; gap: 14px; }
.panel-heading h2 { font-size: 16px; margin: 0; color: #24354a; }
.device-row, .balance-row, .event-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 14px 0; border-bottom: 1px solid #eef0f4; flex-wrap: wrap; }
.device-row:last-child, .balance-row:last-child, .event-row:last-child { border-bottom: 0; }
.device-main, .balance-main, .event-main { display: flex; flex-direction: column; gap: 4px; min-width: 220px; flex: 1; }
.device-main small, .balance-main small, .event-main small, .hint { color: #737d8d; font-size: 12px; }
.event-title { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
.event-amount { display: flex; flex-direction: column; align-items: end; gap: 3px; }
.event-actions { display: flex; gap: 8px; flex-wrap: wrap; }
.empty { padding: 24px 0; color: #687285; }
.note { margin-top: 14px; }
.status-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 12px; margin-top: 16px; }
.status-cell { background: #f7f9fc; border: 1px solid #e6e9f0; border-radius: 10px; padding: 12px 14px; display: flex; flex-direction: column; gap: 4px; }
.status-cell span { color: #737d8d; font-size: 11px; font-weight: 700; letter-spacing: 0.4px; }
.status-cell strong { font-size: 14px; color: #24354a; }
.actions { display: flex; align-items: center; gap: 14px; margin-top: 16px; flex-wrap: wrap; }
.editor { width: 460px; max-width: 95vw; border-radius: 16px; padding: 12px; }
.editor-title { display: flex; justify-content: space-between; gap: 10px; }
.confirm-help { padding: 0 16px; }
.editor h2 { font-size: 21px; font-weight: 800; margin: 0; }
.editor-form { display: grid; gap: 17px; }
.editor .alert { margin: 0 0 16px; }
.event-summary { display: flex; flex-direction: column; gap: 4px; background: #f7f9fc; border-radius: 10px; padding: 12px 14px; }
.balance-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 240px), 1fr)); gap: 14px; margin-top: 16px; }
.balance-card { border: 1px solid #dce8f2; border-radius: 12px; padding: 18px; display: flex; flex-direction: column; gap: 8px; background: #f8fbfe; color: #274763; }
.balance-card-heading { display: flex; align-items: center; gap: 9px; color: #07539c; }
.balance-card span, .balance-card small { color: #687b8d; font-size: 12px; }
.balance-card .balance-value { font-size: 24px; color: #123e68; }
.event-filters { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 200px), 1fr)); gap: 12px; margin-top: 18px; }
.configured-accounts { display: grid; gap: 5px; padding: 14px; margin-top: 16px; background: #f7f9fc; border-radius: 10px; color: #526a80; font-size: 13px; }
.banking { color: #274763; }
.heading { padding: 4px 0 6px; }
.heading h1 { color: #073568; font-weight: 800; }
.heading p, .panel-heading p, .editor-title p { color: #60798e; }
.panel { border-color: #dbeaf3; box-shadow: 0 4px 18px #1d527009; }
.panel-heading h2 { color: #073568; font-weight: 800; }
.status-cell, .event-summary { background: #f3f9fd; border-color: #dbeaf3; }
.status-cell strong { color: #073568; }
.status-cell span, .device-main small, .balance-main small, .event-main small, .hint { color: #60798e; }
.device-row, .balance-row, .event-row { border-color: #e5f0f6; }
.balance-card { background: #f3f9fd; border-color: #d6eaf5; box-shadow: 0 3px 12px #07539c08; }
.balance-card-heading { color: #0756a3; }
.balance-value { overflow-wrap: anywhere; }
.banking :deep(.q-btn:focus-visible), .banking :deep(.q-field:focus-within) { outline: 2px solid #007ebd; outline-offset: 2px; }
@media (max-width: 650px) {
  .heading { align-items: flex-start; flex-direction: column; }
  .panel { padding: 16px; }
  .panel-heading { flex-direction: column; }
  .event-amount { align-items: start; }
  .device-main, .balance-main, .event-main { min-width: 0; flex-basis: 100%; overflow-wrap: anywhere; }
  .event-actions, .event-actions .q-btn { width: 100%; }
  .status-grid { grid-template-columns: repeat(auto-fit, minmax(min(100%, 145px), 1fr)); }
  .editor { max-width: 96vw; padding: 4px; }
}
</style>
