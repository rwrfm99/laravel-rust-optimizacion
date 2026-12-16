export const PLAN_GROUPS = [
  { value: 'income', label: 'Ingresos', icon: 'south_west', kind: 'income' },
  { value: 'living', label: 'Manutención', icon: 'home', kind: 'expense' },
  { value: 'debt', label: 'Deudas', icon: 'credit_card', kind: 'expense' },
  { value: 'remittance', label: 'Envíos familiares', icon: 'volunteer_activism', kind: 'expense' },
  { value: 'other', label: 'Otros gastos', icon: 'receipt_long', kind: 'expense' },
  { value: 'savings', label: 'Reserva de ahorro', icon: 'savings', kind: null }
]

export function parseCents(input) {
  const match = String(input).trim().match(/^(\d{1,10})(?:[.,](\d{1,2}))?$/)
  if (!match) throw new Error('Introduce un importe válido con hasta dos decimales.')
  const amount = Number(match[1]) * 100 + Number((match[2] || '').padEnd(2, '0'))
  if (amount > 100_000_000_000) throw new Error('El importe supera el máximo permitido.')
  return amount
}

export function planCategories(catalog, group) {
  const kind = PLAN_GROUPS.find(option => option.value === group)?.kind
  return kind ? catalog.filter(category => category.kind === kind) : []
}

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
