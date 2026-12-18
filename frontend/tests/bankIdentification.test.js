import { test } from 'node:test'
import { strict as assert } from 'node:assert'
import { identifyCubanBank } from '../src/bankIdentification.js'

test('identifica códigos bancarios RED conocidos con ocho dígitos', () => {
  assert.equal(identifyCubanBank('92050699'), 'BANDEC')
  assert.equal(identifyCubanBank('92051299'), 'BPA')
  assert.equal(identifyCubanBank('92279598'), 'BANMET')
  assert.equal(identifyCubanBank('922795'), null)
  assert.equal(identifyCubanBank('92270000'), null)
  assert.equal(identifyCubanBank('95279598'), null)
})
