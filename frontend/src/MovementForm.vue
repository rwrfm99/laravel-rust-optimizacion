<script setup>
import { movementTypes, useMovementForm } from './movementForm.js'

const props = defineProps({
  transaction: Object,
  house: { type: Object, required: true },
  catalog: { type: Array, required: true },
  budgets: { type: Array, required: true },
  planLines: { type: Array, required: true },
  busy: Boolean
})
const emit = defineEmits(['save'])
const {
  kind, date, categories, categoryKey, elementKey, category, element, legacyCategory,
  changeKind, changeCategory, description, customDescription, amount, amountCents,
  suggestion, customAmount, payload, isLoan, borrower, dueDate, loanNotes, loanPayload
} = useMovementForm(props)
</script>

<template>
  <q-form class="form-stack movement-form" @submit="emit('save', payload(), loanPayload())">
    <q-select :model-value="kind" :options="movementTypes" label="Tipo" aria-label="Tipo de movimiento"
      emit-value map-options outlined :disable="busy" @update:model-value="changeKind" />
    <q-select :model-value="categoryKey" :options="categories" option-value="key" option-label="name"
      label="Categoría" aria-label="Categoría del movimiento" emit-value map-options outlined
      :disable="busy" hide-bottom-space :rules="[() => !!category || 'Selecciona una categoría']"
      @update:model-value="changeCategory">
      <template #prepend><q-icon :name="category?.icon || 'category'" /></template>
      <template #option="scope">
        <q-item v-bind="scope.itemProps">
          <q-item-section avatar><q-icon :name="scope.opt.icon" /></q-item-section>
          <q-item-section>{{ scope.opt.name }}</q-item-section>
        </q-item>
      </template>
    </q-select>
    <q-select v-model="elementKey" :options="category?.elements || []" option-value="key" option-label="name"
      label="Elemento" aria-label="Elemento del movimiento" emit-value map-options outlined
      :disable="busy || !category" hide-bottom-space
      :rules="[() => !!element || !!legacyCategory || 'Selecciona un elemento']">
      <template #prepend><q-icon :name="element?.icon || 'label_outline'" /></template>
      <template #option="scope">
        <q-item v-bind="scope.itemProps">
          <q-item-section avatar><q-icon :name="scope.opt.icon" /></q-item-section>
          <q-item-section>{{ scope.opt.name }}</q-item-section>
        </q-item>
      </template>
      <template #no-option><q-item><q-item-section>Esta categoría no tiene elementos.</q-item-section></q-item></template>
    </q-select>
    <q-input v-model="date" type="date" label="Fecha" aria-label="Fecha del movimiento"
      stack-label outlined required :disable="busy" />
    <div>
      <q-input v-model="amount" :label="`Importe en ${house.currency}`" aria-label="Importe del movimiento"
        inputmode="decimal" outlined required :disable="busy" hide-bottom-space
        :rules="[() => !!amountCents || 'Introduce un importe positivo con hasta dos decimales.']" />
      <div v-if="suggestion" class="suggestion" role="status">
        <template v-if="customAmount === null">Sugerido según el {{ suggestion.source }}. Verifica el gasto real.</template>
        <q-btn v-else flat dense no-caps color="primary" :disable="busy"
          :label="`Usar ${suggestion.source} (${house.currency} ${(suggestion.cents / 100).toFixed(2)})`"
          @click="customAmount = null" />
      </div>
    </div>
    <div>
      <q-input v-model="description" label="Descripción" aria-label="Descripción" outlined autogrow
        maxlength="150" required :disable="busy" hide-bottom-space
        :rules="[value => !!value?.trim() || 'Introduce una descripción.']" />
      <q-btn v-if="customDescription !== null" flat dense no-caps color="primary" :disable="busy"
        label="Usar descripción automática" @click="customDescription = null" />
    </div>
    <template v-if="!transaction && kind === 'expense'">
      <q-checkbox v-model="isLoan" :disable="busy" label="Es un préstamo realizado" />
      <div v-if="isLoan" class="loan-fields">
        <p>Se registrará en Préstamos para dar seguimiento al saldo y al vencimiento.</p>
        <q-input v-model="borrower" outlined label="Persona que recibe el préstamo"
          aria-label="Persona que recibe el préstamo" maxlength="150" :disable="busy"
          :rules="[value => !!value?.trim() || 'Introduce el nombre de la persona.']" />
        <q-input v-model="dueDate" outlined type="date" stack-label label="Fecha de vencimiento (opcional)"
          aria-label="Fecha de vencimiento" :disable="busy"
          hint="Añade una fecha para recibir avisos dentro de la aplicación." />
        <q-input v-model="loanNotes" outlined autogrow label="Notas (opcional)"
          aria-label="Notas del préstamo" maxlength="1000" :disable="busy" />
      </div>
    </template>
    <q-btn type="submit" unelevated no-caps class="primary-button" :loading="busy"
      :label="transaction ? 'Guardar cambios' : 'Guardar movimiento'" />
  </q-form>
</template>

<style scoped>
.movement-form { gap: 12px }
.movement-form :deep(.q-field) { margin-top: 0 }
.suggestion { margin-top: 6px; font-size: 12px; line-height: 1.5; color: #526078 }
.loan-fields { display: grid; gap: 12px; padding: 15px; border: 1px solid #e2e8f0; border-radius: 10px; background: #f8faff }
.loan-fields p { margin: 0; color: #526078; font-size: 12px; line-height: 1.5 }
</style>
