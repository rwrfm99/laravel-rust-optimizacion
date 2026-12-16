import { test } from 'node:test'
import assert from 'node:assert/strict'
import { debtPayload, loanStatus, localDate, paymentPayload } from '../src/loans.js'

const form = { person: '  Tienda  ', amount: '24,15', occurred_on: '2025-12-01', due_on: '2026-01-01', notes: '   ' }
const debt = { creditor: 'Tienda', occurred_on: '2025-12-01', due_on: '2026-01-01', remaining_cents: 2415 }

test('a previous balance creates only a debt, and editing it updates only its details', () => {
  assert.deepEqual(debtPayload(form), {
    creditor: 'Tienda', amount_cents: 2415, occurred_on: '2025-12-01', due_on: '2026-01-01', notes: null
  })
  assert.deepEqual(debtPayload({ ...form, notes: '  Factura  ', due_on: '', amount: '' }, debt), {
    creditor: 'Tienda', due_on: null, notes: 'Factura'
  })
})

test('a debt requires a creditor, a valid opening balance and coherent dates', () => {
  for (const amount of ['0', '1.555', '-23', '']) assert.throws(() => debtPayload({ ...form, amount }))
  assert.throws(() => debtPayload({ ...form, person: '  ' }), /acreedor/)
  assert.throws(() => debtPayload({ ...form, occurred_on: '9999-01-01' }), /futura/)
  assert.throws(() => debtPayload({ ...form, due_on: '2025-11-30' }), /vencimiento/)
  assert.throws(() => debtPayload({ ...form, occurred_on: '', due_on: '2025-11-30' }, debt), /vencimiento/)
})

test('allows settling the exact balance and rejects overpayment and impossible payment order', () => {
  const payment = { amount: '24.15', paid_on: '2025-12-01', notes: '  Final ' }
  assert.deepEqual(paymentPayload(payment, debt), { amount_cents: 2415, paid_on: '2025-12-01', notes: 'Final' })
  assert.throws(() => paymentPayload({ ...payment, amount: '24,16' }, debt), /saldo pendiente/)
  assert.throws(() => paymentPayload({ ...payment, amount: '0' }, debt), /mayor que cero/)
  assert.throws(() => paymentPayload({ ...payment, paid_on: '2025-11-30' }, debt), /anterior/)
  assert.throws(() => paymentPayload({ ...payment, paid_on: '9999-01-01' }, debt), /futura/)
  assert.equal(paymentPayload({ ...payment, amount: '0,01' }, { borrower: 'Cliente', remaining_cents: 1 }).amount_cents, 1)
})

test('reminders start seven days ahead and end when the debt is paid', () => {
  assert.equal(localDate(new Date(2025, 11, 25, 23, 59)), '2025-12-25')
  assert.equal(loanStatus(debt, '2025-12-24').tone, 'pending')
  assert.equal(loanStatus(debt, '2025-12-25').label, 'Vence en 7 días')
  assert.equal(loanStatus(debt, '2026-01-01').label, 'Vence hoy')
  assert.equal(loanStatus(debt, '2026-01-02').label, 'Vencida hace 1 día')
  assert.equal(loanStatus({ ...debt, due_on: null }, '2026-01-02').tone, 'pending')
  assert.equal(loanStatus({ ...debt, remaining_cents: 0 }, '2026-01-02').label, 'Pagada')
  assert.equal(loanStatus({ borrower: 'Cliente', remaining_cents: 0 }).label, 'Pagado')
})
