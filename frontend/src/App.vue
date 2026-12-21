<script setup>
import { dismissNotice } from './dismissNotice.js'
import { computed, onMounted, onUnmounted, reactive, ref, watch } from 'vue'
import Finance from './Finance.vue'
import Nomenclators from './Nomenclators.vue'
import HouseInvitations from './HouseInvitations.vue'
import Banking from './Banking.vue'
import AdminBackup from './AdminBackup.vue'
import AdminAudit from './AdminAudit.vue'
import ModuleHelp from './ModuleHelp.vue'
import logo from './sp-system-logo.png'
import { useQuasar } from 'quasar'
import { Capacitor } from '@capacitor/core'
import { isNativeApiAvailable, nativeApiRequest } from './services/native-api.js'
import { disconnectBankingSms, isBankingSmsAvailable } from './services/banking-sms.js'
import { getDailyReminderLaunchRoute, getDailyReminderStatus, isDailyReminderAvailable, requestDailyReminderPermission, setDailyReminderEnabled } from './services/daily-reminder.js'

// La web usa el mismo origen para compartir las cookies de sesión y CSRF.
// La URL absoluta se reserva para la app nativa, que no comparte el origen web.
const isNativeApp = Capacitor.isNativePlatform()
const serverStorageKey = 'nomia-api-server-url'
const apiBase = ref('')
const serverInput = ref('')
const serverConfigured = ref(!isNativeApp)
const dailyReminderEnabled = ref(false)
const dailyReminderChoiceKey = 'nomia-daily-expense-reminder-choice'

const routePages = new Set(['inicio', 'movimientos', 'presupuestos', 'prestamos', 'deudas', 'financiamientos', 'bancos', 'casas', 'invitaciones', 'nomencladores', 'admin', 'salvas', 'auditoria'])
const adminPages = new Set(['admin', 'salvas', 'auditoria'])
function pageFromUrl() {
  const candidate = window.location.hash.match(/^#\/([^/?#]+)/)?.[1]
  return routePages.has(candidate) ? candidate : 'inicio'
}
const user = ref(null), page = ref(pageFromUrl()), loading = ref(true), busy = ref(false)
const csrfToken = ref('')
const dialog = ref(''), error = ref(''), notice = ref(''), users = ref([]), registrationPending = ref(false)
const login = reactive({ email: '', password: '' })
const registration = reactive({ name: '', email: '', password: '' })
const drawer = ref(false)
const selectedHouseId = ref(null)
const $q = useQuasar()
const financePages = ['inicio', 'movimientos', 'presupuestos', 'prestamos', 'deudas', 'financiamientos', 'casas']
const navigationGroups = [
  {
    key: 'finanzas', label: 'Finanzas', icon: 'account_balance_wallet',
    items: [
      { key: 'movimientos', label: 'Movimientos', icon: 'receipt_long' },
      { key: 'presupuestos', label: 'Presupuestos', icon: 'savings' },
      { key: 'bancos', label: 'Bancos', icon: 'account_balance' }
    ]
  },
  {
    key: 'creditos', label: 'Compromisos financieros', icon: 'account_balance',
    items: [
      { key: 'prestamos', label: 'Préstamos otorgados', icon: 'handshake' },
      { key: 'deudas', label: 'Deudas', icon: 'credit_card' },
      { key: 'financiamientos', label: 'Créditos y financiamientos', icon: 'payments' }
    ]
  },
  {
    key: 'casas', label: 'Casas', icon: 'home_work',
    items: [
      { key: 'casas', label: 'Casas', icon: 'home_work' },
      { key: 'invitaciones', label: 'Invitaciones', icon: 'mail' },
      { key: 'nomencladores', label: 'Nomencladores', icon: 'category' }
    ]
  },
  {
    key: 'administracion', label: 'Administración', icon: 'admin_panel_settings', admin: true,
    items: [{ key: 'admin', label: 'Usuarios y roles', icon: 'manage_accounts' }, { key: 'salvas', label: 'Salvas y restauración', icon: 'backup' }, { key: 'auditoria', label: 'Auditoría', icon: 'fact_check' }]
  }
]
const creditPages = ['prestamos', 'deudas', 'financiamientos']
const expandedGroup = ref(adminPages.has(page.value) ? 'administracion' : ['casas', 'invitaciones', 'nomencladores'].includes(page.value) ? 'casas' : creditPages.includes(page.value) ? 'creditos' : 'finanzas')
watch(page, target => {
  expandedGroup.value = adminPages.has(target) ? 'administracion' : ['casas', 'invitaciones', 'nomencladores'].includes(target) ? 'casas' : creditPages.includes(target) ? 'creditos' : 'finanzas'
})
const isAdmin = computed(() => user.value?.role === 'admin')
const initials = computed(() => (user.value?.name || 'U').split(' ').slice(0, 2).map(x => x[0]).join('').toUpperCase())

async function api(path, options = {}) {
  const cookie = document.cookie.split('; ').find(x => x.startsWith('XSRF-TOKEN='))
  const csrfHeader = csrfToken.value
    ? { 'X-CSRF-TOKEN': csrfToken.value }
    : { 'X-XSRF-TOKEN': cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '' }
  const headers = { Accept: 'application/json', 'Content-Type': 'application/json', ...csrfHeader, ...options.headers }
  let data, ok
  if (isNativeApiAvailable() && apiBase.value) {
    const result = await nativeApiRequest(`${apiBase.value}/api${path}`, { ...options, headers })
    data = JSON.parse(result.body || 'null')
    ok = result.status >= 200 && result.status < 300
  } else {
    const response = await fetch(`${apiBase.value}/api${path}`, { credentials: apiBase.value ? 'include' : 'same-origin', ...options, headers })
    data = response.headers.get('content-type')?.toLowerCase().includes('application/json') ? await response.json().catch(() => null) : null
    ok = response.ok
  }
  if (!ok || !data) throw new Error((data?.errors && Object.values(data.errors).flat().join(' ')) || data?.message || 'No se pudo conectar con la API. Comprueba la URL del servidor y vuelve a intentarlo.')
  if (data.csrf_token) csrfToken.value = data.csrf_token
  return data
}
async function downloadDatabaseBackup() {
  const response = await fetch(`${apiBase.value}/api/admin/backups/download`, { credentials: apiBase.value ? 'include' : 'same-origin', headers: { Accept: 'application/octet-stream' } })
  if (!response.ok) throw new Error('No se pudo crear la salva. Comprueba el acceso de administrador y la configuración del servidor.')
  const file = await response.blob()
  const url = URL.createObjectURL(file)
  const link = document.createElement('a')
  link.href = url
  link.download = `salva-postgresql-${new Date().toISOString().slice(0, 10)}.dump`
  document.body.appendChild(link)
  link.click()
  link.remove()
  window.setTimeout(() => URL.revokeObjectURL(url), 60000)
}
async function restoreDatabaseBackup(file) {
  const cookie = document.cookie.split('; ').find(x => x.startsWith('XSRF-TOKEN='))
  const csrfHeader = csrfToken.value ? { 'X-CSRF-TOKEN': csrfToken.value } : { 'X-XSRF-TOKEN': cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '' }
  const response = await fetch(`${apiBase.value}/api/admin/backups/restore`, { method: 'POST', credentials: apiBase.value ? 'include' : 'same-origin', headers: { Accept: 'application/json', 'Content-Type': 'application/octet-stream', ...csrfHeader }, body: file })
  if (!response.ok) {
    const data = await response.json().catch(() => null)
    throw new Error(data?.message || (response.status === 413 ? 'La salva supera el límite de 256 MiB.' : 'No se pudo restaurar la salva. Comprueba el archivo y la conexión.'))
  }
  window.location.reload()
}
async function run(action) {
  busy.value = true; error.value = ''; notice.value = ''
  try { await action() } catch (e) { error.value = e.message } finally { busy.value = false }
}
function openDialog(name) { error.value = ''; dialog.value = name }
async function refresh() {
  const u = await api('/users')
  users.value = u.users
}
function setPage(target, replace = false) {
  if (!routePages.has(target)) return
  page.value = target
  const hash = `#/${target}`
  if (window.location.hash !== hash) {
    const url = `${window.location.pathname}${window.location.search}${hash}`
    window.history[replace ? 'replaceState' : 'pushState'](null, '', url)
  }
}
function restorePageFromUrl() {
  const target = pageFromUrl()
  if (user.value && adminPages.has(target) && !isAdmin.value) { setPage('inicio', true); return }
  page.value = target
  if (target === 'admin' && isAdmin.value) void run(refresh)
}
async function admin() { setPage('admin'); await run(refresh) }
function navigate(target) {
  if (adminPages.has(target) && !isAdmin.value) return
  if (target === 'admin') void admin()
  else setPage(target)
  if ($q.screen.lt.md) drawer.value = false
}
function invitationAccepted() {
  window.dispatchEvent(new Event('house-access-updated'))
  notice.value = 'La casa compartida ya aparecerá en tus módulos.'
}
async function signIn() { await run(async () => {
  const result = await api('/session', { method: 'POST', body: JSON.stringify(login) })
  // Evita mostrar éxito cuando el WebView responde con su página local en vez
  // de la API o cuando el backend no devuelve una sesión autenticada.
  const authenticatedUser = result.user ?? (await api('/session')).user
  if (!authenticatedUser?.id) throw new Error('La sesión no quedó activa. Comprueba la conexión con el servidor e inténtalo de nuevo.')
  user.value = authenticatedUser
  if (adminPages.has(page.value) && !isAdmin.value) setPage('inicio', true)
  else if (page.value === 'admin') await refresh()
  login.password = ''; dialog.value = ''; notice.value = 'Sesión iniciada correctamente.'
}) }
async function signOut() { await run(async () => {
  // Al cerrar sesión se detiene la captura y se limpian los pendientes locales
  // del plugin bancario; la revocación de dispositivos queda en Bancos.
  if (isBankingSmsAvailable()) await disconnectBankingSms().catch(() => {})
  await api('/session', { method: 'DELETE' }); user.value = null; users.value = []; setPage('inicio', true); notice.value = 'Sesión cerrada.'
}) }
async function register() { await run(async () => {
  await api('/register', { method: 'POST', body: JSON.stringify(registration) })
  Object.assign(registration, { name: '', email: '', password: '' }); dialog.value = ''; registrationPending.value = true
}) }
async function changeStatus(row) { await run(async () => {
  await api(`/users/${row.id}/status`, { method: 'PATCH', body: JSON.stringify({ active: !row.active }) }); await refresh(); notice.value = 'Estado de la cuenta actualizado.'
}) }
function normalizeServerUrl(value) {
  const input = value.trim()
  if (!input) throw new Error('Escribe la dirección del servidor.')
  const url = new URL(/^[a-z][a-z\d+.-]*:\/\//i.test(input) ? input : `http://${input}`)
  if (!['http:', 'https:'].includes(url.protocol) || url.username || url.password || url.pathname !== '/' || url.search || url.hash) {
    throw new Error('Escribe una IP o un dominio con http:// o https:// y puerto opcional. No incluyas rutas.')
  }
  return url.origin
}
async function initializeDailyReminder() {
  if (!isDailyReminderAvailable()) return
  const status = await getDailyReminderStatus()
  dailyReminderEnabled.value = status.enabled
  const choice = localStorage.getItem(dailyReminderChoiceKey)
  if (status.enabled || choice === 'disabled' || choice === 'denied') return
  const permission = await requestDailyReminderPermission()
  if (permission.granted) {
    await setDailyReminderEnabled(true)
    dailyReminderEnabled.value = true
    localStorage.setItem(dailyReminderChoiceKey, 'enabled')
  } else localStorage.setItem(dailyReminderChoiceKey, 'denied')
}
async function toggleDailyReminder() {
  if (!isDailyReminderAvailable()) return
  try {
    if (dailyReminderEnabled.value) {
      await setDailyReminderEnabled(false)
      dailyReminderEnabled.value = false
      localStorage.setItem(dailyReminderChoiceKey, 'disabled')
      notice.value = 'Recordatorio diario desactivado.'
      return
    }
    const permission = await requestDailyReminderPermission()
    if (!permission.granted) throw new Error('Activa el permiso de notificaciones de Economia Familiar en los ajustes del teléfono.')
    await setDailyReminderEnabled(true)
    dailyReminderEnabled.value = true
    localStorage.setItem(dailyReminderChoiceKey, 'enabled')
    notice.value = 'Recibirás el recordatorio diario a las 8:00 p. m.'
  } catch (e) { error.value = e?.message || 'No se pudo actualizar el recordatorio.' }
}
function openReminderRoute(event) {
  if (event?.detail === 'movimientos') setPage('movimientos')
}
async function saveServer() {
  busy.value = true; error.value = ''
  try {
    const url = normalizeServerUrl(serverInput.value)
    let data, ok
    if (isNativeApiAvailable()) {
      const result = await nativeApiRequest(`${url}/api/session`, { headers: { Accept: 'application/json' } })
      data = JSON.parse(result.body || 'null')
      ok = result.status >= 200 && result.status < 300
    } else {
      const response = await fetch(`${url}/api/session`, { credentials: 'include', headers: { Accept: 'application/json' } })
      data = await response.json().catch(() => null)
      ok = response.ok
    }
    if (!ok || !data || !Object.hasOwn(data, 'user')) throw new Error('El servidor no devolvió una respuesta válida de la API.')
    apiBase.value = isNativeApp ? url : ''
    if (isNativeApp) localStorage.setItem(serverStorageKey, url)
    serverConfigured.value = true
    user.value = data.user
    users.value = []
    csrfToken.value = data.csrf_token || ''
    dialog.value = ''
    error.value = ''
    if (user.value && adminPages.has(page.value) && !isAdmin.value) setPage('inicio', true)
    await initializeDailyReminder().catch(() => {})
  } catch (e) {
    error.value = e instanceof TypeError ? 'No se pudo conectar. Revisa la dirección, la red y que el servidor permita la conexión de la app.' : e.message
  } finally { busy.value = false; loading.value = false }
}
onMounted(async () => {
  window.addEventListener('popstate', restorePageFromUrl)
  window.addEventListener('nomia-open-route', openReminderRoute)
  const launchRoute = await getDailyReminderLaunchRoute().catch(() => null)
  if (launchRoute && routePages.has(launchRoute)) setPage(launchRoute, true)
  if (isNativeApp) {
    const savedServer = localStorage.getItem(serverStorageKey) || ''
    serverInput.value = savedServer
    apiBase.value = savedServer
    if (!savedServer) { loading.value = false; return }
  }
  await run(async () => { user.value = (await api('/session')).user })
  if (user.value && adminPages.has(page.value) && !isAdmin.value) setPage('inicio', true)
  else if (user.value && page.value === 'admin') await run(refresh)
  await initializeDailyReminder().catch(() => {})
  loading.value = false; serverConfigured.value = true
})
onUnmounted(() => {
  window.removeEventListener('popstate', restorePageFromUrl)
  window.removeEventListener('nomia-open-route', openReminderRoute)
})
dismissNotice(notice)
</script>

<template>
  <q-layout v-if="isNativeApp && !serverConfigured" view="hHh LpR fFf" class="app-shell">
    <q-page-container><q-page class="server-setup-page"><q-card class="server-setup-card">
      <img :src="logo" alt="SP System" class="server-setup-logo" />
      <div class="eyebrow"><span></span> CONFIGURACIÓN INICIAL</div>
      <h1>Conecta con tu servidor<span class="accent">.</span></h1>
      <p class="lead">Escribe la dirección del servidor de tu organización. La guardaremos en este dispositivo y podrás cambiarla después.</p>
      <q-banner v-if="error" class="message error-message" rounded>{{ error }}</q-banner>
      <q-form class="form-stack" @submit="saveServer"><label>Dirección del servidor<q-input v-model="serverInput" outlined type="text" inputmode="url" placeholder="http://10.0.0.20:8080" autocomplete="url" autocapitalize="off" spellcheck="false" required /></label><div class="server-url-hint">Puedes escribir una IP o dominio, con puerto si hace falta. Ejemplo: <strong>http://10.11.9.2:8080</strong></div><q-btn type="submit" unelevated no-caps class="primary-button full-width" icon-right="arrow_forward" label="Probar y guardar servidor" :loading="busy" /></q-form>
    </q-card></q-page></q-page-container>
  </q-layout>
  <q-layout v-else view="hHh LpR fFf" class="app-shell">
    <q-header class="topbar">
      <q-toolbar class="toolbar">
        <q-btn v-if="user" flat round dense icon="menu" aria-label="Abrir o cerrar menú" :aria-expanded="drawer" aria-controls="mobile-module-navigation" class="mobile-menu" @click="drawer = !drawer" />
        <button class="brand" @click="navigate('inicio')" aria-label="Ir al inicio">
          <img :src="logo" alt="SP System" class="brand-logo" />
        </button>
        <div v-show="user" id="module-heading-target" class="navbar-module-heading">
          <div v-if="isAdmin && page === 'admin'"><h1>Activación de usuarios</h1><p>Administra el acceso de las cuentas registradas.</p></div>
        </div>

        <nav v-if="user" class="top-navigation" aria-label="Navegación principal">
          <q-btn flat no-caps icon="dashboard" label="Resumen" :class="{ 'top-nav-active': page === 'inicio' }" :aria-current="page === 'inicio' ? 'page' : undefined" @click="navigate('inicio')" />
          <template v-for="group in navigationGroups" :key="group.key">
            <q-btn-dropdown v-if="!group.admin || isAdmin" flat no-caps :icon="group.icon" :label="group.label" :class="{ 'top-nav-active': group.items.some(item => item.key === page) }">
              <q-list><q-item v-for="item in group.items" :key="item.key" clickable v-close-popup :active="page === item.key" :aria-current="page === item.key ? 'page' : undefined" @click="navigate(item.key)"><q-item-section avatar><q-icon :name="item.icon" /></q-item-section><q-item-section>{{ item.label }}</q-item-section></q-item></q-list>
            </q-btn-dropdown>
          </template>
        </nav>
        <q-space />

        <q-btn v-if="isNativeApp" flat no-caps icon="dns" label="Servidor" aria-label="Cambiar servidor" @click="openDialog('server'); serverInput = apiBase" />
        <q-btn v-if="isNativeApp && isDailyReminderAvailable()" flat round dense :icon="dailyReminderEnabled ? 'notifications_active' : 'notifications_none'" :color="dailyReminderEnabled ? 'primary' : 'grey-7'" aria-label="Activar o desactivar el recordatorio diario" @click="toggleDailyReminder"><q-tooltip>Recordatorio diario a las 8:00 p. m. — {{ dailyReminderEnabled ? 'activado' : 'desactivado' }}</q-tooltip></q-btn>

        <div v-show="user" id="house-selector-target" class="toolbar-house"></div>

        <q-btn v-if="!user" unelevated no-caps class="primary-button" icon="login" label="Iniciar sesión" :disable="loading" @click="openDialog('login')" />
        <q-btn v-else flat no-caps class="account-button" aria-label="Menú de usuario">
          <q-avatar size="34px" class="avatar">{{ initials }}</q-avatar>
          <q-icon name="expand_more" size="18px" />
          <q-menu anchor="bottom right" self="top right" class="account-menu">
            <div class="menu-profile"><strong>{{ user.name }}</strong><span>{{ user.email }}</span></div>
            <q-separator />
            <q-list padding style="min-width:200px">
              <q-item clickable v-close-popup @click="navigate('inicio')"><q-item-section avatar><q-icon name="home" /></q-item-section><q-item-section>Inicio</q-item-section></q-item>
              <q-item v-if="isNativeApp" clickable v-close-popup @click="toggleDailyReminder"><q-item-section avatar><q-icon :name="dailyReminderEnabled ? 'notifications_active' : 'notifications_none'" /></q-item-section><q-item-section><q-item-label>Recordatorio diario</q-item-label><q-item-label caption>{{ dailyReminderEnabled ? 'Activado · 8:00 p. m.' : 'Desactivado' }}</q-item-label></q-item-section></q-item>
              <q-item v-if="isAdmin" clickable v-close-popup @click="admin"><q-item-section avatar><q-icon name="manage_accounts" /></q-item-section><q-item-section>Administrar usuarios</q-item-section></q-item>
              <q-separator spaced />
              <q-item clickable v-close-popup @click="signOut"><q-item-section avatar><q-icon name="logout" /></q-item-section><q-item-section>Cerrar sesión</q-item-section></q-item>
            </q-list>
          </q-menu>
        </q-btn>
      </q-toolbar>

    </q-header>

    <q-drawer v-if="user" id="mobile-module-navigation" v-model="drawer" overlay :width="240" bordered class="side-nav">
      <div class="side-intro"><span>Tu espacio</span><strong>Finanzas del hogar</strong></div>
      <nav aria-label="Módulos"><q-list padding>
        <q-item clickable :active="page === 'inicio'" active-class="nav-active" class="nav-item nav-standalone"
          :aria-current="page === 'inicio' ? 'page' : undefined" @click="navigate('inicio')">
          <q-item-section avatar><q-icon name="dashboard" /></q-item-section><q-item-section>Resumen</q-item-section>
        </q-item>
        <q-expansion-item v-for="group in navigationGroups" v-show="!group.admin || isAdmin" :key="group.key"
          :model-value="expandedGroup === group.key" :label="group.label" :icon="group.icon"
          expand-separator header-class="nav-group-header" @show="expandedGroup = group.key" @hide="expandedGroup = ''">
          <q-item v-for="item in group.items" :key="item.key" clickable :active="page === item.key" active-class="nav-active"
            class="nav-item nav-child" :aria-current="page === item.key ? 'page' : undefined" @click="navigate(item.key)">
            <q-item-section avatar><q-icon :name="item.icon" /></q-item-section><q-item-section>{{ item.label }}</q-item-section>
          </q-item>
        </q-expansion-item>
      </q-list></nav>
    </q-drawer>
    <div v-if="user" class="mobile-quick-nav" role="navigation" aria-label="Accesos rápidos"><q-btn v-for="item in [{key:'inicio',label:'Resumen',icon:'dashboard'}, {key:'movimientos',label:'Movimientos',icon:'receipt_long'}, {key:'bancos',label:'Cuentas',icon:'account_balance'}, {key:'presupuestos',label:'Presupuesto',icon:'savings'}]" :key="item.key" flat no-caps :icon="item.icon" :label="item.label" :class="{ 'top-nav-active': page === item.key }" :aria-current="page === item.key ? 'page' : undefined" @click="navigate(item.key)" /></div>
    <q-page-container><q-page class="page-wrap" :class="{ 'summary-page': user, 'dashboard-page': user && page === 'inicio' }"><div class="content">
      <q-banner v-if="error && !dialog" class="message error-message" rounded><template #avatar><q-icon name="error_outline" /></template>{{ error }}<template #action><q-btn flat round icon="close" @click="error = ''" /></template></q-banner>
      <q-banner v-if="notice" class="message success-message" rounded><template #avatar><q-icon name="check_circle_outline" /></template>{{ notice }}<template #action><q-btn flat round icon="close" @click="notice = ''" /></template></q-banner>
      <Finance v-if="user" v-show="financePages.includes(page)" v-model:selected-house-id="selectedHouseId" :api="api" :user-id="user.id" :section="page" @show-debts="navigate('deudas')" @show-loans="navigate('prestamos')" @show-financings="navigate('financiamientos')" @show-movements="navigate('movimientos')" @show-accounts="navigate('bancos')" />
      <HouseInvitations v-if="user && page === 'invitaciones'" :api="api" @accepted="invitationAccepted" />
      <Nomenclators v-if="user && page === 'nomencladores'" :api="api" />
      <Banking v-if="user && page === 'bancos'" :selected-house-id="selectedHouseId" :api="api" />
      <AdminBackup v-if="user && isAdmin && page === 'salvas'" :download="downloadDatabaseBackup" :restore="restoreDatabaseBackup" />
      <AdminAudit v-if="user && isAdmin && page === 'auditoria'" :api="api" />
      <template v-if="!user"><div class="eyebrow"><span></span> TU ESPACIO DE TRABAJO</div><h1>Todo comienza aquí<span class="accent">.</span></h1><p class="lead">Organiza las finanzas de tus casas en un espacio privado.</p>
        <q-banner v-if="registrationPending" class="message success-message" rounded>Tu cuenta se creó y está pendiente de activación por un administrador. Podrás iniciar sesión cuando se active.</q-banner>
        <div class="welcome-card"><div class="welcome-icon"><q-icon name="waving_hand" size="28px" /></div><div><div class="card-kicker">BIENVENIDO</div><h2>{{ user ? `Hola, ${user.name}` : 'Bienvenido a tu panel' }}</h2><p>{{ user ? 'Tu sesión está activa. Usa el menú de usuario para acceder a las opciones disponibles.' : 'Inicia sesión para acceder a tu espacio de trabajo y a las herramientas disponibles.' }}</p>
          <div class="heading-actions"><q-btn v-if="!user" unelevated no-caps class="primary-button" label="Iniciar sesión" icon-right="arrow_forward" @click="openDialog('login')" /><q-btn v-if="!user" outline no-caps class="secondary-button" label="Crear cuenta" icon="person_add" @click="openDialog('register')" /><q-btn v-else-if="isAdmin" unelevated no-caps class="primary-button" label="Administrar usuarios" icon-right="arrow_forward" @click="admin" /></div>
        </div></div><div class="footnote"><q-icon name="lock_outline" size="17px" /> Acceso protegido para tu equipo</div>
      </template>
      <template v-else-if="isAdmin && page === 'admin'">
        <ModuleHelp module="admin" />
        <div class="table-card"><div class="table-heading"><div><h2>Cuentas registradas</h2><p>Activa el acceso o suspende una cuenta.</p></div><q-badge class="count-badge">{{ users.length }} usuarios</q-badge></div><div class="table-scroll"><table><thead><tr><th>USUARIO</th><th>ROL</th><th>ESTADO</th><th>ACCIÓN</th></tr></thead><tbody><tr v-for="row in users" :key="row.id"><td><div class="person-cell"><q-avatar size="38px" class="avatar">{{ row.name.charAt(0).toUpperCase() }}</q-avatar><div><strong>{{ row.name }}</strong><span>{{ row.email }}</span></div></div></td><td>{{ row.role === 'admin' ? 'Administrador' : 'Usuario' }}</td><td><span class="access-label">{{ row.active ? 'Activo' : 'Pendiente / desactivado' }}</span></td><td><q-btn unelevated no-caps :color="row.active ? 'negative' : 'positive'" :label="row.active ? 'Desactivar' : 'Activar'" :disable="busy || row.id === user.id" @click="changeStatus(row)" /></td></tr><tr v-if="!users.length"><td colspan="4" class="empty">No hay usuarios para mostrar.</td></tr></tbody></table></div></div>
      </template>
    </div></q-page>
      <footer v-if="user" class="app-footer"><div class="app-footer-content"><q-icon name="lock_outline" size="17px" /> Acceso por casa</div></footer>
    </q-page-container>

    <q-dialog :model-value="!!dialog" @update:model-value="v => { if (!v) dialog = '' }"><q-card class="dialog-card"><q-card-section class="dialog-header"><div><div class="card-kicker">{{ dialog === 'server' ? 'CONEXIÓN' : dialog === 'login' ? 'BIENVENIDO DE NUEVO' : 'CUENTA PERSONAL' }}</div><h2>{{ dialog === 'server' ? 'Cambiar servidor' : dialog === 'login' ? 'Iniciar sesión' : 'Crear cuenta' }}</h2><p>{{ dialog === 'server' ? 'La dirección se guarda solo en este dispositivo.' : dialog === 'login' ? 'Introduce tus datos para continuar.' : 'El administrador activará tu cuenta para que puedas comenzar.' }}</p></div><q-btn flat round dense icon="close" @click="dialog = ''" /></q-card-section><q-card-section><q-banner v-if="error" class="dialog-error" rounded>{{ error }}</q-banner>
      <q-form v-if="dialog === 'server'" class="form-stack" @submit="saveServer"><label>Dirección del servidor<q-input v-model="serverInput" outlined type="text" inputmode="url" placeholder="http://10.0.0.20:8080" autocomplete="url" autocapitalize="off" spellcheck="false" required /></label><q-btn type="submit" unelevated no-caps class="primary-button full-width" label="Probar y guardar" :loading="busy" /></q-form>
      <q-form v-if="dialog === 'login'" class="form-stack" @submit="signIn"><label>Correo electrónico<q-input v-model="login.email" outlined type="email" autocomplete="username" required /></label><label>Contraseña<q-input v-model="login.password" outlined type="password" autocomplete="current-password" required /></label><q-btn type="submit" unelevated no-caps class="primary-button full-width" label="Entrar" :loading="busy" /></q-form>
      <q-form v-else-if="dialog === 'register'" class="form-stack" @submit="register"><label>Nombre<q-input v-model="registration.name" outlined maxlength="255" autocomplete="name" required /></label><label>Correo electrónico<q-input v-model="registration.email" outlined type="email" maxlength="255" autocomplete="email" required /></label><label>Contraseña<q-input v-model="registration.password" outlined type="password" autocomplete="new-password" minlength="6" hint="Mínimo 6 caracteres: incluye mayúscula, minúscula, número y carácter especial. Sin límite máximo." required /></label><q-btn type="submit" unelevated no-caps class="primary-button full-width" label="Crear cuenta" :loading="busy" /></q-form>
    </q-card-section></q-card></q-dialog>
  </q-layout>
</template>

<style>
@import url('https://fonts.googleapis.com/css2?family=DM+Sans:wght@400;500;600;700&family=Manrope:wght@400;600;700;800&display=swap');
.server-setup-page{min-height:100vh;display:grid;place-items:center;padding:28px 18px;background:radial-gradient(circle at 15% 0%,#dff2fb 0,transparent 34%),#f2f7fb}.server-setup-card{width:min(100%,520px);padding:clamp(24px,6vw,44px);border:1px solid #dce9f4;border-radius:22px;box-shadow:0 20px 60px #12375b12}.server-setup-logo{display:block;width:78px;height:68px;object-fit:contain;margin:0 auto 22px}.server-setup-card h1{font-size:clamp(29px,7vw,39px);margin:13px 0 0}.server-setup-card .lead{margin:12px 0 26px}.server-setup-card .form-stack{gap:13px}.server-url-hint{font-size:12px;line-height:1.55;color:#61758a}.server-url-hint strong{color:#244767;overflow-wrap:anywhere}
@media (max-width: 600px) {
  .topbar .toolbar { height: auto; min-height: 60px; padding: 8px 14px 10px; gap: 8px; flex-wrap: wrap; }
  .toolbar .brand { font-size: 19px; }
  .toolbar-house:not(:empty) { flex: 0 1 120px; min-width: 0; }
  .toolbar .account-button { margin-left: auto; padding: 3px 5px; }
  .toolbar .account-button .q-avatar { width: 32px !important; height: 32px !important; }
}
.page-wrap.summary-page { padding-top: 20px; }.compact-heading { align-items: center; }.compact-heading h1 { margin: 0; font-size: 23px; letter-spacing: 0; color: #24354a; }
:root{font-family:'DM Sans',sans-serif;color:#252937;background:#f7f8fb}*{box-sizing:border-box}.app-shell{background:#f7f8fb}.topbar{background:#fff;color:#242838;border-bottom:1px solid #ebedf2;box-shadow:none}.toolbar{max-width:1440px;margin:auto;height:76px;padding:0 6%}.brand{display:flex;gap:5px;align-items:center;border:0;background:none;font:800 22px Manrope,sans-serif;color:#222737;cursor:pointer}.brand-mark{width:37px;height:37px;background:#5965de;color:white;border-radius:11px;display:grid;place-items:center;margin-right:5px}.accent{color:#6874e8}.toolbar-divider{width:1px;height:25px;background:#e9ebf0;margin:0 24px}.toolbar-caption,.card-kicker{font-size:10px;font-weight:700;letter-spacing:1.25px;color:#9aa0ae}.primary-button{background:#5965de;color:#fff;border-radius:9px;font-weight:700;padding:10px 18px}.account-button{gap:9px;border:1px solid #eceef3;border-radius:11px;padding:5px 9px}.avatar{background:#eaecff;color:#5965cf;font-size:13px;font-weight:700}.account-name{font-weight:700;margin-left:4px}.account-menu{border-radius:12px;box-shadow:0 14px 45px #26304a20}.menu-profile{display:flex;flex-direction:column;gap:3px;padding:18px}.menu-profile span{font-size:12px;color:#8b92a1}.page-wrap{padding:65px 6%}.content{max-width:1180px;margin:auto}.eyebrow{font-size:10px;font-weight:700;letter-spacing:1.4px;color:#6a75d8;display:flex;align-items:center;gap:8px}.eyebrow span{width:7px;height:7px;background:#7580eb;border-radius:50%}h1,h2,p{margin:0}h1{font:800 clamp(32px,4vw,46px)/1.18 Manrope,sans-serif;letter-spacing:-1.7px;margin-top:15px}.lead{font-size:15px;color:#8b91a0;margin-top:13px;line-height:1.6}.welcome-card{background:#fff;border:1px solid #e9ebf1;border-radius:16px;margin-top:45px;padding:40px;display:flex;gap:23px;box-shadow:0 8px 30px #30395108;max-width:760px}.welcome-icon{flex:none;width:56px;height:56px;border-radius:15px;background:#eff0ff;color:#6570db;display:grid;place-items:center}.welcome-card h2,.table-heading h2,.dialog-card h2{font:800 21px Manrope,sans-serif;letter-spacing:-.5px;margin-top:9px}.welcome-card p,.table-heading p,.dialog-card p{color:#8b92a1;line-height:1.7;font-size:14px;margin:9px 0 23px;max-width:480px}.footnote,.admin-note{display:flex;align-items:center;gap:8px;color:#a1a7b3;font-size:12px;margin-top:22px}.breadcrumb{display:flex;align-items:center;color:#9da3af;font-size:12px;gap:4px;margin-bottom:36px}.breadcrumb button{border:0;background:none;padding:0;color:#777f90;cursor:pointer}.section-heading{display:flex;align-items:end;justify-content:space-between;gap:20px}.heading-actions{display:flex;gap:10px}.secondary-button{color:#555f82;border-radius:9px;font-weight:700;padding:10px 18px}.stats-row{display:flex;gap:16px;margin-top:35px}.stat-card{background:white;border:1px solid #eaecf2;border-radius:13px;padding:20px;display:flex;align-items:center;gap:14px;min-width:210px;flex:1;max-width:290px}.stat-card>.q-icon{background:#f0f1ff;color:#6470dc;padding:11px;border-radius:10px;font-size:23px}.stat-card div{display:flex;flex-direction:column;gap:5px}.stat-card span{font-size:10px;letter-spacing:.8px;color:#9aa1af;font-weight:700}.stat-card strong{font:800 23px Manrope}.table-card{background:#fff;border:1px solid #e9ebf1;border-radius:15px;margin-top:24px;overflow:hidden}.table-heading{padding:25px 27px;display:flex;justify-content:space-between;align-items:center}.table-heading h2{font-size:16px;margin:0}.table-heading p{font-size:12px;margin:5px 0 0}.count-badge{background:#f2f3ff;color:#6973cf;padding:7px 10px;border-radius:6px}.table-scroll{overflow:auto}table{width:100%;border-collapse:collapse;text-align:left}th{background:#fafbfc;color:#a3a9b5;font-size:10px;letter-spacing:1px;padding:13px 27px}td{border-top:1px solid #f0f1f5;padding:16px 27px;font-size:13px}.person-cell{display:flex;align-items:center;gap:12px;min-width:230px}.person-cell div{display:flex;flex-direction:column;gap:4px}.person-cell span{color:#a0a6b2;font-size:12px}.role-select{width:180px}.role-select .q-field__control{height:38px;border-radius:8px}.access-label{white-space:nowrap;color:#6c7484}.access-label i{display:inline-block;width:7px;height:7px;border-radius:50%;background:#4fc59b;margin-right:6px}.empty{text-align:center;color:#a0a6b2;padding:35px}.admin-note strong{color:#7e8798}.dialog-card{width:440px;max-width:95vw;border-radius:16px;padding:12px}.dialog-header{display:flex;justify-content:space-between}.dialog-card h2{font-size:24px}.dialog-card p{margin-bottom:0}.form-stack{display:flex;flex-direction:column;gap:18px}.form-stack label{font-size:12px;font-weight:700;color:#555d6d}.form-stack .q-field{margin-top:7px;font-weight:400}.form-stack .q-field__control{border-radius:9px}.message{margin-bottom:24px}.error-message,.dialog-error{background:#fff0f0;color:#a53535}.success-message{background:#eaf9f1;color:#287954}.dialog-error{margin-bottom:16px;font-size:13px}@media(max-width:650px){.page-wrap{padding:42px 5%}.toolbar{padding:0 5%}.welcome-card{padding:25px;flex-direction:column;margin-top:30px}.section-heading{align-items:start;flex-direction:column}.heading-actions{width:100%;flex-wrap:wrap}.stats-row{gap:10px}.stat-card{min-width:0;padding:14px}.stat-card>.q-icon{font-size:18px;padding:8px}.stat-card span{font-size:9px}.table-heading{padding:20px}.admin-note{align-items:start}}
.toolbar{max-width:none;margin:0;padding-left:12px;padding-right:16px}.brand-logo{display:block;width:70px;height:64px;object-fit:contain}.app-shell{background:#f2f7fb}.topbar{border-bottom-color:#d9e9f4}.primary-button{background:#0756a3}.accent{color:#007ebd}.avatar{background:#e4f4fc;color:#07529b}.brand:focus-visible{outline:2px solid #007ebd;outline-offset:3px}@media(max-width:600px){.topbar .toolbar{padding-left:8px;padding-right:8px}.brand-logo{width:54px;height:48px}}
</style>

<style>
.side-nav{background:#fff;color:#274763;border-right:1px solid #dbeaf3}.side-intro{padding:28px 24px 15px;display:flex;flex-direction:column;gap:4px}.side-intro span{font-size:12px;color:#55758d}.side-intro strong{font-size:15px;color:#073568}.side-nav .q-list{padding:10px 12px}.side-nav .nav-group-header{border-radius:9px;min-height:46px;font-size:14px;font-weight:700;color:#234563}.side-nav .nav-group-header .q-item__section--avatar{min-width:38px;color:#497596}.nav-item{border-radius:9px;margin:3px 0;min-height:43px;font-size:13px;font-weight:600}.nav-item .q-item__section--avatar{min-width:38px;color:#497596}.nav-child{margin-left:10px}.nav-active{background:#e6f5fc;color:#07539c}.nav-active .q-item__section--avatar{color:#007fac}.toolbar{gap:12px}.app-footer{border-top:1px solid #dce8f1;background:#fff;padding:16px 6%;color:#58788f;font-size:12px}.app-footer-content{max-width:1180px;margin:0 auto;display:flex;align-items:center;justify-content:flex-end;gap:8px;text-align:right}
.app-shell{background:#f2f7fb}.topbar{border-bottom-color:#d9e9f4}.primary-button{background:#0756a3}.accent{color:#007ebd}.avatar{background:#e4f4fc;color:#07529b}
</style>

<style>
/* Visual inspirado en el panel financiero de referencia. */
.topbar .toolbar { position: relative; }
.navbar-module-heading { min-width: 0; width: min(260px, 19vw); }
.navbar-module-heading h1 { margin: 0; color: #24354a; font-size: 16px; font-weight: 700; line-height: 1.25; letter-spacing: 0; }
.navbar-module-heading p { margin: 3px 0 0; color: #6b7b8c; font-size: 11px; line-height: 1.3; }
@media (min-width: 1201px) and (max-width: 1500px) { .navbar-module-heading { width: 150px; } .navbar-module-heading p { display: none; } }
@media (max-width: 600px) { .navbar-module-heading { flex: 1 1 110px; width: auto; } .navbar-module-heading h1 { font-size: 13px; } .navbar-module-heading p { display: none; } }
.navbar-module-heading .bank-navbar-heading p { display: block; }
@media (max-width: 600px) { .navbar-module-heading .bank-navbar-heading p { display: none; } }
.dashboard-page { padding-left: clamp(16px, 2.2vw, 32px); padding-right: clamp(16px, 2.2vw, 32px); }
.dashboard-page .content { max-width: none; }
.top-navigation { position: absolute; left: 50%; transform: translateX(-50%); display: flex; align-items: center; justify-content: center; gap: 2px; white-space: nowrap; padding: 5px; background: #fff; border: 1px solid #e5edf4; border-radius: 999px; box-shadow: 0 2px 12px rgba(20, 56, 88, .04); }
.top-navigation .q-btn { border-radius: 22px; font-size: 12px; padding: 6px 8px; color: #53697b; }
.top-navigation .q-icon { font-size: 18px; }
.top-navigation .top-nav-active, .mobile-quick-nav .top-nav-active { background: #e2f1fb; color: #0756a3; }
.mobile-menu, .mobile-quick-nav { display: none; }
@media (max-width: 1200px) { .top-navigation .q-btn { font-size: 11px; padding: 6px; } }
@media (max-width: 1200px) { .top-navigation { display: none; } .mobile-menu { display: inline-flex; } .mobile-quick-nav { display: flex; position: fixed; z-index: 2000; bottom: 0; left: 0; right: 0; justify-content: space-around; padding: 5px 8px max(5px, env(safe-area-inset-bottom)); background: white; border-top: 1px solid #dce9f4; } .mobile-quick-nav .q-btn { flex: 1; min-width: 0; border-radius: 18px; font-size: 11px; } .summary-page { padding-bottom: 85px !important; } }
@media (max-width: 420px) { .mobile-quick-nav .q-btn { padding: 5px 2px; } .mobile-quick-nav .q-btn__content { flex-direction: column; gap: 2px; line-height: 1.2; } .mobile-quick-nav .q-icon { font-size: 20px; } }
.app-shell { background: #f2f7fb; }
.topbar { background: #f2f7fb; color: #082957; border-bottom: 0; }
.side-nav { background: #061f49; color: #e3effb; border-right: 1px solid #174375; }
.side-intro strong { color: #fff; }
.side-intro span { color: #afc8df; }
.side-nav .nav-group-header, .side-nav .nav-item { color: #e3effb; }
.side-nav .nav-group-header .q-item__section--avatar, .side-nav .nav-item .q-item__section--avatar { color: #a9cce6; }
.side-nav .nav-active { background: #bfeefa; color: #062b57; }
.side-nav .nav-active .q-item__section--avatar { color: #0756a3; }
.primary-button { background: #0756a3; color: #fff; }
.avatar { background: #e2f4fc; color: #0756a3; }
.app-footer { background: #f8fbfd; border-color: #dce9f4; color: #516e88; }
.app-shell .q-field--outlined .q-field__control { border-radius: 10px; }
.app-shell .q-btn:not(.q-btn--round) { border-radius: 10px; }
.top-navigation .q-btn, .mobile-quick-nav .q-btn { border-radius: 22px !important; }
.app-shell .q-card { border-color: #e4ebf1; }
.content :is(.metric-card, .plan-stats article, .panel, .dcc-panel, .activity-card, .accounts-card, .obligations, .loan-card, .financings .item, .financings .totals > div, .category-grid .category, .table-card, .profile-card, .members-card, .currency-card, .estimate-card, .invite-card, .balance-card, .budgets, .houses-directory) {
  transition: transform .22s ease, box-shadow .22s ease, border-color .22s ease;
}
@media (hover: hover) and (prefers-reduced-motion: no-preference) {
  .content :is(.metric-card, .plan-stats article, .panel, .dcc-panel, .activity-card, .accounts-card, .obligations, .loan-card, .financings .item, .financings .totals > div, .category-grid .category, .table-card, .profile-card, .members-card, .currency-card, .estimate-card, .invite-card, .balance-card, .budgets, .houses-directory):hover {
    transform: translateY(-2px);
    border-color: #bdd9ed;
    box-shadow: 0 9px 24px rgba(15, 62, 105, .09);
  }
}
@media (prefers-reduced-motion: reduce) {
  .content :is(.metric-card, .plan-stats article, .panel, .dcc-panel, .activity-card, .accounts-card, .obligations, .loan-card, .financings .item, .financings .totals > div, .category-grid .category, .table-card, .profile-card, .members-card, .currency-card, .estimate-card, .invite-card, .balance-card, .budgets, .houses-directory) { transition: none; }
}
.side-nav .nav-item, .side-nav .nav-group-header { transition: background-color .2s ease, color .2s ease; }
.side-nav .nav-item:not(.nav-active):hover { background: #163b66; }
.app-shell .q-btn { transition: box-shadow .2s ease, background-color .2s ease, transform .2s ease; }
@media (hover: hover) { .app-shell .q-btn:not(.disabled):hover { transform: translateY(-1px); } }
@media (prefers-reduced-motion: reduce) {
  .side-nav .nav-item, .side-nav .nav-group-header, .app-shell .q-btn { transition: none; }
  .app-shell .q-btn:not(.disabled):hover { transform: none; }
}
.q-btn:focus-visible, button:focus-visible { outline: 2px solid #008ac7; outline-offset: 2px; }
@media (max-width: 650px) {
  .side-nav { max-width: 88vw; }
  .topbar .toolbar { min-height: 56px; gap: 6px; }
}

</style>
