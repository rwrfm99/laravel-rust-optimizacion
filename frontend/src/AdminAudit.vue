<script setup>
import { computed, onMounted, ref } from 'vue'
const props = defineProps({ api: { type: Function, required: true } })
const events = ref([]), loading = ref(true), error = ref(''), method = ref(''), query = ref(''), page = ref(1)
const action = e => e.action || ({ POST: 'Enviar', PUT: 'Actualizar', PATCH: 'Actualizar', DELETE: 'Eliminar' }[e.method] || e.method || 'Sin identificar')
const userName = e => e.user_name || (e.user_id != null ? `Usuario #${e.user_id}` : 'Sin identificar')
const modules = { transactions: 'Movimientos', budgets: 'Presupuestos', loans: 'Préstamos', debts: 'Deudas', financings: 'Financiamientos', banking: 'Bancos', houses: 'Casas', invitations: 'Invitaciones', users: 'Usuarios y roles', backups: 'Salvas y restauración', categories: 'Nomencladores', elements: 'Nomencladores', countries: 'Nomencladores', currencies: 'Nomencladores', 'plan-lines': 'Plan financiero' }
const pageName = e => e.page || (e.route || '').split('/').reverse().map(segment => modules[segment]).find(Boolean) || e.route || 'Sin identificar'
const fieldLabels = { kind: 'tipo', category: 'categoría', element_key: 'elemento', amount_cents: 'importe', occurred_on: 'fecha', month: 'mes', limit_cents: 'límite' }
const change = e => {
  if (e.status >= 400) return `Operación fallida (HTTP ${e.status})`
  const fields = (e.submitted_fields || '').split(',').map(field => fieldLabels[field.trim()]).filter(Boolean)
  return fields.length ? `Campos enviados: ${fields.join(', ')}` : 'Detalle no registrado'
}
const filtered = computed(() => events.value.filter(e => (!method.value || e.method === method.value) && (!query.value || `${pageName(e)} ${userName(e)} ${action(e)} ${change(e)} ${e.status ?? ''}`.toLowerCase().includes(String(query.value).trim().toLowerCase()))))
const pages = computed(() => Math.max(1, Math.ceil(filtered.value.length / 20)))
const visible = computed(() => filtered.value.slice((Math.min(page.value, pages.value) - 1) * 20, Math.min(page.value, pages.value) * 20))
async function load() { loading.value = true; error.value = ''; try { const data = await props.api('/admin/audit-events'); events.value = data.events || []; page.value = 1 } catch (e) { error.value = e.message || 'No se pudo cargar la auditoría.' } finally { loading.value = false } }
function formatDate(value) { if (!value) return '—'; const date = new Date(value); return Number.isNaN(date.getTime()) ? value : date.toLocaleString('es-ES') }
onMounted(load)
</script>
<template>
  <section class="audit" aria-labelledby="audit-title">
    <teleport to="#module-heading-target"><div><h1 id="audit-title">Auditoría</h1><p>Actividad registrada de la aplicación.</p></div></teleport>
    <article class="audit-card">
      <header><div><h2>Registro de actividad</h2><p>Últimos 500 intentos de operaciones autenticadas. Los campos enviados no indican necesariamente que sus valores hayan cambiado. No incluye consultas, inicios de sesión ni SMS de dispositivos.</p></div><q-btn flat no-caps color="primary" icon="refresh" label="Actualizar" :disable="loading" @click="load" /></header>
      <div class="filters"><q-input v-model="query" outlined dense clearable label="Buscar usuario, acción, página o cambio" @update:model-value="page = 1" /><q-select v-model="method" outlined dense emit-value map-options :options="[{label:'Todas las acciones',value:''},{label:'Enviar',value:'POST'},{label:'Actualizar',value:'PUT'},{label:'Actualizar parcialmente',value:'PATCH'},{label:'Eliminar',value:'DELETE'}]" label="Acción" @update:model-value="page = 1" /></div>
      <p v-if="loading" role="status">Cargando auditoría…</p><div v-else-if="error" role="alert"><p>{{ error }}</p><q-btn flat no-caps color="primary" label="Reintentar" @click="load" /></div><p v-else-if="!visible.length">No hay registros que coincidan con los filtros.</p>
      <div v-else class="table-wrap"><table><thead><tr><th scope="col">Fecha y hora</th><th scope="col">Usuario</th><th scope="col">Acción</th><th scope="col">Página</th><th scope="col">Cambio</th></tr></thead><tbody><tr v-for="event in visible" :key="event.id"><td data-label="Fecha y hora">{{ formatDate(event.created_at) }}</td><td data-label="Usuario">{{ userName(event) }}</td><td data-label="Acción">{{ action(event) }} <span v-if="event.status >= 400">(fallida: {{ event.status }})</span></td><td data-label="Página">{{ pageName(event) }}</td><td data-label="Cambio">{{ change(event) }}</td></tr></tbody></table></div>
      <div v-if="pages > 1" class="pagination"><q-btn flat dense icon="chevron_left" aria-label="Página anterior" :disable="page <= 1" @click="page--" /><span>Página {{ Math.min(page, pages) }} de {{ pages }}</span><q-btn flat dense icon="chevron_right" aria-label="Página siguiente" :disable="page >= pages" @click="page++" /></div>
    </article>
  </section>
</template>
<style scoped>
.audit-card{background:#fff;border:1px solid #e4ebf1;border-radius:16px;padding:22px;box-shadow:0 2px 12px #1735540a}.audit-card header{display:flex;justify-content:space-between;gap:12px}.audit h2{margin:0;font-size:18px;color:#24354a}.audit p{color:#63768b;font-size:13px}.filters{display:grid;grid-template-columns:minmax(0,1fr) 200px;gap:12px;margin:18px 0}.table-wrap{overflow:auto}table{width:100%;border-collapse:collapse;font-size:13px}th,td{padding:12px;text-align:left;border-bottom:1px solid #edf2f6;overflow-wrap:anywhere}th{color:#63768b}.pagination{display:flex;align-items:center;justify-content:flex-end;gap:8px;margin-top:12px;color:#63768b;font-size:13px}@media(max-width:650px){.audit-card{padding:16px}.filters{grid-template-columns:1fr}.table-wrap table,.table-wrap tbody,.table-wrap tr,.table-wrap td{display:block}.table-wrap thead{display:none}.table-wrap tr{border-bottom:1px solid #e4ebf1;padding:8px 0}.table-wrap td{display:flex;justify-content:space-between;gap:12px;border:0;padding:5px 0}.table-wrap td:before{content:attr(data-label);color:#63768b;flex:none}}
</style>
