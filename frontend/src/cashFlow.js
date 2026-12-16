// Las fechas de movimientos son días civiles (AAAA-MM-DD), no instantes UTC.
export function cashFlowDays(transactions, month, months = 1) {
  const [year, number] = month.split('-').map(Number)
  const start = new Date(0)
  start.setFullYear(year, number - months, 1)
  start.setHours(12, 0, 0, 0)
  const end = new Date(0)
  end.setFullYear(year, number, 1)
  end.setHours(12, 0, 0, 0)
  const grouped = new Map()
  for (const transaction of transactions) {
    if (!['income', 'expense'].includes(transaction.kind)) continue
    const date = transaction.occurred_on
    if (!grouped.has(date)) grouped.set(date, { incomes: [], expenses: [], income: 0, expense: 0 })
    const entry = grouped.get(date)
    if (transaction.kind === 'income') {
      entry.incomes.push(transaction)
      entry.income += transaction.amount_cents
    } else {
      entry.expenses.push(transaction)
      entry.expense += transaction.amount_cents
    }
  }
  const result = []
  let balance = 0
  for (const date = new Date(start); date < end; date.setDate(date.getDate() + 1)) {
    const key = `${String(date.getFullYear()).padStart(4, '0')}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`
    const entry = grouped.get(key) || { incomes: [], expenses: [], income: 0, expense: 0 }
    balance += entry.income - entry.expense
    result.push({ date: key, ...entry, balance })
  }
  return result
}

// Tangentes horizontales entre puntos: curvas suaves sin sobrepasar los datos.
export function smoothCashPath(points) {
  if (!points.length) return ''
  return points.slice(1).reduce((path, point, index) => {
    const previous = points[index]
    const middle = (previous.x + point.x) / 2
    return `${path} C ${middle} ${previous.y}, ${middle} ${point.y}, ${point.x} ${point.y}`
  }, `M ${points[0].x} ${points[0].y}`)
}

