import { parseCents } from './financialPlan.js'

export function localDate(date = new Date()) {
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`
}

export function loanStatus(loan, today = localDate()) {
  const debt = 'creditor' in loan
  if (loan.remaining_cents <= 0) return { label: debt ? 'Pagada' : 'Pagado', tone: 'paid', days: null }
  if (!loan.due_on) return { label: 'Sin fecha de vencimiento', tone: 'pending', days: null }
  const days = Math.round((Date.parse(`${loan.due_on}T00:00:00Z`) - Date.parse(`${today}T00:00:00Z`)) / 86_400_000)
  if (days < 0) return { label: `${debt ? 'Vencida' : 'Vencido'} hace ${-days} ${days === -1 ? 'día' : 'días'}`, tone: 'overdue', days }
  if (days === 0) return { label: 'Vence hoy', tone: 'soon', days }
  if (days <= 7) return { label: `Vence en ${days} ${days === 1 ? 'día' : 'días'}`, tone: 'soon', days }
  return { label: 'Pendiente', tone: 'pending', days }
}

function positiveCents(input) {
  const cents = parseCents(input)
  if (cents <= 0) throw new Error('Introduce un importe mayor que cero.')
  return cents
}

export function debtPayload(form, existing = null) {
  const creditor = form.person.trim()
  if (!creditor) throw new Error('Introduce el nombre del acreedor.')
  const date = existing?.occurred_on ?? form.occurred_on
  if (!date) throw new Error('Indica la fecha de la deuda.')
  if (!existing && date > localDate()) throw new Error('La fecha de la deuda no puede ser futura.')
  if (form.due_on && form.due_on < date) throw new Error('El vencimiento no puede ser anterior a la deuda.')
  const details = { creditor, due_on: form.due_on || null, notes: form.notes.trim() || null }
  if (existing) return details
  return { ...details, occurred_on: date, amount_cents: positiveCents(form.amount) }
}

export function paymentLimit(loan, existing = null) {
  if (!existing) return loan.remaining_cents
  return Math.max(0, loan.amount_cents - loan.paid_cents + existing.amount_cents)
}

export function paymentPayload(form, loan, existing = null) {
  const amount = positiveCents(form.amount)
  if (amount > paymentLimit(loan, existing)) throw new Error('El abono no puede superar el saldo pendiente.')
  if (!form.paid_on) throw new Error('Indica la fecha del abono.')
  if (form.paid_on < loan.occurred_on) throw new Error('La fecha del abono no puede ser anterior al registro.')
  if (form.paid_on > localDate()) throw new Error('La fecha del abono no puede ser futura.')
  return { amount_cents: amount, paid_on: form.paid_on, notes: form.notes.trim() || null }
}
