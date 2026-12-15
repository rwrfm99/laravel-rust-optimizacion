// IDAE reports Spanish residential electricity consumption of 1,546 kWh per person in 2024.
export function estimateMonthlyConsumption(countryCode, occupants) {
  if (countryCode !== 'ES' || !Number.isInteger(occupants) || occupants < 1 || occupants > 100) return null
  return occupants * 1546 / 12
}

export function estimateMonthlyCost(consumption, rate, monthlyCharges = 0) {
  if (![consumption, rate, monthlyCharges].every(value => typeof value === 'number' && Number.isFinite(value) && value >= 0)) return null
  return consumption * rate + monthlyCharges
}
