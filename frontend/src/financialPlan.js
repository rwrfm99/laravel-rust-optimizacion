export const PLAN_GROUPS = [
  { value: 'income', label: 'Ingresos', icon: 'south_west' },
  { value: 'living', label: 'Manutención', icon: 'home' },
  { value: 'debt', label: 'Deudas', icon: 'credit_card' },
  { value: 'remittance', label: 'Envíos familiares', icon: 'volunteer_activism' },
  { value: 'other', label: 'Otros gastos', icon: 'receipt_long' },
  { value: 'savings', label: 'Reserva de ahorro', icon: 'savings' }
]

export function summarizePlan(lines) {
  const totals = Object.fromEntries(PLAN_GROUPS.map(group => [group.value, 0]))
  for (const line of lines) if (Object.hasOwn(totals, line.group)) totals[line.group] += line.amount_cents
  const expenses = totals.living + totals.debt + totals.remittance + totals.other
  const target = expenses + totals.savings
  return { ...totals, expenses, target, available: totals.income - expenses, balance: totals.income - target, withoutDebt: totals.income - expenses + totals.debt }
}

export function monthlyActuals(transactions, month) {
  const totals = { income: 0, expense: 0 }
  for (const item of transactions) if (item.occurred_on.startsWith(month) && Object.hasOwn(totals, item.kind)) totals[item.kind] += item.amount_cents
  return totals
}

export function annualPlan(lines, year) {
  let cumulativeSavings = 0
  return Array.from({ length: 12 }, (_, index) => {
    const month = `${year}-${String(index + 1).padStart(2, '0')}`
    const entries = lines.filter(line => line.month === month)
    const totals = summarizePlan(entries)
    cumulativeSavings += totals.savings
    return { month, hasPlan: entries.length > 0, totals, cumulativeSavings }
  })
}
