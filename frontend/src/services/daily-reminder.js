import { Capacitor, registerPlugin } from '@capacitor/core'

const DailyReminder = registerPlugin('DailyReminder')

export const isDailyReminderAvailable = () =>
  Capacitor.getPlatform() === 'android' && Capacitor.isPluginAvailable('DailyReminder')

export async function getDailyReminderStatus() {
  if (!isDailyReminderAvailable()) return { available: false, enabled: false, permissionGranted: false }
  return { available: true, ...(await DailyReminder.getStatus()) }
}

export async function requestDailyReminderPermission() {
  if (!isDailyReminderAvailable()) return { granted: false }
  return DailyReminder.requestPermission()
}

export async function setDailyReminderEnabled(enabled) {
  if (!isDailyReminderAvailable()) return { available: false, enabled: false }
  return DailyReminder.setEnabled({ enabled })
}

export async function getDailyReminderLaunchRoute() {
  if (!isDailyReminderAvailable()) return null
  const result = await DailyReminder.getLaunchRoute()
  return result?.route || null
}
