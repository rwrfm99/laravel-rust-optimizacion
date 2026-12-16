export function localDate(date = new Date()) {
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`
}

export function loanStatus(loan, today = localDate()) {
  if (loan.remaining_cents <= 0) return { label: 'Pagado', tone: 'paid', days: null }
  if (!loan.due_on) return { label: 'Sin fecha de vencimiento', tone: 'pending', days: null }
  const days = Math.round((Date.parse(`${loan.due_on}T00:00:00Z`) - Date.parse(`${today}T00:00:00Z`)) / 86_400_000)
  if (days < 0) return { label: `Vencido hace ${-days} ${days === -1 ? 'día' : 'días'}`, tone: 'overdue', days }
  if (days === 0) return { label: 'Vence hoy', tone: 'soon', days }
  if (days <= 7) return { label: `Vence en ${days} ${days === 1 ? 'día' : 'días'}`, tone: 'soon', days }
  return { label: 'Pendiente', tone: 'pending', days }
}
