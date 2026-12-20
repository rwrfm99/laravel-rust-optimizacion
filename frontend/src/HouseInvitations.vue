<script setup>
import { dismissNotice } from './dismissNotice.js'
import { onMounted, ref } from 'vue'
import ModuleHelp from './ModuleHelp.vue'

const props = defineProps({ api: { type: Function, required: true } })
const emit = defineEmits(['accepted'])
const invitations = ref([])
const loading = ref(true)
const busyId = ref(null)
const error = ref('')
const notice = ref('')

async function load() {
  invitations.value = (await props.api('/invitations')).invitations || []
}

async function respond(invitation, action) {
  busyId.value = invitation.id
  error.value = ''
  notice.value = ''
  try {
    await props.api(`/invitations/${invitation.id}/${action}`, { method: 'POST' })
    await load()
    if (action === 'accept') {
      emit('accepted')
      notice.value = `Ya tienes acceso a «${invitation.house_name}» y sus módulos.`
    } else {
      notice.value = 'Invitación rechazada.'
    }
  } catch (e) {
    error.value = e.message
  } finally {
    busyId.value = null
  }
}

onMounted(async () => {
  try { await load() } catch (e) { error.value = e.message } finally { loading.value = false }
})
dismissNotice(notice)
</script>

<template>
  <section class="invitations-page">
    <teleport to="#module-heading-target">
      <div><h1>Invitaciones</h1><p>Revisa las casas a las que te han invitado.</p></div>
    </teleport>
    <ModuleHelp module="invitaciones" />
    <q-banner v-if="error" class="invite-error" role="alert" rounded>{{ error }}</q-banner>
    <q-banner v-if="notice" class="invite-success" role="status" rounded>{{ notice }}</q-banner>
    <div v-if="loading" class="empty" role="status">Cargando invitaciones…</div>
    <div v-else-if="!invitations.length" class="empty-card"><q-icon name="mark_email_read" size="34px"/><strong>No tienes invitaciones pendientes</strong><span>Cuando alguien comparta una casa contigo, aparecerá aquí.</span></div>
    <div v-else class="invite-list">
      <article v-for="invitation in invitations" :key="invitation.id" class="invite-card">
        <div class="house-icon"><q-icon name="home_work" size="23px" /></div>
        <div class="invite-copy"><strong>{{ invitation.house_name }}</strong><span>{{ invitation.inviter_name }} te invitó a colaborar en esta casa.</span><small>Vence {{ new Date(invitation.expires_at).toLocaleDateString('es-ES') }}</small></div>
        <div class="invite-actions"><q-btn flat no-caps label="Rechazar" :disable="busyId === invitation.id" @click="respond(invitation, 'decline')"/><q-btn unelevated no-caps color="primary" label="Aceptar" :loading="busyId === invitation.id" @click="respond(invitation, 'accept')"/></div>
      </article>
    </div>
  </section>
</template>

<style scoped>
.invitations-page{max-width:850px;margin:0 auto}.page-title{display:flex;align-items:center;gap:16px}.title-icon,.house-icon{width:52px;height:52px;border-radius:14px;background:#e5f4fc;color:#0875ac;display:grid;place-items:center;flex:none}.eyebrow{font-size:10px;letter-spacing:1.3px;color:#2782ad;font-weight:800}.page-title h1{font-size:27px;letter-spacing:-.5px;margin:4px 0}.page-title p{margin:0;color:#718095;font-size:14px}.invite-list{display:grid;gap:13px;margin-top:28px}.invite-card{display:flex;align-items:center;gap:15px;padding:18px;background:white;border:1px solid #dce8f1;border-radius:14px}.invite-copy{display:flex;flex-direction:column;gap:4px;flex:1;min-width:0}.invite-copy strong{font-size:15px;color:#1f3b55}.invite-copy span,.invite-copy small{font-size:13px;color:#687b8e}.invite-copy small{font-size:11px}.invite-actions{display:flex;gap:5px;align-items:center}.empty-card{display:flex;flex-direction:column;align-items:center;gap:10px;padding:45px 25px;margin-top:28px;background:white;border:1px solid #dce8f1;border-radius:14px;color:#5a7690;text-align:center}.empty-card strong{color:#264763}.empty-card span{font-size:13px;color:#78899a}.empty{padding:35px;color:#687b8e}.invite-error,.invite-success{margin-top:20px;background:#fff0f0;color:#a53535}.invite-success{background:#eaf9f1;color:#287954}@media(max-width:650px){.invite-card{align-items:start;flex-wrap:wrap}.invite-copy{min-width:calc(100% - 70px)}.invite-actions{margin-left:66px}}
</style>

<style scoped>
.invitations-page{max-width:1180px}.invite-card,.empty-card{border-color:#e3edf5;border-radius:16px;box-shadow:0 2px 12px #173f5e0a}.title-icon,.house-icon{background:#e8f5fc;color:#0756a3}.page-title h1{color:#24354a}.invite-list{gap:12px}@media(max-width:650px){.page-title{gap:10px}.page-title h1{font-size:22px}.invite-card{padding:16px}.invite-actions{margin-left:0;flex-wrap:wrap}}
</style>
