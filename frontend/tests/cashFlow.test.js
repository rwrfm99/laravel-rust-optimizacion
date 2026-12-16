import { test } from 'node:test'
import assert from 'node:assert/strict'
import { cashFlowDays, smoothCashPath } from '../src/cashFlow.js'

test('includes complete calendar months across years and computes daily totals and period balance', () => {
  const items = [
    { kind: 'income', occurred_on: '2025-11-30', amount_cents: 9999 },
    { kind: 'income', occurred_on: '2025-12-01', amount_cents: 30000 },
    { kind: 'expense', occurred_on: '2026-01-15', amount_cents: 3500 },
    { kind: 'expense', occurred_on: '2026-01-15', amount_cents: 125 },
    { kind: 'income', occurred_on: '2026-02-28', amount_cents: 2000 },
    { kind: 'income', occurred_on: '2026-03-01', amount_cents: 9999 },
    { kind: 'other', occurred_on: '2026-01-15', amount_cents: 9999 }
  ]
  const days = cashFlowDays(items, '2026-02', 3)
  assert.equal(days.length, 90)
  assert.equal(days[0].date, '2025-12-01')
  assert.equal(days.at(-1).date, '2026-02-28')
  assert.equal(days.find(day => day.date === '2026-01-15').expense, 3625)
  assert.equal(days.at(-1).balance, 28375)
})

test('retains leap day and days without registered movements', () => {
  const days = cashFlowDays([], '2024-02')
  assert.equal(days.length, 29)
  assert.equal(days.at(-1).date, '2024-02-29')
  assert.equal(days.at(-1).income, 0)
  assert.equal(days.at(-1).expense, 0)
})

test('smooth curves pass through data points without control points beyond them', () => {
  assert.equal(smoothCashPath([{ x: 0, y: 10 }, { x: 10, y: 0 }, { x: 20, y: 10 }]), 'M 0 10 C 5 10, 5 0, 10 0 C 15 0, 15 10, 20 10')
})

test('keeps negative and positive balances from the start of the selected period', () => {
  const days = cashFlowDays([
    { kind: 'income', occurred_on: '2025-12-31', amount_cents: 10000 },
    { kind: 'expense', occurred_on: '2026-01-02', amount_cents: 6000 },
    { kind: 'income', occurred_on: '2026-01-04', amount_cents: 9000 }
  ], '2026-01')
  assert.deepEqual(days.slice(0, 5).map(day => day.balance), [0, -6000, -6000, 3000, 3000])
})
