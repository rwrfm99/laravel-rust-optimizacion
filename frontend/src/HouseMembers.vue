<script setup>
import { onMounted, reactive, ref, watch } from 'vue'

const props = defineProps({ house: { type: Object, required: true }, api: { type: Function, required: true } })
const email = ref('')
const members = ref([])
const invitations = ref([])
const loading = ref(true)
const busy = ref(false)
const error = ref('')
const notice = ref('')

async function load() {
  const result = await props.api(`/houses/${props.house.id}/memberships`)
  members.value = result.memberships || []
  invitations.value = result.invitations || []
}

async function run(action) {
  busy.value = true
  error.value = ''
  notice.value = ''
  try { await action() } catch (e) { error.value = e.message } finally { busy.value = false }
}

async function invite() {
  await run(async () => {
    const result = await props.api(`/houses/${props.house.id}/invitations`, {
      method: 'POST',
      body: JSON.stringify({ email: email.value.trim() })
    })
    email.value = ''
    await load()
    notice.value = `Invitación creada para ${result.email}. El usuario podrá aceptarla desde su cuenta.`
  })
}

async function removeMember(member) {
  if (!window.confirm(`¿Quitar a ${member.name} de esta casa?`)) return
  await run(async () => {
    await props.api(`/houses/${props.house.id}/memberships/${member.id}`, { method: 'DELETE' })
    await load()
    notice.value = 'Acceso a la casa eliminado.'
  })
}

watch(() => props.house.id, async () => {
  loading.value = true
  await run(load)
  loading.value = false
})
onMounted(async () => {
  await run(load)
  loading.value = false
})
</script>

<template>
  <section class="members-card" aria-labelledby="members-title">
    <div class="members-heading">
      <div>
        <h2 id="members-title">Personas con acceso</h2>
        <p>Invita a alguien con una cuenta activa para compartir los módulos y datos de esta casa.</p>
      </div>
      <q-icon name="group" size="24px" color="primary" />
    </div>

    <q-banner v-if="error" class="members-error" role="alert" rounded>{{ error }}</q-banner>
    <q-banner v-if="notice" class="members-notice" role="status" rounded>{{ notice }}</q-banner>

    <q-form class="invite-form" @submit="invite">
      <q-input v-model="email" outlined type="email" autocomplete="email" label="Correo de la cuenta" hint="Debe tener una cuenta registrada. Si está pendiente de activación, podrá aceptar después." required />
      <q-btn type="submit" unelevated no-caps color="primary" icon="mail" label="Invitar" :loading="busy" />
    </q-form>
    <p class="mail-note">El correo depende de la configuración de envío del servidor. Las invitaciones también aparecen dentro de la cuenta invitada.</p>

    <div v-if="loading" class="members-empty" role="status">Cargando participantes…</div>
    <div v-else class="member-list">
      <div v-for="member in members" :key="member.id" class="member-row">
        <q-avatar size="36px" class="member-avatar">{{ (member.name || 'U').charAt(0).toUpperCase() }}</q-avatar>
        <div class="member-info"><strong>{{ member.name }}</strong><small>{{ member.email }}</small></div>
        <q-badge v-if="member.owner" color="blue-1" text-color="blue-10">Propietario</q-badge>
        <q-btn v-else flat round dense icon="person_remove" color="negative" :disable="busy" :aria-label="`Quitar a ${member.name}`" @click="removeMember(member)" />
      </div>
      <div v-if="!members.length" class="members-empty">No hay participantes.</div>
    </div>

    <div v-if="invitations.length" class="pending-list">
      <h3>Invitaciones pendientes</h3>
      <div v-for="invitation in invitations" :key="invitation.id" class="pending-row">
        <q-icon name="schedule" />
        <span>{{ invitation.email }}</span>
        <small>Caduca {{ new Date(invitation.expires_at).toLocaleDateString('es-ES') }}</small>
      </div>
    </div>
  </section>
</template>

<style scoped>
.members-card{background:#fff;border:1px solid #dce8f1;border-radius:15px;margin-top:20px;padding:22px 26px}.members-heading{display:flex;justify-content:space-between;align-items:start;gap:15px}.members-heading h2{font-size:17px;font-weight:800}.members-heading p,.mail-note{font-size:13px;line-height:1.55;color:#65768a;margin:6px 0 0}.invite-form{display:flex;align-items:start;gap:12px;margin-top:20px}.invite-form .q-field{flex:1}.invite-form .q-btn{min-height:40px;margin-top:2px}.mail-note{font-size:12px;margin-top:7px}.member-list{margin-top:15px}.member-row{display:flex;align-items:center;gap:11px;border-top:1px solid #edf1f5;padding:12px 0}.member-avatar{background:#e7f4fc;color:#07539c;font-weight:700}.member-info{display:flex;flex:1;flex-direction:column;gap:3px;min-width:0}.member-info strong{font-size:13px}.member-info small{font-size:12px;color:#748195;overflow:hidden;text-overflow:ellipsis}.members-empty{padding:20px 0;color:#748195;font-size:13px}.pending-list{border-top:1px solid #e8eef3;margin-top:12px;padding-top:15px}.pending-list h3{font-size:14px;margin:0 0 8px}.pending-row{display:flex;align-items:center;gap:8px;padding:7px 0;font-size:13px;color:#394b60}.pending-row small{margin-left:auto;color:#7b8794}.members-error,.members-notice{margin-top:14px;background:#fff0f0;color:#a53535}.members-notice{background:#eaf9f1;color:#287954}@media(max-width:600px){.members-card{padding:19px}.invite-form{align-items:stretch;flex-direction:column}.pending-row{flex-wrap:wrap}.pending-row small{margin-left:28px}}
</style>
