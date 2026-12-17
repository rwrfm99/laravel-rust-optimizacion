import { computed, ref } from 'vue'
import { PLAN_GROUPS, parseCents } from './financialPlan.js'
import { localDate } from './loans.js'

export const movementTypes = [
  { label: 'Gasto', value: 'expense' },
  { label: 'Ingreso', value: 'income' }
]

const expenseGroups = new Set(PLAN_GROUPS.filter(group => group.kind === 'expense').map(group => group.value))

function plannedAmount(lines, name) {
  const matches = lines.filter(line => line.name === name)
  if (matches.length !== 1 || matches[0].amount_cents <= 0) return null
  return { cents: matches[0].amount_cents, source: `gasto previsto de ${name}` }
}

export function useMovementForm(props) {
  const original = props.transaction
  const kind = ref(original?.kind ?? 'expense')
  const isLoan = ref(!!props.forceLoan && !original)
  const isDebt = ref(false)
  const borrower = ref('')
  const creditor = ref('')
  const dueDate = ref('')
  const loanNotes = ref('')
  const date = ref(original?.occurred_on ?? localDate())
  const currency = ref(original?.original_currency || props.house.currency)
  const categories = computed(() => props.catalog.filter(c => c.kind === kind.value))
  const categoryKey = ref(categories.value.find(c => c.name === original?.category)?.key ?? null)
  const elementKey = ref(original?.element_key ?? null)
  const category = computed(() => categories.value.find(c => c.key === categoryKey.value))
  const element = computed(() => category.value?.elements.find(e => e.key === elementKey.value))
  const legacyCategory = computed(() => original && !original.element_key &&
    original.kind === kind.value && original.category === category.value?.name)

  function changeKind(value) {
    if (props.forceLoan) return
    if (value === kind.value) return
    kind.value = value
    isLoan.value = false
    isDebt.value = false
    borrower.value = ''
    creditor.value = ''
    dueDate.value = ''
    loanNotes.value = ''
    changeCategory(null)
  }

  function changeDebt(enabled) {
    if (original || kind.value !== 'income') return
    isDebt.value = enabled
    if (enabled && !categoryKey.value) {
      const other = categories.value.find(c => c.key === 'other_income')
      if (other?.elements.some(e => e.key === 'loan_received')) {
        changeCategory(other.key)
        elementKey.value = 'loan_received'
      }
    }
  }

  function changeCategory(value) {
    if (value === categoryKey.value) return
    categoryKey.value = value
    elementKey.value = null
  }

  const suggestedDescription = computed(() => {
    const type = movementTypes.find(t => t.value === kind.value).label
    const text = [type, category.value?.name, element.value?.name].filter(Boolean).join(' · ')
    return Array.from(text).slice(0, 150).join('')
  })
  const customDescription = ref(original && original.description !== suggestedDescription.value
    ? original.description : null)
  const description = computed({
    get: () => customDescription.value ?? suggestedDescription.value,
    set: value => { customDescription.value = value }
  })

  const suggestion = computed(() => {
    if (currency.value !== props.house.currency || kind.value !== 'expense' || !category.value || !date.value) return null
    const month = date.value.slice(0, 7)
    const lines = props.planLines.filter(line => line.house_id === props.house.id &&
      line.month === month && line.category_key === categoryKey.value && expenseGroups.has(line.group))
    const specific = element.value && plannedAmount(lines, element.value.name)
    if (specific) return specific
    const budget = props.budgets.find(b => b.house_id === props.house.id &&
      b.category === category.value.name && b.month === month)
    if (budget) return { cents: budget.amount_cents, source: `límite mensual de ${budget.category}` }
    return plannedAmount(lines, category.value.name)
  })
  const customAmount = ref(original ? ((original.original_amount_cents ?? original.amount_cents) / 100).toFixed(2) : null)
  const amount = computed({
    get: () => customAmount.value ?? (suggestion.value ? (suggestion.value.cents / 100).toFixed(2) : ''),
    set: value => { customAmount.value = value }
  })
  const amountCents = computed(() => {
    try { return parseCents(amount.value) || null } catch { return null }
  })

  function payload() {
    const selection = legacyCategory.value && !element.value
      ? { category: category.value.name }
      : { category_key: categoryKey.value, element_key: elementKey.value }
    return {
      kind: kind.value, ...selection, occurred_on: date.value,
      amount_cents: amountCents.value, ...(props.house.multicurrency || original?.original_currency ? { currency: currency.value } : {}), description: description.value.trim()
    }
  }

  function loanPayload() {
    if (original) return null
    const received = kind.value === 'income'
    if (!(received ? isDebt.value : isLoan.value)) return null
    return {
      ...(received ? { creditor: creditor.value.trim() } : { borrower: borrower.value.trim() }),
      due_on: dueDate.value || null,
      notes: loanNotes.value.trim() || null
    }
  }

  return {
    kind, date, categories, categoryKey, elementKey, category, element, legacyCategory,
    changeKind, changeCategory, description, customDescription, amount, amountCents,
    suggestion, customAmount, payload, currency, isLoan, borrower, isDebt, changeDebt, creditor, dueDate, loanNotes, loanPayload
  }
}
