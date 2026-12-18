// Etiquetas y formatos de la sincronización PAGOxMOVIL. Funciones puras,
// probadas con node --test en frontend/tests.

export const OPERATIONS = {
  balance_snapshot: { label: 'Consulta de saldo', kind: 'balance' },
  transfer_received: { label: 'Transferencia recibida', kind: 'income' },
  transfer_sent: { label: 'Transferencia enviada', kind: 'expense' },
  service_payment: { label: 'Pago de servicio o compra', kind: 'expense' },
  mobile_plan_payment: { label: 'Compra de plan móvil', kind: 'expense' },
  atm_withdrawal: { label: 'Extracción de efectivo', kind: 'expense' },
  refund: { label: 'Devolución o reverso', kind: 'income' }
}

export const STATUSES = {
  pending_review: { label: 'Pendiente de revisión', color: 'warning', icon: 'hourglass_empty' },
  accepted: { label: 'Aceptada', color: 'positive', icon: 'check_circle' },
  duplicate: { label: 'Duplicada', color: 'grey', icon: 'content_copy' },
  rejected: { label: 'Descartada', color: 'negative', icon: 'cancel' }
}

export const SOURCES = {
  android_sms: 'SMS nuevo',
  android_sms_history: 'Historial importado'
}

export function operationLabel(operation) {
  return OPERATIONS[operation]?.label || 'Operación no reconocida'
}

export function operationKind(operation) {
  return OPERATIONS[operation]?.kind || null
}

export function statusInfo(status) {
  return STATUSES[status] || { label: status, color: 'grey', icon: 'help' }
}

export function sourceLabel(source) {
  return SOURCES[source] || source
}

export function money(cents, currency) {
  return `${currency} ${(cents / 100).toLocaleString('es-ES', {
    minimumFractionDigits: 2,
    maximumFractionDigits: 2
  })}`
}

// Fecha local (dispositivo) de un ISO-8601, para prellenar la fecha del
// movimiento sin inventar una fecha de operación cuando el SMS no la trae.
export function localDateFromIso(iso) {
  if (typeof iso !== 'string' || !iso) return null
  const date = new Date(iso)
  if (Number.isNaN(date.getTime())) return null
  const pad = value => String(value).padStart(2, '0')
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`
}

export function formatDateTime(iso) {
  if (typeof iso !== 'string' || !iso) return '—'
  const date = new Date(iso)
  if (Number.isNaN(date.getTime())) return '—'
  return date.toLocaleString('es-ES', { dateStyle: 'short', timeStyle: 'short' })
}
