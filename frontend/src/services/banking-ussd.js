import { Capacitor, registerPlugin } from '@capacitor/core'

const BankingUssd = registerPlugin('BankingUssd')

export const isBankingUssdAvailable = () =>
  Capacitor.getPlatform() === 'android' && Capacitor.isPluginAvailable('BankingUssd')

export async function requestBankingUssdPermission() {
  if (!isBankingUssdAvailable()) return { granted: false }
  return BankingUssd.requestPermission()
}

export async function queryBankBalanceUssd() {
  if (!isBankingUssdAvailable()) throw new Error('La consulta por USSD solo está disponible en Android.')
  return BankingUssd.queryBalance()
}

export async function authenticateBankUssd(bankCode) {
  if (!isBankingUssdAvailable()) throw new Error('La autenticación por USSD solo está disponible en Android.')
  return BankingUssd.authenticate({ bankCode })
}
