<script setup>
import { dismissNotice } from './dismissNotice.js'
import { computed, ref, watch } from 'vue'
import { budgetCategories, parseBudgetAmount } from './budgetCategories.js'

const props = defineProps({
  api: { type: Function, required: true },
  house: { type: Object, required: true },
  month: { type: String, required: true },
  catalog: { type: Array, required: true },
  budgets: { type: Array, required: true },
  transactions: { type: Array, required: true },
  lines: Array,
  compact: Boolean
})
const emit = defineEmits(['saved'])
const dialog = ref(false)
const category = ref(null)
const amount = ref('')
const busy = ref(false)
const error = ref('')
const notice = ref('')
const rows = computed(() => budgetCategories(props))
const options = computed(() => rows.value.filter(row => row.inCatalog))
const selected = computed(() => options.value.find(row => row.name === category.value))
const visible = computed(() => rows.value.filter(row =>
  row.limit !== null || (!props.compact && (row.spent || row.planned !== null))
).sort((a, b) => Number(a.limit === null) - Number(b.limit === null) || b.spent - a.spent))
const monthLabel = computed(() => new Intl.DateTimeFormat('es-ES', { month: 'long', year: 'numeric' })
  .format(new Date(props.month + '-01T12:00:00')))
const money = cents => props.house.currency + ' ' + (cents / 100).toLocaleString('es-VE', {
  minimumFractionDigits: 2, maximumFractionDigits: 2
})

function choose(name) {
  category.value = name
  const limit = selected.value?.limit
  amount.value = limit ? (limit / 100).toFixed(2) : ''
  error.value = ''
}

function open(name = null) {
  choose(name)
  notice.value = ''
  dialog.value = true
}

async function save() {
  if (busy.value || !selected.value) return
  busy.value = true
  error.value = ''
  try {
    const payload = { category: category.value, month: props.month, amount_cents: parseBudgetAmount(amount.value) }
    const { budget } = await props.api(`/houses/${props.house.id}/budgets`, {
      method: 'POST', body: JSON.stringify(payload)
    })
    emit('saved', budget)
    dialog.value = false
    notice.value = `Límite de ${budget.category} guardado para ${monthLabel.value}.`
  } catch (e) {
    error.value = e.message
  } finally {
    busy.value = false
  }
}

watch(() => props.month, () => { notice.value = ''; dialog.value = false })
dismissNotice(notice)
</script>

<template>
  <section class="budgets" aria-labelledby="budget-heading">
    <header>
      <div>
        <h3 id="budget-heading">Presupuestos por categoría</h3>
        <p>Gastos de {{ monthLabel }} en {{ house.currency }}. El límite se compara con lo registrado.</p>
      </div>
      <q-btn outline no-caps color="primary" icon="add" label="Añadir límite" :disable="!options.length" @click="open()" />
    </header>
    <p v-if="notice" role="status" class="notice">{{ notice }}</p>
    <p v-if="!options.length" class="empty">No hay categorías de gastos disponibles. Un administrador puede añadirlas en Nomencladores.</p>
    <p v-else-if="!visible.length" class="empty">Elige una categoría de gasto y define cuánto quieres gastar este mes.</p>
    <div v-for="row in visible" :key="row.name" class="budget">
      <div class="category">
        <q-icon :name="row.icon" size="21px" class="category-icon" />
        <div><strong>{{ row.name }}</strong><small v-if="row.planned !== null">Previsto {{ money(row.planned) }}</small></div>
      </div>
      <div class="usage">
        <div class="numbers">
          <span>Gastado <strong>{{ money(row.spent) }}</strong></span>
          <span v-if="row.limit">Límite {{ money(row.limit) }}</span>
        </div>
        <q-linear-progress v-if="row.limit" rounded size="7px"
          :aria-label="`Gastos de ${row.name}`" :aria-valuetext="`${money(row.spent)} de ${money(row.limit)}`"
          :value="Math.min(row.spent / row.limit, 1)" :color="row.remaining < 0 ? 'negative' : 'primary'" />
      </div>
      <div class="status">
        <span v-if="row.limit === null">Sin límite</span>
        <strong v-else-if="row.remaining < 0" class="over">Exceso de {{ money(-row.remaining) }}</strong>
        <strong v-else-if="row.remaining === 0">Límite alcanzado</strong>
        <strong v-else class="available">Quedan {{ money(row.remaining) }}</strong>
        <q-btn v-if="row.inCatalog" flat dense round color="primary" :icon="row.limit ? 'edit' : 'add'"
          :aria-label="`${row.limit ? 'Editar' : 'Añadir'} límite de ${row.name}`" @click="open(row.name)" />
      </div>
    </div>

    <q-dialog v-model="dialog" :persistent="busy" aria-labelledby="limit-title">
      <q-card class="dialog-card">
        <q-card-section class="dialog-header">
          <div>
            <h2 id="limit-title">{{ selected?.limit ? 'Editar límite' : 'Añadir límite' }}</h2>
            <p>{{ house.name }} · {{ monthLabel }}</p>
          </div>
          <q-btn flat round dense icon="close" aria-label="Cerrar" :disable="busy" @click="dialog = false" />
        </q-card-section>
        <q-card-section>
          <q-form class="form-stack" @submit="save">
            <q-select :model-value="category" :options="options" option-value="name" option-label="name"
              emit-value map-options outlined label="Categoría de gasto" aria-label="Categoría del presupuesto"
              :disable="busy" :rules="[value => !!value || 'Selecciona una categoría']" hide-bottom-space @update:model-value="choose">
              <template #prepend><q-icon :name="selected?.icon || 'category'" /></template>
              <template #option="scope">
                <q-item v-bind="scope.itemProps">
                  <q-item-section avatar><q-icon :name="scope.opt.icon" /></q-item-section>
                  <q-item-section>
                    <q-item-label>{{ scope.opt.name }}</q-item-label>
                    <q-item-label v-if="scope.opt.limit" caption>Límite actual {{ money(scope.opt.limit) }}</q-item-label>
                  </q-item-section>
                </q-item>
              </template>
            </q-select>
            <div v-if="selected" class="preview" role="status">
              <div>Gastado <strong>{{ money(selected.spent) }}</strong></div>
              <div v-if="selected.planned !== null">Previsto <strong>{{ money(selected.planned) }}</strong></div>
              <div v-if="selected.limit">Límite actual <strong>{{ money(selected.limit) }}</strong></div>
            </div>
            <q-input v-model="amount" outlined inputmode="decimal" :disable="busy" required
              :label="`Límite en ${house.currency}`" aria-label="Límite del presupuesto" hint="Hasta dos decimales" />
            <q-banner v-if="error" class="dialog-error" role="alert" rounded>{{ error }}</q-banner>
            <q-btn type="submit" unelevated no-caps class="primary-button" :loading="busy"
              :label="selected?.limit ? 'Actualizar límite' : 'Guardar límite'" />
          </q-form>
        </q-card-section>
      </q-card>
    </q-dialog>
  </section>
</template>

<style scoped>
.budgets{margin-top:18px;padding:20px 22px 6px;border:1px solid #e4ebf1;border-radius:16px;background:#fff;color:#24354a;font-size:13px;font-variant-numeric:tabular-nums;box-shadow:0 2px 12px #1735540a}
header,.numbers,.status,.category,.preview>div{display:flex;align-items:center;justify-content:space-between;gap:10px}
header{margin-bottom:18px;flex-wrap:wrap}
h3{font-size:17px;font-weight:800;line-height:1.4;margin:0}
.budgets p,small{color:#59697f;margin:4px 0 0}
.budgets .empty,.budgets .notice{margin-bottom:16px}
.budget{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1.6fr) minmax(0,1fr);gap:22px;align-items:center;padding:16px 0;border-top:1px solid #edf0f5;overflow-wrap:anywhere}
.category{justify-content:flex-start;font-size:14px}
.category-icon{background:#eaf5fc;color:#0756a3;border-radius:12px;padding:10px;flex:none}
small{display:block;font-size:12px}
.numbers{color:#59697f;flex-wrap:wrap;gap:4px 10px}
.numbers strong{color:#24354a}
.usage .q-linear-progress{margin-top:8px}
.status{justify-content:flex-end;text-align:right;color:#59697f}
.over{color:#b5313b}
.available,.budgets .notice{color:#157153}
.preview{background:#f5f7fb;color:#394b67;padding:12px 14px;border-radius:10px;font-size:13px;line-height:1.8}
@media(max-width:850px){
  .budget{grid-template-columns:1fr 1fr;gap:10px}
  .usage{grid-column:1/-1;grid-row:2}
}
@media(max-width:540px){
  .budgets{padding:16px 15px 4px}
  .budget{grid-template-columns:1fr}
  .status{justify-content:space-between;text-align:left}
  .category{font-size:15px}
}
</style>
