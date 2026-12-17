import { test } from 'node:test'
import assert from 'node:assert/strict'
import { useMovementForm } from '../src/movementForm.js'

const props = {
  house: { id: 1, currency: 'USD' },
  planLines: [],
  catalog: [
    { kind: 'expense', key: 'services', name: 'Servicios', elements: [
      { key: 'power', name: 'Electricidad' }, { key: 'water', name: 'Agua' }
    ] },
    { kind: 'expense', key: 'legacy', name: 'Anterior', elements: [] },
    { kind: 'income', key: 'job', name: 'Trabajo', elements: [{ key: 'pay', name: 'Salario' }] }
  ],
  budgets: [
    { house_id: 2, category: 'Servicios', month: '2026-12', amount_cents: 9000 },
    { house_id: 1, category: 'servicios', month: '2026-12', amount_cents: 500 },
    { house_id: 1, category: 'Servicios', month: '2026-12', amount_cents: 1251 },
    { house_id: 1, category: 'Servicios', month: '2027-01', amount_cents: 3000 },
    { house_id: 1, category: 'Trabajo', month: '2026-12', amount_cents: 100 }
  ]
}

function newExpense() {
  const form = useMovementForm(props)
  form.date.value = '2026-12-15'
  form.changeCategory('services')
  form.elementKey.value = 'power'
  return form
}

test('foreign movements preserve the original amount and avoid base-currency suggestions', () => {
  const form = useMovementForm({ ...props, house: { ...props.house, multicurrency: true, currencies: ['USD', 'EUR'] } })
  form.date.value = '2026-12-15'
  form.changeCategory('services')
  form.elementKey.value = 'power'
  form.currency.value = 'EUR'
  assert.equal(form.suggestion.value, null)
  form.amount.value = '4.25'
  assert.equal(form.payload().currency, 'EUR')
  assert.equal(form.payload().amount_cents, 425)
  const editing = useMovementForm({ ...props, house: { ...props.house, multicurrency: true }, transaction: { kind: 'expense', category: 'Servicios', element_key: 'power', occurred_on: '2026-12-15', original_currency: 'EUR', original_amount_cents: 425, amount_cents: 500, description: 'Factura' } })
  assert.equal(editing.currency.value, 'EUR')
  assert.equal(editing.amount.value, '4.25')
})

test('suggests a description and only the exact house, month and expense category budget', () => {
  const form = newExpense()
  assert.deepEqual(form.payload(), {
    kind: 'expense', category_key: 'services', element_key: 'power',
    description: 'Gasto · Servicios · Electricidad', amount_cents: 1251, occurred_on: '2026-12-15'
  })
  form.date.value = '2027-01-01'
  assert.equal(form.amount.value, '30.00')
  form.date.value = '2027-02-01'
  assert.equal(form.amount.value, '')
  form.date.value = '2026-12-25'
  form.changeCategory('legacy')
  assert.equal(form.elementKey.value, null)
  assert.equal(form.amount.value, '')
  form.changeKind('income')
  assert.equal(form.categoryKey.value, null)
  form.changeCategory('job')
  form.elementKey.value = 'pay'
  assert.equal(form.description.value, 'Ingreso · Trabajo · Salario')
  assert.equal(form.amount.value, '')
})

test('prefers one planned expense matching the element and ignores unrelated or ambiguous lines', () => {
  const line = { house_id: 1, month: '2026-12', category_key: 'services', name: 'Agua', group: 'living', amount_cents: 611 }
  const planLines = [
    line, { ...line, house_id: 2 }, { ...line, group: 'income' }, { ...line, group: 'savings' },
    { ...line, category_key: 'legacy' }, { ...line, month: '2026-11' }
  ]
  const form = useMovementForm({ ...props, planLines })
  form.date.value = '2026-12-01'
  form.changeCategory('services')
  assert.equal(form.amount.value, '12.51')
  form.elementKey.value = 'water'
  assert.equal(form.amount.value, '6.11')
  assert.equal(form.suggestion.value.source, 'gasto previsto de Agua')
  const duplicate = useMovementForm({ ...props, planLines: [line, line] })
  duplicate.date.value = '2026-12-01'
  duplicate.changeCategory('services')
  duplicate.elementKey.value = 'water'
  assert.equal(duplicate.amount.value, '12.51')
  const category = useMovementForm({ ...props, budgets: [], planLines: [{ ...line, name: 'Servicios' }] })
  category.date.value = '2026-12-03'
  category.changeCategory('services')
  assert.equal(category.amount.value, '6.11')
})

test('preserves manual overrides until the user restores each suggestion', () => {
  const form = newExpense()
  form.description.value = 'Mi pago'
  form.amount.value = '2,09'
  form.elementKey.value = 'water'
  form.date.value = '2027-01-02'
  assert.equal(form.payload().amount_cents, 209)
  assert.equal(form.description.value, 'Mi pago')
  form.customDescription.value = null
  form.customAmount.value = null
  assert.equal(form.description.value, 'Gasto · Servicios · Agua')
  assert.equal(form.amount.value, '30.00')
})

test('opens a saved movement with its actual amount, element and custom description', () => {
  const transaction = { ...newExpense().payload(), category: 'Servicios', amount_cents: 457, description: 'Factura' }
  const form = useMovementForm({ ...props, transaction })
  assert.equal(form.element.value.name, 'Electricidad')
  assert.equal(form.amount.value, '4.57')
  form.elementKey.value = 'water'
  form.date.value = '2027-01-02'
  assert.equal(form.description.value, 'Factura')
  assert.equal(form.payload().amount_cents, 457)
})

test('updates an automatic description when editing and supports category-only history', () => {
  const transaction = { ...newExpense().payload(), category: 'Servicios' }
  const form = useMovementForm({ ...props, transaction })
  form.elementKey.value = 'water'
  assert.equal(form.description.value, 'Gasto · Servicios · Agua')
  const legacy = useMovementForm({ ...props, transaction: {
    ...transaction, category: 'Anterior', element_key: null, description: 'Recibo'
  } })
  assert.equal(legacy.legacyCategory.value, true)
  assert.equal(legacy.payload().category, 'Anterior')
  assert.ok(!('element_key' in legacy.payload()))
  legacy.changeCategory('services')
  assert.equal(legacy.legacyCategory.value, false)
})

test('validates cents without rounding invalid input or exceeding the server limit', () => {
  const form = newExpense()
  for (const value of ['', '0', '0.00', '-1', '1.333', '1000000000.01', '1e2']) {
    form.amount.value = value
    assert.equal(form.amountCents.value, null)
  }
  form.amount.value = '1000000000.00'
  assert.equal(form.amountCents.value, 100_000_000_000)
})

test('only attaches a loan to a new expense when explicitly selected', () => {
  const form = newExpense()
  assert.equal(form.loanPayload(), null)
  form.isLoan.value = true
  form.borrower.value = '  Ana  '
  form.dueDate.value = '2027-01-15'
  form.loanNotes.value = '  Pago pendiente  '
  assert.deepEqual(form.loanPayload(), { borrower: 'Ana', due_on: '2027-01-15', notes: 'Pago pendiente' })
  form.dueDate.value = ''
  form.loanNotes.value = ''
  assert.deepEqual(form.loanPayload(), { borrower: 'Ana', due_on: null, notes: null })
  form.changeKind('income')
  assert.equal(form.isLoan.value, false)
  assert.equal(form.loanPayload(), null)
  const edited = useMovementForm({ ...props, transaction: { kind: 'expense', category: 'Servicios', amount_cents: 500, description: 'Anterior' } })
  edited.isLoan.value = true
  assert.equal(edited.loanPayload(), null)
})

test('direct loan creation fixes the movement type and includes loan details', () => {
  const form = useMovementForm({ ...props, forceLoan: true })
  form.borrower.value = ' Ana '
  form.changeKind('income')
  assert.equal(form.kind.value, 'expense')
  assert.equal(form.isLoan.value, true)
  assert.deepEqual(form.loanPayload(), { borrower: 'Ana', due_on: null, notes: null })
})

test('only links an explicitly selected new income to a debt and clears it on type change', () => {
  const other = { kind: 'income', key: 'other_income', name: 'Otros ingresos', elements: [
    { key: 'loan_received', name: 'Préstamo recibido' }
  ] }
  const form = useMovementForm({ ...props, catalog: [...props.catalog, other] })
  form.changeKind('income')
  assert.equal(form.loanPayload(), null)
  form.changeDebt(true)
  form.creditor.value = '  Banco  '
  form.loanNotes.value = '  Cuota  '
  form.dueDate.value = '2027-01-19'
  form.amount.value = '82,25'
  assert.equal(form.description.value, 'Ingreso · Otros ingresos · Préstamo recibido')
  assert.equal(form.payload().amount_cents, 8225)
  assert.deepEqual(form.loanPayload(), { creditor: 'Banco', due_on: '2027-01-19', notes: 'Cuota' })
  form.changeDebt(false)
  assert.equal(form.loanPayload(), null)
  form.changeDebt(true)
  form.changeKind('expense')
  assert.equal(form.isDebt.value, false)
  assert.equal(form.loanPayload(), null)
  form.isLoan.value = true
  form.borrower.value = 'Ana'
  assert.deepEqual(form.loanPayload(), { borrower: 'Ana', due_on: null, notes: null })
})

test('keeps the selected income category and prevents attaching debt while editing', () => {
  const form = useMovementForm(props)
  form.changeKind('income')
  form.changeCategory('job')
  form.elementKey.value = 'pay'
  form.changeDebt(true)
  form.creditor.value = 'Empresa'
  assert.equal(form.payload().element_key, 'pay')
  assert.deepEqual(form.loanPayload(), { creditor: 'Empresa', due_on: null, notes: null })
  const edit = useMovementForm({ ...props, transaction: { ...form.payload(), amount_cents: 500, category: 'Trabajo' } })
  edit.changeDebt(true)
  assert.equal(edit.loanPayload(), null)
})
