// The night so far, or the last one, from Session story.
import { formatChaos, formatClock, formatDuration, formatSigned } from '../../ui/format'
import { ANALYTICS_TYPE } from '../../analytics/types'
import { bestItem, outOfMapsRows } from '../../session-story/story'
import type { NightStory } from '../../session-story/story'
import { runIsItem, runItemName, tierText, usualMapMs } from '../../session-story/map-log'
import type { MapRecord } from '../../shared/map-history'
import type { Lookup, LookupRow } from './types'
import { isSkippedArea } from '../../shared/skip-areas'
import { nightRateMs, playedMs } from '../../session-story/night-rate'
import { MIN_NIGHT_RATE_MS, ratePerHour } from '../../shared/per-hour'
import type { RateTime } from '../../shared/rate-time'
import { gameIcon } from '../../ui/game-icons'
import { NIGHT_ART } from '../../modules'

const WORDS = ['this session', 'tonight', 'last night', 'session story', 'session summary', 'night']

// Typed in full up to at least the first word: "ton" stays an item search.
function wanted (query: string): boolean {
  const q = query.trim().toLowerCase().replace(/\s+/g, ' ')
  return WORDS.some(p => p.startsWith(q) && q.length >= Math.min(p.split(' ')[0].length, 5))
}

function signed (chaos: number, divine: number | null): string {
  return formatSigned(chaos, x => formatChaos(x, divine))
}

// AFK left out, as on the night card.
const played = playedMs

function rows (s: NightStory, time: RateTime): LookupRow[] {
  const out: LookupRow[] = [
    { label: 'Played', value: formatDuration(played(s)) },
    { label: 'Maps', value: String(s.maps.length) }
  ]
  if (s.profitChaos != null) out.push({ label: 'Profit', value: signed(s.profitChaos, s.divine) })
  if (s.best) out.push({ label: 'Best drop', value: `${s.best.name} · ${formatChaos(s.best.chaos, s.divine)}`, item: { name: bestItem(s.best) } })
  if (s.maps.length) out.push({ label: 'Average map', value: formatClock(s.mapMs / s.maps.length) })
  // The time the Per hour setting counts, as on the night card.
  const mapsPerHour = ratePerHour(s.maps.length, nightRateMs(s, time), MIN_NIGHT_RATE_MS)
  if (mapsPerHour) out.push({ label: 'Maps per hour', value: mapsPerHour.toFixed(1) })
  for (const l of s.levelUps ?? []) out.push({ label: s.levelUps!.length > 1 ? l.char : 'Level', value: `${l.from} → ${l.to}` })
  out.push({ label: 'Deaths', value: String(s.deathsAt.length) })
  for (const r of outOfMapsRows(s)) out.push({ label: r.label, value: formatDuration(r.ms) })
  if ((s.afkMs ?? 0) >= 60_000) out.push({ label: 'AFK', value: formatDuration(s.afkMs!) })
  if (s.longestBreakMs && s.longestBreakMs >= 60_000) out.push({ label: 'Longest break', value: formatClock(s.longestBreakMs) })
  return out
}

// `live`: the night still going; `last`: the newest finished one.
// `time`: the Per hour setting (shared/rate-time.ts).
export function sessionStoryLookup (live: NightStory | null, last: NightStory | null, time: RateTime = 'play'): Lookup {
  return (query, ctx) => {
    const s = live ?? last
    if (!s || !wanted(query)) return []
    const when = new Date(s.startedAt).toLocaleDateString([], { weekday: 'short', day: 'numeric', month: 'short' })
    return [{
      id: 'answer:session-story',
      group: 'Answer',
      name: live ? 'This session' : `Session of ${when}`,
      sub: `${formatDuration(played(s))} · ${s.maps.length} ${s.maps.length === 1 ? 'map' : 'maps'}${s.profitChaos != null ? ` · ${signed(s.profitChaos, s.divine)}` : ''}`,
      icon: gameIcon(NIGHT_ART) ?? 'fas fa-moon',
      sections: [{ rows: rows(s, time) }],
      // Session analytics holds tonight and Map history: only offered while it's on.
      actions: ctx.tools.has(ANALYTICS_TYPE) ? [{ label: 'Open Session analytics', open: { tool: ANALYTICS_TYPE, id: 'history' } }] : []
    }]
  }
}

const MAP_WORDS = ['maps', 'last maps', 'map history', 'map times']

// The last maps you ran, from Session story's map history.
export function mapsLookup (all: readonly MapRecord[]): Lookup {
  return (query, ctx) => {
    // Vaults saved before they were skipped don't count.
    const maps = all.filter(m => !isSkippedArea(m.name))
    const q = query.trim().toLowerCase().replace(/\s+/g, ' ')
    if (!maps.length || !MAP_WORDS.some(w => w.startsWith(q) && q.length >= 4)) return []
    const last = maps.slice(0, 8)
    // Map history lives in Session analytics: its buttons only while that's on.
    const history = ctx.tools.has(ANALYTICS_TYPE)
    const usual = usualMapMs(maps)
    return [{
      id: 'answer:map-history',
      group: 'Answer',
      name: `Last maps${usual != null ? `: average ${formatClock(usual)}` : ''}`,
      // The recent list holds your last 20 maps, whenever you ran them.
      sub: `Your last ${maps.length} ${maps.length === 1 ? 'map' : 'maps'}`,
      icon: 'fas fa-map',
      sections: [{
        rows: last.map(m => ({
          label: `${m.name} ${tierText(m.areaLevel, m.name)}`,
          // A PoE 2 league castle is no item: no item tooltip to price it.
          ...(runIsItem(m) ? { item: { name: runItemName(m) } } : {}),
          value: [formatClock(m.mapMs), m.deaths ? `${m.deaths} ${m.deaths === 1 ? 'death' : 'deaths'}` : '', m.npcs.join(', ')].filter(Boolean).join(' · '),
          // Opens Map history at that map's row.
          ...(history ? { action: { label: 'Show', open: { tool: ANALYTICS_TYPE, id: `map:${m.enteredAt}` } } } : {})
        }))
      }],
      actions: history ? [{ label: 'Open Map history', open: { tool: ANALYTICS_TYPE, id: 'history' } }] : []
    }]
  }
}
