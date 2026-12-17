import { AR, AU, BR, CA, CH, CL, CN, CO, CU, DO, ES, GB, JP, MX, PE, US, UY, VE } from 'country-flag-icons/string/3x2'

const dataUri = svg => `data:image/svg+xml,${encodeURIComponent(svg)}`

// País de referencia para la bandera de cada moneda; las monedas añadidas a mano no llevan.
export const CURRENCY_FLAGS = {
  ARS: dataUri(AR),
  AUD: dataUri(AU),
  BRL: dataUri(BR),
  CAD: dataUri(CA),
  CHF: dataUri(CH),
  CLP: dataUri(CL),
  CNY: dataUri(CN),
  COP: dataUri(CO),
  CUP: dataUri(CU),
  DOP: dataUri(DO),
  EUR: dataUri(ES),
  GBP: dataUri(GB),
  JPY: dataUri(JP),
  MXN: dataUri(MX),
  PEN: dataUri(PE),
  USD: dataUri(US),
  UYU: dataUri(UY),
  VES: dataUri(VE),
}

export function currencyFlag(code) {
  return CURRENCY_FLAGS[code] || null
}
