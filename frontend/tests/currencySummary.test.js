import { test } from 'node:test'
import assert from 'node:assert/strict'
import { currencyTotals } from '../src/currencySummary.js'

test('sums recorded equivalents for each month and flags missing historic conversions', () => {
  const items = [
    { kind: 'income', occurred_on: '2026-12-01', equivalents: [{ currency: 'USD', amount_cents: 1200 }] },
    { kind: 'expense', occurred_on: '2026-12-02', original_currency: 'USD', original_amount_cents: 250 },
    { kind: 'expense', occurred_on: '2026-12-03', original_currency: 'EUR', original_amount_cents: 100 },
    { kind: 'income', occurred_on: '2027-01-01', equivalents: [{ currency: 'USD', amount_cents: 9999 }] }
  ]
  assert.deepEqual(currencyTotals(items, '2026-12', 'USD'), { income: 1200, expense: 250, missing: 1 })
})
