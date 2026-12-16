<script setup>
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { loanStatus, localDate } from './loans.js'

const props = defineProps({ api: { type: Function, required: true }, house: { type: Object, required: true } })
const emit = defineEmits(['open'])
const loans = ref([]), loading = ref(true), error = ref(''), today = ref(localDate())
let version = 0
const reminders = computed(() => loans.value.filter(loan => ['soon', 'overdue'].includes(loanStatus(loan, today.value).tone)))
const overdue = computed(() => reminders.value.filter(loan => loanStatus(loan, today.value).tone === 'overdue').length)
const refreshDate = () => { today.value = localDate() }
const timer = setInterval(refreshDate, 60_000)
async function load() {
  const request = ++version
  const houseId = props.house.id
  loading.value = true
  error.value = ''
  try {
    const data = await props.api(`/houses/${houseId}/loans`)
    if (request === version) loans.value = data.loans
  } catch (e) {
    if (request === version) error.value = e.message
  } finally {
    if (request === version) loading.value = false
  }
}
watch(() => props.house.id, () => { loans.value = []; void load() }, { immediate: true })
onBeforeUnmount(() => { version++; clearInterval(timer) })
</script>

<template>
  <section class="reminder" aria-labelledby="loan-reminder-title">
    <div>
      <h2 id="loan-reminder-title">Vencimientos de préstamos</h2>
      <p v-if="loading" role="status">Cargando recordatorios…</p>
      <p v-else-if="error" role="alert">No se pudieron cargar los recordatorios. {{ error }}
        <q-btn flat dense no-caps color="primary" label="Reintentar" @click="load" />
      </p>
      <p v-else-if="reminders.length">
        {{ reminders.length }} {{ reminders.length === 1 ? 'préstamo requiere' : 'préstamos requieren' }} atención.
        {{ overdue }} {{ overdue === 1 ? 'está vencido' : 'están vencidos' }}.
        Se incluyen vencimientos de los próximos 7 días.
      </p>
      <p v-else>No hay préstamos vencidos ni con vencimiento en los próximos 7 días.</p>
    </div>
    <q-btn v-if="!loading && !error && reminders.length" flat no-caps color="primary"
      label="Ver préstamos" @click="emit('open')" />
  </section>
</template>

<style scoped>
.reminder{display:flex;align-items:center;justify-content:space-between;gap:16px;margin-top:18px;padding:20px 22px;background:#fff;border:1px solid #e5eaf0;border-radius:14px;color:#24354a}
.reminder h2{font-size:16px;font-weight:800;margin:0}
.reminder p{font-size:13px;line-height:1.5;color:#59697f;margin:6px 0 0}
@media(max-width:650px){.reminder{align-items:flex-start;flex-direction:column}}
</style>
