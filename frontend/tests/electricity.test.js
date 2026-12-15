import { test } from 'node:test'
import assert from 'node:assert/strict'
import { estimateMonthlyConsumption, estimateMonthlyCost } from '../src/electricity.js'

test('uses the Spanish 2024 national per-person reference for a monthly estimate', () => {
  assert.equal(estimateMonthlyConsumption('ES', 3), 386.5)
  assert.ok(Math.abs(estimateMonthlyCost(386.5, 0.2, 10) - 87.3) < 0.000001)
})

test('does not pretend a Spanish reference is available for unknown locations or invalid inhabitants', () => {
  assert.equal(estimateMonthlyConsumption('VE', 3), null)
  assert.equal(estimateMonthlyConsumption('ES', null), null)
  assert.equal(estimateMonthlyConsumption('ES', 0), null)
  assert.equal(estimateMonthlyConsumption('ES', 2.5), null)
  assert.equal(estimateMonthlyCost(null, 0.2), null)
  assert.equal(estimateMonthlyCost(300, -0.2), null)
  assert.equal(estimateMonthlyCost(300, 0.2, NaN), null)
})
