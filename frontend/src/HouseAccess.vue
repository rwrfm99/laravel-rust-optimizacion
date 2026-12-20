<script setup>
import { dismissNotice } from './dismissNotice.js'
import { computed, onMounted, ref, watch } from 'vue'

const props = defineProps({ api: { type: Function, required: true }, users: { type: Array, required: true } })
const houses = ref([]), selected = ref(null), memberships = ref([]), member = ref(null)
const loadingHouses = ref(true), loadingMembers = ref(false), membersReady = ref(false), busy = ref(false)
const error = ref(''), notice = ref('')
let loadVersion = 0
const houseOptions = computed(() => houses.value.map(house => ({ label: house.name, value: house.id })))
const availableUsers = computed(() => props.users.filter(user => !memberships.value.some(membership => membership.user_id === user.id)))

async function loadHouses() {
  loadingHouses.value = true; error.value = ''
  try {
    houses.value = (await props.api('/houses')).houses
    if (!houses.value.some(house => house.id === selected.value)) selected.value = houses.value[0]?.id ?? null
  } catch (e) { error.value = `No se pudieron cargar las casas. ${e.message}` }
  finally { loadingHouses.value = false }
}
async function loadMembers() {
  const version = ++loadVersion, houseId = selected.value
  memberships.value = []; member.value = null; membersReady.value = false; error.value = ''
  if (!houseId) { loadingMembers.value = false; return }
  loadingMembers.value = true
  try {
    const result = await props.api(`/houses/${houseId}/memberships`)
    if (version === loadVersion && houseId === selected.value) { memberships.value = result.memberships; membersReady.value = true }
  } catch (e) { if (version === loadVersion) error.value = `No se pudieron cargar las asignaciones. ${e.message}` }
  finally { if (version === loadVersion) loadingMembers.value = false }
}
async function assign() {
  if (!member.value || !selected.value || busy.value) return
  const houseId = selected.value
  busy.value = true; error.value = ''; notice.value = ''
  try {
    await props.api(`/houses/${houseId}/memberships`, { method: 'POST', body: JSON.stringify({ user_id: member.value }) })
    await loadMembers(); notice.value = 'Usuario asignado a la casa.'
  } catch (e) { error.value = e.message }
  finally { busy.value = false }
}
async function remove(membership) {
  if (!selected.value || busy.value) return
  const houseId = selected.value
  busy.value = true; error.value = ''; notice.value = ''
  try {
    await props.api(`/houses/${houseId}/memberships/${membership.id}`, { method: 'DELETE' })
    await loadMembers(); notice.value = 'Acceso retirado.'
  } catch (e) { error.value = e.message }
  finally { busy.value = false }
}
watch(selected, () => { notice.value = ''; void loadMembers() }, { flush: 'sync' })
onMounted(loadHouses)
dismissNotice(notice)
</script>

<template>
  <section class="table-card house-access" aria-labelledby="house-access-title">
    <div class="table-heading"><div><h2 id="house-access-title">Acceso por casa</h2><p>Asigna usuarios a cada casa. Los administradores tienen acceso a todas.</p></div></div>
    <div class="access-content">
      <q-banner v-if="error" class="access-error" role="alert" rounded>{{ error }} <q-btn flat dense no-caps label="Reintentar" @click="houses.length ? loadMembers() : loadHouses()" /></q-banner>
      <q-banner v-if="notice" class="access-success" role="status" rounded>{{ notice }}</q-banner>
      <p v-if="loadingHouses" class="access-hint" role="status">Cargando casas…</p>
      <p v-else-if="!houses.length && !error" class="access-hint">Todavía no hay casas. Crea una en el módulo Casas para asignar usuarios.</p>
      <template v-else-if="houses.length">
        <q-select v-model="selected" :options="houseOptions" emit-value map-options outlined dense label="Casa" class="house-select" :disable="busy" />
        <p v-if="loadingMembers" class="access-hint" role="status">Cargando asignaciones…</p>
        <template v-else-if="membersReady">
          <div class="member-add"><q-select v-model="member" :options="availableUsers.map(user => ({ label: `${user.name} · ${user.email}`, value: user.id }))" emit-value map-options outlined dense label="Seleccionar usuario" class="member-select" :disable="busy" /><q-btn unelevated no-caps class="primary-button" label="Asignar" :disable="!member || busy" @click="assign" /></div>
          <div v-for="membership in memberships" :key="membership.id" class="member-row"><span>{{ users.find(user => user.id === membership.user_id)?.name || `Usuario ${membership.user_id}` }}</span><q-btn flat dense no-caps color="negative" label="Retirar acceso" :aria-label="`Retirar acceso a ${users.find(user => user.id === membership.user_id)?.name || `Usuario ${membership.user_id}`}`" :disable="busy" @click="remove(membership)" /></div>
          <p v-if="!memberships.length" class="access-hint">No hay usuarios asignados a esta casa.</p>
        </template>
      </template>
    </div>
  </section>
</template>

<style scoped>
.access-content{padding:0 27px 25px}.house-select{max-width:550px;margin-bottom:16px}.member-add{display:flex;gap:10px;max-width:550px}.member-select{flex:1}.member-row{display:flex;justify-content:space-between;align-items:center;gap:12px;border-top:1px solid #f0f1f5;margin-top:14px;padding-top:14px}.access-hint{color:#737d8d;font-size:13px;margin-top:16px}.access-error,.access-success{margin-bottom:16px;background:#fff0f0;color:#a53535}.access-success{background:#eaf9f1;color:#287954}@media(max-width:650px){.access-content{padding:0 20px 20px}.member-add{flex-direction:column}}
</style>
