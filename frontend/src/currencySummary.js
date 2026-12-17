export function currencyTotals(transactions, month, code) {
  const totals = { income: 0, expense: 0, missing: 0 }
  for (const item of transactions) {
    if (!item.occurred_on.startsWith(month) || !['income', 'expense'].includes(item.kind)) continue
    const value = (item.equivalents || []).find(entry => entry.currency === code)?.amount_cents
      ?? (item.original_currency === code ? item.original_amount_cents : null)
    if (value == null) totals.missing++
    else totals[item.kind] += value
  }
  return totals
}
