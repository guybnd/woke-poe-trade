// Sessions: its window's config, and what it takes over from the two tools it
// replaced. No Vue components here: Config.ts imports this file.
import { popupAnchor } from '../ui/window-anchor'
import { ANALYTICS_TYPE } from './types'
import type { AnalyticsWidget } from './types'

// Placed for everyone, hidden: it records your maps and deaths from the start.
export function initAnalyticsWidget (wmId: number): AnalyticsWidget {
  return {
    wmId,
    wmType: ANALYTICS_TYPE,
    wmTitle: 'Sessions',
    wmWants: 'hide',
    wmZorder: null,
    wmFlags: ['invisible-on-blur'],
    anchor: popupAnchor(),
    unit: 'div',
    range: 'league',
    bosses: true
  }
}

const MODULE = 'session-analytics'
// Session story recorded the sessions and maps, Death recap the deaths.
const FOLDED = [
  { type: 'woke-session-story', id: 'session-story' },
  { type: 'woke-death-recap', id: 'death-recap' }
]

interface OldConfig {
  widgets: Array<{ wmType: string, wmTitle?: string, skipAreas?: string[], historySkipped?: boolean }>
  woke?: { off: string[], dock?: { hidden?: string[], noPeek?: string[], dismissed?: Record<string, number> } }
}

// Session story and Death recap became part of Sessions. Their windows leave
// the config (and with them the close key, which would count as taken), and
// Sessions is on when any of the three was in use.
export function foldIntoSessions (config: OldConfig): void {
  // The window's old default title. One you typed stays.
  for (const w of config.widgets) if (w.wmType === ANALYTICS_TYPE && w.wmTitle === 'Session analytics') w.wmTitle = 'Sessions'
  const woke = config.woke
  const old = config.widgets.filter(w => FOLDED.some(f => f.type === w.wmType))
  if (old.length) {
    const used = (type: string, id: string) => config.widgets.some(w => w.wmType === type) && !woke?.off.includes(id)
    const on = used(ANALYTICS_TYPE, MODULE) || FOLDED.some(f => used(f.type, f.id))
    if (woke) woke.off = [...woke.off.filter(id => id !== MODULE), ...(on ? [] : [MODULE])]
    config.widgets = config.widgets.filter(w => !old.includes(w))
    let sessions = config.widgets.find(w => w.wmType === ANALYTICS_TYPE)
    if (!sessions) {
      const ids = ([...config.widgets, ...old] as unknown as Array<{ wmId: number }>).map(w => w.wmId)
      sessions = initAnalyticsWidget(Math.max(0, ...ids) + 1) as OldConfig['widgets'][number]
      config.widgets.push(sessions)
    }
    const story = old.find(w => w.wmType === FOLDED[0].type)
    // The toolbar: Session story's pin is Sessions' now.
    const id = (w: unknown) => (w as { wmId: number }).wmId
    const rail = config.widgets.find(w => w.wmType === 'menu') as { pinned?: number[], labels?: Record<number, string> } | undefined
    if (rail?.pinned) {
      const to = id(sessions)
      const gone = new Set(old.map(id))
      rail.pinned = [...new Set(rail.pinned.map(n => story && n === id(story) ? to : n))].filter(n => !gone.has(n))
    }
    for (const w of old) delete rail?.labels?.[id(w)]
    if (story?.skipAreas) sessions.skipAreas ??= story.skipAreas
    if (story?.historySkipped) sessions.historySkipped ??= true
  }
  if (!woke) return
  woke.off = woke.off.filter(id => !FOLDED.some(f => f.id === id))
  // The icon row: Session story's icon is the Sessions icon now.
  const dock = woke.dock
  if (!dock) return
  const icons = (list: string[]) => [...new Set(list.filter(id => id !== 'death-recap').map(id => id === 'session-story' ? MODULE : id))]
  if (dock.hidden) dock.hidden = icons(dock.hidden)
  // It has no message lines any more, so nothing of theirs is left to switch off.
  if (dock.noPeek) dock.noPeek = dock.noPeek.filter(id => !FOLDED.some(f => f.id === id))
  if (dock.dismissed) {
    const story = dock.dismissed['session-story']
    delete dock.dismissed['session-story']
    delete dock.dismissed['death-recap']
    if (story != null) dock.dismissed[MODULE] = story
  }
}
