import { test } from 'node:test'
import assert from 'node:assert/strict'
import {
  STATUSES,
  formatDateTime,
  localDateFromIso,
  money,
  operationKind,
  operationLabel,
  sourceLabel,
  statusInfo
} from '../src/bankingFormat.js'

test('operation labels cover the accepted operations and hide unknown ones', () => {
  assert.equal(operationLabel('balance_snapshot'), 'Consulta de saldo')
  assert.equal(operationLabel('transfer_received'), 'Transferencia recibida')
  assert.equal(operationLabel('service_payment'), 'Pago de servicio o compra')
  assert.equal(operationLabel('mobile_plan_payment'), 'Compra de plan móvil')
  assert.equal(operationKind('mobile_plan_payment'), 'expense')
  assert.equal(operationLabel('otp_code'), 'Operación no reconocida')
  assert.equal(operationKind('transfer_received'), 'income')
  assert.equal(operationKind('atm_withdrawal'), 'expense')
  assert.equal(operationKind('balance_snapshot'), 'balance')
  assert.equal(operationKind('mystery'), null)
})

test('status metadata falls back to a neutral label for unknown statuses', () => {
  assert.equal(statusInfo('pending_review').color, 'warning')
  assert.equal(statusInfo('accepted').label, 'Aceptada')
  assert.equal(statusInfo('duplicate').label, 'Duplicada')
  assert.equal(statusInfo('rejected').label, 'Descartada')
  assert.equal(statusInfo('otro').label, 'otro')
  assert.ok(STATUSES.pending_review)
  assert.equal(sourceLabel('android_sms'), 'SMS nuevo')
  assert.equal(sourceLabel('android_sms_history'), 'Historial importado')
  assert.equal(sourceLabel('correo'), 'correo')
})

test('money renders cents with two decimals in Spanish locale', () => {
  // El separador de miles depende de los datos ICU del runtime; se acepta con
  // o sin agrupación, pero los decimales siempre son dos y con coma.
  assert.match(money(500000, 'CUP'), /^CUP 5[.]?000,00$/)
  assert.match(money(150050, 'USD'), /^USD 1[.]?500,50$/)
  assert.equal(money(0, 'CUP'), 'CUP 0,00')
})

test('localDateFromIso keeps the device-local date and rejects invalid input', () => {
  assert.equal(localDateFromIso('2026-12-17T09:00:00-05:00').length, 10)
  assert.match(localDateFromIso('2026-12-17T09:00:00-05:00'), /^\d{4}-\d{2}-\d{2}$/)
  assert.equal(localDateFromIso('no-es-fecha'), null)
  assert.equal(localDateFromIso(null), null)
})

test('formatDateTime falls back to an em dash for invalid values', () => {
  assert.equal(formatDateTime('no-es-fecha'), '—')
  assert.ok(formatDateTime('2026-12-17T14:00:00Z').length > 1)
})
