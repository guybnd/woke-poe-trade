// The other names a tool goes by, for the search of All tools. Apart from
// tools.ts, which has no part of the dock in it.
import { MODULES } from '@/web/woke/modules'
import { DOCK_LIST_NAMES, DOCK_NAMES } from '../dock/dock'

/** What a tool goes by besides the name All tools shows for it. */
export interface OtherNames {
  own: string[]
  // Its page in Settings, where that holds several tools ("Market & flips").
  page?: string
}

/** Its names on the Settings switches and the Hotkeys page (one module name), on the
 * icon row, and of its page in Settings. `pages`: this game's, by the names shown. */
export function otherToolNames (wmType: string, pages: Array<{ name: string, widgets?: string[] }>): OtherNames {
  const mods = MODULES.filter(m => m.widgetTypes.includes(wmType))
  const page = pages.find(p => p.widgets?.includes(wmType))
  const alone = page?.widgets?.length === 1
  const own = [...mods.map(m => m.name), ...mods.map(m => DOCK_NAMES[m.id] ?? DOCK_LIST_NAMES[m.id]), alone ? page.name : undefined]
  return { own: [...new Set(own.filter((n): n is string => !!n))], page: alone ? undefined : page?.name }
}
