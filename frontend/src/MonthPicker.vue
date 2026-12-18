<script setup>
import { computed, ref, watch } from 'vue'

const props = defineProps({ modelValue: { type: String, required: true } })
const emit = defineEmits(['update:modelValue'])
const menu = ref(false)
const year = ref(Number(props.modelValue.slice(0, 4)))
const months = Array.from({ length: 12 }, (_, index) => new Intl.DateTimeFormat('es-ES', { month: 'short' }).format(new Date(2020, index, 1)).replace('.', ''))
const monthNumber = computed(() => Number(props.modelValue.slice(5, 7)))
const displayLabel = computed(() => {
  const [selectedYear, selectedMonth] = props.modelValue.split('-').map(Number)
  const label = new Intl.DateTimeFormat('es-ES', { month: 'short', year: 'numeric' }).format(new Date(selectedYear, selectedMonth - 1, 1)).replace('.', '')
  return label.charAt(0).toLocaleUpperCase('es-ES') + label.slice(1)
})
watch(() => props.modelValue, value => {
  if (!menu.value) year.value = Number(value.slice(0, 4))
})
watch(menu, isOpen => {
  if (isOpen) year.value = Number(props.modelValue.slice(0, 4))
})
function selectMonth(index) {
  emit('update:modelValue', `${year.value}-${String(index + 1).padStart(2, '0')}`)
  menu.value = false
}
</script>

<template>
  <q-btn-dropdown v-model="menu" outline no-caps color="primary" icon="calendar_month" dropdown-icon="expand_more"
    class="month-picker-trigger" :label="displayLabel" :toggle-aria-label="`Seleccionar mes. Actual: ${displayLabel}`"
    toggle-aria-haspopup="dialog" menu-anchor="bottom right" menu-self="top right" :menu-offset="[0, 6]"
    transition-show="scale" transition-hide="scale">
      <q-card class="month-picker-card" role="dialog" aria-label="Selecciona un mes">
        <div class="month-picker-year">
          <q-btn flat round dense icon="chevron_left" aria-label="Año anterior" @click="year--" />
          <strong>{{ year }}</strong>
          <q-btn flat round dense icon="chevron_right" aria-label="Año siguiente" @click="year++" />
        </div>
        <div class="month-picker-grid">
          <q-btn v-for="(label, index) in months" :key="index" no-caps flat
            :color="year === Number(modelValue.slice(0, 4)) && index + 1 === monthNumber ? 'primary' : 'grey-8'"
            :class="{ 'month-selected': year === Number(modelValue.slice(0, 4)) && index + 1 === monthNumber }"
            :aria-pressed="year === Number(modelValue.slice(0, 4)) && index + 1 === monthNumber"
            :label="label" @click="selectMonth(index)" />
        </div>
      </q-card>
  </q-btn-dropdown>
</template>

<style scoped>
.month-picker-trigger { width: 100%; min-height: 36px; border-color: #d8e1eb; background: #fff; font-size: 13px; font-weight: 650; }
.month-picker-trigger :deep(.q-btn) { min-height: 36px; padding: 0 9px; }
.month-picker-trigger :deep(.q-icon) { font-size: 18px; }
.month-picker-card { width: 252px; padding: 9px; border: 1px solid #e1e8f0; border-radius: 13px; box-shadow: 0 10px 26px #21385420; }
.month-picker-year { display: flex; align-items: center; justify-content: space-between; padding: 0 2px 5px; color: #24354a; }
.month-picker-year strong { font-size: 15px; }
.month-picker-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 3px; }
.month-picker-grid :deep(.q-btn) { min-height: 34px; border-radius: 8px; font-size: 12px; }
.month-picker-grid :deep(.month-selected) { background: #e8f2fb; font-weight: 700; }
</style>
