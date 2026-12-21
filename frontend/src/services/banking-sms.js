import { Capacitor, registerPlugin } from '@capacitor/core'

// Puente al plugin nativo BankingSms (Android). En la SPA web o PWA el plugin
// no existe: todas las funciones devuelven un estado "no disponible" y la
// interfaz ofrece la alternativa manual, sin llamar jamás al plugin.
const BankingSms = registerPlugin('BankingSms')

export const isBankingSmsAvailable = () =>
  Capacitor.getPlatform() === 'android' && Capacitor.isPluginAvailable('BankingSms')

export async function getBankingSmsStatus() {
  if (!isBankingSmsAvailable()) return { available: false }
  return BankingSms.getStatus()
}

export async function requestBankingSmsReceivePermission() {
  if (!isBankingSmsAvailable()) return { available: false, granted: false }
  return BankingSms.requestReceivePermission()
}

export async function requestBankingSmsHistoryPermission() {
  if (!isBankingSmsAvailable()) return { available: false, granted: false }
  return BankingSms.requestHistoryPermission()
}

export async function configureBankingSms(options) {
  if (!isBankingSmsAvailable()) return { available: false }
  return BankingSms.configure(options)
}

export async function setBankingSmsEnabled(enabled) {
  if (!isBankingSmsAvailable()) return { available: false }
  return BankingSms.setEnabled({ enabled })
}

export async function importBankingSmsHistory(range) {
  if (!isBankingSmsAvailable()) return { available: false }
  return BankingSms.importHistory(range)
}

export async function discardPendingBankingSmsHistory() {
  if (!isBankingSmsAvailable()) return { available: false, removed: 0 }
  return BankingSms.discardPendingHistory()
}

export async function syncBankingSmsNow() {
  if (!isBankingSmsAvailable()) return { available: false }
  return BankingSms.syncNow()
}

export async function disconnectBankingSms() {
  if (!isBankingSmsAvailable()) return { available: false }
  return BankingSms.disconnect()
}

// Base del API para el worker nativo: la URL pública configurada en compilación
// o, si la app se sirve desde un servidor de desarrollo, el origen actual.
export const bankingSmsApiBaseUrl = () =>
  (Capacitor.isNativePlatform() && localStorage.getItem('nomia-api-server-url')) || window.location.origin
