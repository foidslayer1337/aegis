import { normalize, type Rules } from './alerts.ts'
import { validSettings } from './model.ts'

export const backupSchema = 'aegis.settings.v1'
export const maxBackup = 8192
export type Settings = ReturnType<typeof validSettings>
export type Backup = {schema: typeof backupSchema; settings: Settings; alerts: Rules}

export function pack(settings: Settings, alerts: Rules): Backup {
  return {
    schema: backupSchema, settings: validSettings(settings),
    alerts: normalize({...alerts,mutedUntil:0})
  }
}

export function unpack(raw: string): Backup {
  if(raw.length > maxBackup)throw new Error('size')
  const parsed = JSON.parse(raw)
  if(parsed?.schema !== backupSchema || !parsed.settings || !parsed.alerts ||
    typeof parsed.settings !== 'object' || Array.isArray(parsed.settings) ||
    typeof parsed.alerts !== 'object' || Array.isArray(parsed.alerts))throw new Error('format')
  return pack(parsed.settings,parsed.alerts)
}
