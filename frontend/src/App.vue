<script setup>
import { computed, onMounted, reactive, ref } from 'vue'
import Finance from './Finance.vue'
import Nomenclators from './Nomenclators.vue'
import HouseAccess from './HouseAccess.vue'
import Banking from './Banking.vue'
import logo from './sp-system-logo.png'
import { useQuasar } from 'quasar'
import { Capacitor } from '@capacitor/core'
import { disconnectBankingSms, isBankingSmsAvailable } from './services/banking-sms.js'

// La web usa el mismo origen para compartir las cookies de sesión y CSRF.
// La URL absoluta se reserva para la app nativa, que no comparte el origen web.
const API_BASE = Capacitor.isNativePlatform() ? (import.meta.env.VITE_API_BASE_URL || '') : ''

const user = ref(null), page = ref('inicio'), loading = ref(true), busy = ref(false)
const csrfToken = ref('')
const dialog = ref(''), error = ref(''), notice = ref(''), users = ref([]), roles = ref([])
const login = reactive({ email: '', password: '' })
const form = reactive({ name: '', email: '', password: '', role: 'usuario' })
const roleName = ref('')
const drawer = ref(false)
const $q = useQuasar()
const financePages = ['inicio', 'movimientos', 'presupuestos', 'prestamos', 'deudas', 'financiamientos', 'casas']
const navigation = [
  { key: 'inicio', label: 'Resumen', icon: 'dashboard' },
  { key: 'movimientos', label: 'Movimientos', icon: 'receipt_long' },
  { key: 'presupuestos', label: 'Presupuestos', icon: 'account_balance_wallet' },
  { key: 'prestamos', label: 'Préstamos realizados', icon: 'handshake' },
  { key: 'deudas', label: 'Deudas', icon: 'credit_card' },
  { key: 'financiamientos', label: 'Financiamientos', icon: 'payments' },
  { key: 'bancos', label: 'Bancos', icon: 'account_balance' },
  { key: 'casas', label: 'Casas', icon: 'home_work' },
  { key: 'nomencladores', label: 'Nomencladores', icon: 'category', admin: true },
  { key: 'admin', label: 'Usuarios y roles', icon: 'manage_accounts', admin: true }
]
const isAdmin = computed(() => user.value?.role === 'admin')
const initials = computed(() => (user.value?.name || 'U').split(' ').slice(0, 2).map(x => x[0]).join('').toUpperCase())

async function api(path, options = {}) {
  const cookie = document.cookie.split('; ').find(x => x.startsWith('XSRF-TOKEN='))
  const csrfHeader = csrfToken.value
    ? { 'X-CSRF-TOKEN': csrfToken.value }
    : { 'X-XSRF-TOKEN': cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '' }
  const response = await fetch(`${API_BASE}/api${path}`, { credentials: API_BASE ? 'include' : 'same-origin', ...options, headers: { Accept: 'application/json', 'Content-Type': 'application/json', ...csrfHeader, ...options.headers } })
  const isJson = response.headers.get('content-type')?.toLowerCase().includes('application/json')
  const data = isJson ? await response.json().catch(() => null) : null
  if (!response.ok || !data) throw new Error((data?.errors && Object.values(data.errors).flat().join(' ')) || data?.message || 'No se pudo conectar con la API. Comprueba la URL del servidor y vuelve a intentarlo.')
  if (data.csrf_token) csrfToken.value = data.csrf_token
  return data
}
async function run(action) {
  busy.value = true; error.value = ''; notice.value = ''
  try { await action() } catch (e) { error.value = e.message } finally { busy.value = false }
}
function openDialog(name) { error.value = ''; dialog.value = name }
async function refresh() {
  const [u, r] = await Promise.all([api('/users'), api('/roles')])
  users.value = u.users; roles.value = r.roles
}
async function admin() { page.value = 'admin'; await run(refresh) }
function navigate(target) { if (target === 'admin') void admin(); else page.value = target; if ($q.screen.lt.md) drawer.value = false }
async function signIn() { await run(async () => {
  const result = await api('/session', { method: 'POST', body: JSON.stringify(login) })
  // Evita mostrar éxito cuando el WebView responde con su página local en vez
  // de la API o cuando el backend no devuelve una sesión autenticada.
  const authenticatedUser = result.user ?? (await api('/session')).user
  if (!authenticatedUser?.id) throw new Error('La sesión no quedó activa. Comprueba la conexión con el servidor e inténtalo de nuevo.')
  user.value = authenticatedUser
  page.value = 'inicio'
  login.password = ''; dialog.value = ''; notice.value = 'Sesión iniciada correctamente.'
}) }
async function signOut() { await run(async () => {
  // Al cerrar sesión se detiene la captura y se limpian los pendientes locales
  // del plugin bancario; la revocación de dispositivos queda en Bancos.
  if (isBankingSmsAvailable()) await disconnectBankingSms().catch(() => {})
  await api('/session', { method: 'DELETE' }); user.value = null; users.value = []; roles.value = []; page.value = 'inicio'; notice.value = 'Sesión cerrada.'
}) }
async function createUser() { await run(async () => {
  await api('/users', { method: 'POST', body: JSON.stringify(form) }); Object.assign(form, { name: '', email: '', password: '', role: 'usuario' }); dialog.value = ''; await refresh(); notice.value = 'Usuario creado correctamente.'
}) }
async function createRole() { await run(async () => {
  await api('/roles', { method: 'POST', body: JSON.stringify({ name: roleName.value }) }); roleName.value = ''; dialog.value = ''; await refresh(); notice.value = 'Rol creado correctamente.'
}) }
async function changeRole(row, role) { if (role === row.role) return; await run(async () => {
  await api(`/users/${row.id}/role`, { method: 'PUT', body: JSON.stringify({ role }) }); await refresh(); notice.value = 'Rol actualizado correctamente.'
}) }
onMounted(async () => { await run(async () => { user.value = (await api('/session')).user }); loading.value = false })
</script>

<template>
  <q-layout view="hHh LpR fFf" class="app-shell">
    <q-header class="topbar">
      <q-toolbar class="toolbar">
        <q-btn v-if="user" flat round dense icon="menu" aria-label="Abrir o cerrar menú" @click="drawer = !drawer" />
        <button class="brand" @click="navigate('inicio')" aria-label="Ir al inicio">
          <img :src="logo" alt="SP System" class="brand-logo" />
        </button>

        <q-space />

        <div v-if="user" id="house-selector-target" class="toolbar-house"></div>

        <q-btn v-if="!user" unelevated no-caps class="primary-button" icon="login" label="Iniciar sesión" :disable="loading" @click="openDialog('login')" />
        <q-btn v-else flat no-caps class="account-button" aria-label="Menú de usuario">
          <q-avatar size="34px" class="avatar">{{ initials }}</q-avatar>
          <q-icon name="expand_more" size="18px" />
          <q-menu anchor="bottom right" self="top right" class="account-menu">
            <div class="menu-profile"><strong>{{ user.name }}</strong><span>{{ user.email }}</span></div>
            <q-separator />
            <q-list padding style="min-width:200px">
              <q-item clickable v-close-popup @click="navigate('inicio')"><q-item-section avatar><q-icon name="home" /></q-item-section><q-item-section>Inicio</q-item-section></q-item>
              <q-item v-if="isAdmin" clickable v-close-popup @click="admin"><q-item-section avatar><q-icon name="manage_accounts" /></q-item-section><q-item-section>Administrar usuarios</q-item-section></q-item>
              <q-separator spaced />
              <q-item clickable v-close-popup @click="signOut"><q-item-section avatar><q-icon name="logout" /></q-item-section><q-item-section>Cerrar sesión</q-item-section></q-item>
            </q-list>
          </q-menu>
        </q-btn>
      </q-toolbar>

    </q-header>

    <q-drawer v-if="user" v-model="drawer" show-if-above :breakpoint="900" :width="240" bordered class="side-nav">
      <div class="side-intro"><span>Tu espacio</span><strong>Finanzas del hogar</strong></div>
      <nav aria-label="Módulos"><q-list padding>
        <template v-for="item in navigation" :key="item.key">
          <q-item v-if="!item.admin || isAdmin" clickable :active="page === item.key" active-class="nav-active"
            class="nav-item" :aria-current="page === item.key ? 'page' : undefined" @click="navigate(item.key)">
            <q-item-section avatar><q-icon :name="item.icon" /></q-item-section><q-item-section>{{ item.label }}</q-item-section>
          </q-item>
        </template>
      </q-list></nav>
      <div class="side-footer"><q-icon name="lock_outline" size="17px" /> Acceso por casa</div>
    </q-drawer>
    <q-page-container><q-page class="page-wrap" :class="{ 'summary-page': user }"><div class="content">
      <q-banner v-if="error && !dialog" class="message error-message" rounded><template #avatar><q-icon name="error_outline" /></template>{{ error }}<template #action><q-btn flat round icon="close" @click="error = ''" /></template></q-banner>
      <q-banner v-if="notice" class="message success-message" rounded><template #avatar><q-icon name="check_circle_outline" /></template>{{ notice }}<template #action><q-btn flat round icon="close" @click="notice = ''" /></template></q-banner>
      <Finance v-if="user" v-show="financePages.includes(page)" :api="api" :is-admin="isAdmin" :user-id="user.id" :section="page" @show-debts="navigate('deudas')" @show-loans="navigate('prestamos')" @show-financings="navigate('financiamientos')" />
      <Nomenclators v-if="user && isAdmin && page === 'nomencladores'" :api="api" />
      <Banking v-if="user && page === 'bancos'" :api="api" />
      <template v-if="!user"><div class="eyebrow"><span></span> TU ESPACIO DE TRABAJO</div><h1>Todo comienza aquí<span class="accent">.</span></h1><p class="lead">Un lugar sencillo para organizar el acceso a tu aplicación.</p>
        <div class="welcome-card"><div class="welcome-icon"><q-icon name="waving_hand" size="28px" /></div><div><div class="card-kicker">BIENVENIDO</div><h2>{{ user ? `Hola, ${user.name}` : 'Bienvenido a tu panel' }}</h2><p>{{ user ? 'Tu sesión está activa. Usa el menú de usuario para acceder a las opciones disponibles.' : 'Inicia sesión para acceder a tu espacio de trabajo y a las herramientas disponibles.' }}</p>
          <q-btn v-if="!user" unelevated no-caps class="primary-button" label="Iniciar sesión" icon-right="arrow_forward" @click="openDialog('login')" /><q-btn v-else-if="isAdmin" unelevated no-caps class="primary-button" label="Administrar usuarios" icon-right="arrow_forward" @click="admin" />
        </div></div><div class="footnote"><q-icon name="lock_outline" size="17px" /> Acceso protegido para tu equipo</div>
      </template>
      <template v-else-if="isAdmin && page === 'admin'"><div class="section-heading compact-heading"><h1>Usuarios y roles</h1><div class="heading-actions"><q-btn outline no-caps class="secondary-button" icon="add" label="Crear rol" @click="openDialog('role')" /><q-btn unelevated no-caps class="primary-button" icon="add" label="Crear usuario" @click="openDialog('user')" /></div></div>
        <div class="stats-row"><div class="stat-card"><q-icon name="group" /><div><span>USUARIOS</span><strong>{{ users.length }}</strong></div></div><div class="stat-card"><q-icon name="badge" /><div><span>ROLES DISPONIBLES</span><strong>{{ roles.length }}</strong></div></div></div>
        <div class="table-card"><div class="table-heading"><div><h2>Usuarios del equipo</h2><p>Consulta y actualiza los roles asignados.</p></div><q-badge class="count-badge">{{ users.length }} usuarios</q-badge></div><div class="table-scroll"><table><thead><tr><th>USUARIO</th><th>ROL ASIGNADO</th><th>ACCESO</th></tr></thead><tbody><tr v-for="row in users" :key="row.id"><td><div class="person-cell"><q-avatar size="38px" class="avatar">{{ row.name.charAt(0).toUpperCase() }}</q-avatar><div><strong>{{ row.name }}</strong><span>{{ row.email }}</span></div></div></td><td><q-select outlined dense :model-value="row.role" :options="roles.map(role => role.name)" :disable="busy || row.id === user.id" class="role-select" @update:model-value="changeRole(row, $event)" /></td><td><span class="access-label"><i></i> {{ row.role === 'admin' ? 'Administrador' : 'Usuario' }}</span></td></tr><tr v-if="!users.length"><td colspan="3" class="empty">No hay usuarios para mostrar.</td></tr></tbody></table></div></div>
        <HouseAccess :api="api" :users="users" />
        <p class="admin-note"><q-icon name="info_outline" size="18px" /> El rol <strong>admin</strong> permite administrar usuarios y roles. Los demás roles identifican a los usuarios.</p>
      </template>
    </div></q-page></q-page-container>

    <q-dialog :model-value="!!dialog" @update:model-value="v => { if (!v) dialog = '' }"><q-card class="dialog-card"><q-card-section class="dialog-header"><div><div class="card-kicker">{{ dialog === 'login' ? 'BIENVENIDO DE NUEVO' : 'EQUIPO' }}</div><h2>{{ dialog === 'login' ? 'Iniciar sesión' : dialog === 'user' ? 'Crear usuario' : 'Crear rol' }}</h2><p>{{ dialog === 'login' ? 'Introduce tus datos para continuar.' : dialog === 'user' ? 'Completa los datos de la nueva cuenta.' : 'Los nuevos roles identifican usuarios; solo admin administra el equipo.' }}</p></div><q-btn flat round dense icon="close" @click="dialog = ''" /></q-card-section><q-card-section><q-banner v-if="error" class="dialog-error" rounded>{{ error }}</q-banner>
      <q-form v-if="dialog === 'login'" class="form-stack" @submit="signIn"><label>Correo electrónico<q-input v-model="login.email" outlined type="email" autocomplete="username" required /></label><label>Contraseña<q-input v-model="login.password" outlined type="password" autocomplete="current-password" required /></label><q-btn type="submit" unelevated no-caps class="primary-button full-width" label="Entrar" :loading="busy" /></q-form>
      <q-form v-else-if="dialog === 'user'" class="form-stack" @submit="createUser"><label>Nombre<q-input v-model="form.name" outlined maxlength="255" required /></label><label>Correo electrónico<q-input v-model="form.email" outlined type="email" maxlength="255" required /></label><label>Contraseña<q-input v-model="form.password" outlined type="password" autocomplete="new-password" required /></label><label>Rol<q-select v-model="form.role" outlined :options="roles.map(role => role.name)" /></label><q-btn type="submit" unelevated no-caps class="primary-button full-width" label="Crear usuario" :loading="busy" /></q-form>
      <q-form v-else class="form-stack" @submit="createRole"><label>Nombre del rol<q-input v-model="roleName" outlined maxlength="50" required /></label><q-btn type="submit" unelevated no-caps class="primary-button full-width" label="Crear rol" :loading="busy" /></q-form>
    </q-card-section></q-card></q-dialog>
  </q-layout>
</template>

<style>
@import url('https://fonts.googleapis.com/css2?family=DM+Sans:wght@400;500;600;700&family=Manrope:wght@400;600;700;800&display=swap');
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
.side-nav{background:#fff;color:#274763;border-right:1px solid #dbeaf3}.side-intro{padding:28px 24px 15px;display:flex;flex-direction:column;gap:4px}.side-intro span{font-size:12px;color:#55758d}.side-intro strong{font-size:15px;color:#073568}.side-nav .q-list{padding:10px 12px}.nav-item{border-radius:9px;margin:3px 0;min-height:46px;font-size:14px;font-weight:600}.nav-item .q-item__section--avatar{min-width:38px;color:#497596}.nav-active{background:#e6f5fc;color:#07539c}.nav-active .q-item__section--avatar{color:#007fac}.side-footer{margin:24px;display:flex;align-items:center;gap:8px;color:#58788f;font-size:12px}.toolbar{gap:12px}
.app-shell{background:#f2f7fb}.topbar{border-bottom-color:#d9e9f4}.primary-button{background:#0756a3}.accent{color:#007ebd}.avatar{background:#e4f4fc;color:#07529b}
</style>
