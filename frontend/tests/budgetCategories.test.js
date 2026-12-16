import { test } from 'node:test'
import assert from 'node:assert/strict'
import { budgetCategories, parseBudgetAmount } from '../src/budgetCategories.js'

const month = '2026-12'
const catalog = [
  { kind: 'expense', key: 'home', name: 'Casa', icon: 'home' },
  { kind: 'expense', key: 'food', name: 'Comida', icon: 'restaurant' },
  { kind: 'income', key: 'rent', name: 'Casa', icon: 'work' }
]

test('matches expenses by category name and plans by key for the same month', () => {
  const rows = budgetCategories({
    month, catalog,
    budgets: [
      { month, category: 'Casa', amount_cents: 12000 },
      { month: '2027-01', category: 'Casa', amount_cents: 20000 }
    ],
    transactions: [
      { kind: 'expense', occurred_on: '2026-12-01', category: 'Casa', amount_cents: 8201 },
      { kind: 'expense', occurred_on: '2026-12-31', category: 'Casa', amount_cents: 4000 },
      { kind: 'income', occurred_on: '2026-12-01', category: 'Casa', amount_cents: 9000 },
      { kind: 'expense', occurred_on: '2027-01-01', category: 'Casa', amount_cents: 300 }
    ],
    lines: [
      { month, group: 'living', category_key: 'home', amount_cents: 7000 },
      { month, group: 'debt', category_key: 'home', amount_cents: 2000 },
      { month, group: 'living', name: 'Casa', amount_cents: 3000 },
      { month, group: 'income', category_key: 'rent', amount_cents: 8500 },
      { month, group: 'savings', category_key: null, amount_cents: 1700 },
      { month: '2026-11', group: 'living', category_key: 'home', amount_cents: 100 }
    ]
  })
  assert.equal(rows.length, 2)
  assert.deepEqual(rows[0], {
    name: 'Casa', icon: 'home', inCatalog: true, spent: 12201, planned: 9000, limit: 12000, remaining: -201
  })
  assert.equal(rows[1].remaining, null)
  assert.equal(rows[1].planned, null)
})

test('keeps historical budgets visible if the catalog is incomplete or plan unavailable', () => {
  const [entry] = budgetCategories({
    month, catalog: [], lines: null,
    budgets: [{ month, category: 'Histórica', amount_cents: 2800 }],
    transactions: [{ kind: 'expense', occurred_on: '2026-12-01', category: 'Histórica', amount_cents: 2800 }]
  })
  assert.equal(entry.remaining, 0)
  assert.equal(entry.inCatalog, false)
  assert.equal(entry.planned, null)
})

test('reports spending without a limit separately from planned amounts', () => {
  const [home, food] = budgetCategories({
    month, catalog, budgets: [],
    lines: [{ month, group: 'living', category_key: 'food', amount_cents: 3200 }],
    transactions: [{ kind: 'expense', occurred_on: '2026-12-01', category: 'Casa', amount_cents: 100 }]
  })
  assert.equal(home.spent, 100)
  assert.equal(home.remaining, null)
  assert.equal(food.planned, 3200)
  assert.equal(food.spent, 0)
  assert.equal(food.limit, null)
})

test('validates positive limits in cents, including both decimal separators', () => {
  assert.equal(parseBudgetAmount(' 21,09 '), 2109)
  assert.equal(parseBudgetAmount('0.1'), 10)
  assert.equal(parseBudgetAmount('1000000000'), 100_000_000_000)
  for (const invalid of ['0', '0,00', '-5', '12.567', '3e2', '', '1000000000.01']) {
    assert.throws(() => parseBudgetAmount(invalid))
  }
})
