// Session analytics in PoE 2's Ctrl+Space, a provider (registry.ts): "profit",
// "per hour" or "per map" for this session's profit, per hour and per map,
// from what you sold during it (analytics/poe2/sales-income.ts: PoE 2 has no
// stash reads). The night is Session story's, as on the night card.
import { formatChaos, formatDuration } from '../../ui/format'
import { ANALYTICS_TYPE } from '../../analytics/types'
import { useSalesIncome } from '../../analytics/poe2/sales-income'
import { useNights } from '../../session-story/store'
import { nightRateMs, playedMs } from '../../session-story/night-rate'
import { rateTime } from '../../shared/rate-time-now'
import type { NightStory } from '../../session-story/story'
import type { SalesProfit } from '../../analytics/poe2/sales-income'
import type { Lookup, LookupRow } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

const WORDS = ['profit', 'per hour', 'per map', 'profit per hour', 'profit per map', 'session analytics', 'income']

// Typed in full up to the first word's first four letters: "pro" stays an item search.
export function wanted (query: string): boolean {
  const q = query.trim().toLowerCase().replace(/\s+/g, ' ')
  return q.length >= 4 && WORDS.some(w => w.startsWith(q))
}

// Below this the per hour swings too much to show (the night card's rule).
const MIN_HOURS = 0.25

export function profitRows (s: NightStory, p: SalesProfit | null, rateMs: number): LookupRow[] {
  const hours = rateMs / 3_600_000
  const rows: LookupRow[] = []
  if (p) {
    rows.push({ label: 'Sold', chaos: p.chaos, note: `${p.sessions} ${p.sessions === 1 ? 'sale' : 'sales'}` })
    rows.push(hours >= MIN_HOURS ? { label: 'Per hour', chaos: p.chaos / hours } : { label: 'Per hour', value: 'under 15 min played', dim: true })
    rows.push(s.maps.length ? { label: 'Per map', chaos: p.chaos / s.maps.length } : { label: 'Per map', value: 'no maps yet', dim: true })
    if (p.unpriced) rows.push({ label: 'Without a price', value: `${p.unpriced} left out`, dim: true })
  } else {
    rows.push({ label: 'Sold', value: 'nothing yet', dim: true })
  }
  rows.push({ label: 'Played', value: formatDuration(playedMs(s)) })
  rows.push({ label: 'Maps', value: String(s.maps.length) })
  return rows
}

export function sessionProfitLookup (live: NightStory | null, last: NightStory | null, profitOf: (s: NightStory, now: number) => SalesProfit | null): Lookup {
  return (query, ctx) => {
    const s = live ?? last
    if (!s || !wanted(query)) return []
    const p = profitOf(s, ctx.now)
    const money = (c: number) => formatChaos(c, ctx.divine)
    const time = rateTime()
    const hours = nightRateMs(s, time) / 3_600_000
    const perHour = p && hours >= MIN_HOURS ? p.chaos / hours : null
    return [{
      id: 'answer:session-profit',
      group: 'Answer',
      name: live ? 'This session: profit' : 'Last session: profit',
      sub: p ? `${money(p.chaos)} sold${perHour != null ? ` · ${money(perHour)}/h` : ''}${s.maps.length ? ` · ${money(p.chaos / s.maps.length)} per map` : ''}` : 'Nothing sold yet',
      icon: 'fas fa-chart-bar',
      sections: [
        { rows: profitRows(s, p, nightRateMs(s, time)) },
        { text: ['From your sales on the trade site: PoE 2 has no stash reads, so what you sold stands in for your loot.'] }
      ],
      actions: ctx.tools.has(ANALYTICS_TYPE) ? [{ label: 'Open Session analytics', open: { tool: ANALYTICS_TYPE, id: 'history' } }] : []
    }]
  }
}

let asked = false
function lookup (): Lookup {
  const store = useNights()
  // Once: Session story loads them too while it's on.
  if (!asked) { asked = true; store.load().catch(() => {}) }
  const income = useSalesIncome()
  const live = store.live.value
  const last = store.nights.value[0] ?? null
  const profitOf = (s: NightStory, now: number) => {
    // The night after it: none for the live one or the newest saved one.
    const next = s === live || !live ? null : live.startedAt
    return income.nightProfit(s, next, s === live ? now : null)
  }
  const inner = sessionProfitLookup(live, last, profitOf)
  return (query, ctx) => {
    // Session analytics off: no answer, as its other answers.
    if (!ctx.tools.has(ANALYTICS_TYPE)) return []
    return inner(query, ctx)
  }
}

export const provider: Poe2SearchProvider = {
  id: 'session-profit',
  lookup
}
