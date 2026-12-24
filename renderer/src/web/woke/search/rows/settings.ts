// Ctrl+Space's Settings rows: a page of the settings window, or one setting on it.
import { isPoe2Data } from '@/assets/data'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { PAGES, descriptionOf, nameOf, pageInGame } from '../../settings/pages'
import type { ActionEntry } from '../entries'
import type { SearchProvider } from '../provider'
import { settingsHits } from '../settings-index'

/** Opens the settings window on a page, and on a setting there. */
export function openSettings (wm: WidgetManager, page?: string, find?: string) {
  const settings = wm.widgets.value.find(w => w.wmType === 'settings')
  if (!settings) return
  if (page) wm.setFlag(settings.wmId, `settings::page=${page}`, true)
  if (find) wm.setFlag(settings.wmId, `settings::find=${find}`, true)
  wm.show(settings.wmId)
}

export function settingEntries (wm: WidgetManager, q: string): ActionEntry[] {
  const game = isPoe2Data() ? 'poe2' : 'poe1'
  return settingsHits(PAGES.filter(pageInGame), q, game).map(hit => ({
    kind: 'setting',
    id: hit.id,
    name: hit.name,
    sub: hit.sub,
    icon: hit.label ? 'fas fa-sliders' : 'fas fa-cog',
    about: hit.label
      ? `${hit.label}, on the ${nameOf(hit.page!, game)} page in Settings.`
      : hit.page ? `The ${nameOf(hit.page, game)} page in Settings. ${descriptionOf(hit.page, game)}` : 'The settings window, where you left it.',
    verb: hit.label ? 'Go to the setting' : 'Open settings',
    action: () => { openSettings(wm, hit.page?.id, hit.label ?? undefined) }
  }))
}

export const settingRows = (wm: WidgetManager): SearchProvider => ({
  id: 'settings',
  rows: q => ({ rest: [{ label: 'Settings', entries: settingEntries(wm, q) }] })
})
