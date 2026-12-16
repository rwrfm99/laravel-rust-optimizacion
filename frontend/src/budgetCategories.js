import { parseCents } from './financialPlan.js'

export function budgetCategories({ catalog, budgets, transactions, lines, month }) {
  const expenses = catalog.filter(category => category.kind === 'expense')
  const byKey = new Map(expenses.map(category => [category.key, category.name]))
  const byName = new Map()

  // Historical budgets and movements store the category name. Plan lines store its key.
  function row(name) {
    if (!byName.has(name)) {
      byName.set(name, { name, icon: 'category', inCatalog: false, spent: 0, planned: null, limit: null })
    }
    return byName.get(name)
  }

  for (const category of expenses) {
    Object.assign(row(category.name), { icon: category.icon, inCatalog: true })
  }
  for (const budget of budgets) {
    if (budget.month === month) row(budget.category).limit = budget.amount_cents
  }
  for (const item of transactions) {
    if (item.kind === 'expense' && item.occurred_on.slice(0, 7) === month) {
      row(item.category).spent += item.amount_cents
    }
  }
  for (const line of lines ?? []) {
    if (line.month !== month || line.group === 'income' || line.group === 'savings') continue
    const name = byKey.get(line.category_key)
    if (!name) continue
    const category = row(name)
    category.planned = (category.planned ?? 0) + line.amount_cents
  }
  return Array.from(byName.values(), category => ({
    ...category,
    remaining: category.limit === null ? null : category.limit - category.spent
  }))
}

export function parseBudgetAmount(input) {
  const cents = parseCents(input)
  if (!cents) throw new Error('El límite debe ser mayor que cero.')
  return cents
}
