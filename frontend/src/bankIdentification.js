// Los códigos de banco de las tarjetas RED ocupan las posiciones 5 a 8.
export function identifyCubanBank(prefix) {
  if (!/^92\d{6}$/.test(prefix)) return null
  return { '0699': 'BANDEC', '1299': 'BPA', '9598': 'BANMET' }[prefix.slice(4, 8)] ?? null
}
