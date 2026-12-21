import { Capacitor, registerPlugin } from '@capacitor/core'

const NativeApi = registerPlugin('NativeApi')

export function isNativeApiAvailable() {
  return Capacitor.getPlatform() === 'android' && Capacitor.isPluginAvailable('NativeApi')
}

export async function nativeApiRequest(url, options = {}) {
  return NativeApi.request({
    url,
    method: options.method || 'GET',
    body: options.body,
    headers: options.headers || {}
  })
}
