import { test } from 'node:test'
import assert from 'node:assert/strict'
import { annualPlan, financingPlan, summarizePlan, monthlyActuals, planCategories } from '../src/financialPlan.js'

test('projects financing installments from real payments without treating missed months as paid', () => {
  const loan = { id: 1, description: 'Lavadora', currency: 'EUR', category_key: 'housing', occurred_on: '2026-01-15', amount_cents: 25000, monthly_payment_cents: 10000, payments: [{ paid_on: '2026-02-01', amount_cents: 5000 }] }
  const amount = month => financingPlan([loan], month, '2026-03', 'EUR')[0]?.amount_cents || 0
  assert.equal(amount('2025-12'), 0)
  assert.equal(amount('2026-01'), 10000)
  assert.equal(amount('2026-02'), 10000)
  assert.equal(amount('2026-03'), 10000)
  assert.equal(amount('2026-04'), 10000)
  assert.equal(amount('2026-05'), 0)
  assert.deepEqual(financingPlan([loan], '2026-03', '2026-03', 'USD'), [])
})

test('current payment does not double the installment and final projected installment is partial', () => {
  const loan = { id: 2, description: 'Equipo', currency: 'EUR', category_key: 'housing', occurred_on: '2026-03-01', amount_cents: 25000, monthly_payment_cents: 10000, payments: [{ paid_on: '2026-03-05', amount_cents: 4000 }] }
  assert.equal(financingPlan([loan], '2026-03', '2026-03', 'EUR')[0].amount_cents, 10000)
  assert.equal(financingPlan([loan], '2026-04', '2026-03', 'EUR')[0].amount_cents, 10000)
  assert.equal(financingPlan([loan], '2026-05', '2026-03', 'EUR')[0].amount_cents, 5000)
})

test('offers only matching catalog categories for each plan group', () => {
  const expense = { key: 'food', kind: 'expense', name: 'Alimentación' }
  const income = { key: 'work', kind: 'income', name: 'Trabajo' }
  const catalog = [income, expense]
  for (const group of ['living', 'debt', 'remittance', 'other']) {
    assert.deepEqual(planCategories(catalog, group), [expense])
  }
  assert.deepEqual(planCategories(catalog, 'income'), [income])
  assert.deepEqual(planCategories(catalog, 'savings'), [])
  assert.deepEqual(planCategories([], 'living'), [])
})

test('keeps the savings reserve separate from expenses and calculates the free balance', () => {
  const lines = [
    { group: 'income', amount_cents: 300000 }, { group: 'living', amount_cents: 120000 },
    { group: 'debt', amount_cents: 40000 }, { group: 'remittance', amount_cents: 10000 },
    { group: 'other', amount_cents: 5000 }, { group: 'savings', amount_cents: 20000 }
  ]
  const plan = summarizePlan(lines)
  assert.equal(plan.expenses, 175000)
  assert.equal(plan.target, 195000)
  assert.equal(plan.available, 125000)
  assert.equal(plan.balance, 105000)
  assert.equal(plan.withoutDebt, 165000)
})

test('filters actuals by the selected month', () => {
  const transactions = [{ kind: 'income', amount_cents: 5000, occurred_on: '2026-12-01' }, { kind: 'expense', amount_cents: 1200, occurred_on: '2026-12-11' }, { kind: 'income', amount_cents: 9999, occurred_on: '2027-01-01' }]
  assert.deepEqual(monthlyActuals(transactions, '2026-12'), { income: 5000, expense: 1200 })
})

test('keeps months independent and only accumulates planned savings in the selected year', () => {
  const annual = annualPlan([
    { month: '2026-01', group: 'savings', amount_cents: 1000 },
    { month: '2026-03', group: 'savings', amount_cents: 5000 },
    { month: '2027-01', group: 'savings', amount_cents: 9000 }
  ], '2026')
  assert.equal(annual[0].hasPlan, true)
  assert.equal(annual[1].hasPlan, false)
  assert.equal(annual[2].totals.savings, 5000)
  assert.equal(annual[11].cumulativeSavings, 6000)
})
