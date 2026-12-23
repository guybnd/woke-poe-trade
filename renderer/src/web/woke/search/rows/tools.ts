// Ctrl+Space's Tools rows: every window of a tool that's switched on.
import { AppConfig } from '@/web/Config'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { registry } from '@/web/overlay/widget-registry'
import { ANALYTICS_TYPE } from '../../analytics/types'
import { MAP_MODS_TYPE } from '../../map-mods/widget'
import { MODULES, isWidgetTypeOn } from '../../modules'
import { ICON_TOOL_NAMES, iconFor, parseWidgetTitle } from '../../tab-bar/tools'
import type { ActionEntry } from '../entries'
import type { SearchProvider } from '../provider'
import { bestName, searchNamed } from '../search'

// Old names of tools folded into another: searching one finds the tool now.
const TOOL_ALIASES: Record<string, string[]> = {
  [MAP_MODS_TYPE]: ['Map check', 'Map planner'],
  [ANALYTICS_TYPE]: ['Session analytics', 'Session story', 'Death recap']
}

/** Rows found by their name or an alias. */
export const namedRows = (rows: ActionEntry[], q: string) => searchNamed(rows, q, e => bestName([e.name, ...(e.aliases ?? [])], q))

// `t`: the words of the app's language, for a widget named by a key.
export function toolRows (wm: WidgetManager, t: (key: string) => string): SearchProvider {
  const all = (): ActionEntry[] => wm.widgets.value
    .filter(w => !w.wmFlags.includes('menu::skip') && w.wmType !== 'item-search' && w.wmType !== 'settings' && isWidgetTypeOn(AppConfig(), w.wmType))
    .map(w => {
      const mod = MODULES.find(m => m.widgetTypes.includes(w.wmType))
      const spec = registry.widgets.find(c => c.widget.type === w.wmType)?.widget
      const name = parseWidgetTitle(w.wmTitle).title || ICON_TOOL_NAMES[w.wmType] || mod?.name || (spec?.trNameKey ? t(spec.trNameKey) : w.wmType)
      return {
        kind: 'tool',
        id: `t:${w.wmId}`,
        name,
        sub: 'Tool',
        icon: `fas ${iconFor(w.wmType)}`,
        about: mod?.description ?? '',
        aliases: TOOL_ALIASES[w.wmType],
        verb: 'Open',
        action: () => { wm.show(w.wmId) }
      }
    })
  return { id: 'tools', rows: q => ({ tools: namedRows(all(), q) }) }
}
