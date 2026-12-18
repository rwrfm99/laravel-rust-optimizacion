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

export function balanceBeforeMonth(transactions, month) {
  const totals = monthlyActuals(transactions.filter(item => item.occurred_on.slice(0, 7) < month), '')
  return totals.income - totals.expense
}

// Los pagos pasados reducen el saldo; las cuotas futuras son estimaciones, no pagos.
export function financingPlan(financings, month, todayMonth, currency) {
  const toIndex = value => Number(value.slice(0, 4)) * 12 + Number(value.slice(5, 7)) - 1
  const target = toIndex(month), now = toIndex(todayMonth)
  return financings.flatMap(item => {
    const start = toIndex((item.first_payment_on || item.occurred_on).slice(0, 7))
    if (item.currency !== currency || !item.monthly_payment_cents || target < start) return []
    const actualByMonth = new Map()
    for (const payment of item.payments || []) {
      const index = toIndex(payment.paid_on.slice(0, 7))
      actualByMonth.set(index, (actualByMonth.get(index) || 0) + payment.amount_cents)
    }
    let remaining = item.amount_cents
    // Los anticipos anteriores al inicio también reducen la deuda.
    for (const [index, paid] of actualByMonth) if (index < start) remaining -= paid
    let planned = 0, paidThisMonth = 0
    for (let index = start; index <= target && remaining > 0; index++) {
      const paid = actualByMonth.get(index) || 0
      const amount = Math.min(item.monthly_payment_cents, remaining)
      if (index === target) { planned = amount; paidThisMonth = paid; break }
      remaining -= index < now ? paid : Math.max(paid, amount)
    }
    return planned > 0 ? [{ id: item.id, description: item.description, category_key: item.category_key, amount_cents: planned, paidThisMonth }] : []
  })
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
