// PoE 2 day-one prices (PoE 1's loot-filter/day1-prices.ts, for PoE 2 1.0):
// until poe.ninja prices a new PoE 2 league, each item stands in at what it
// was worth over the last league's first three days, and an item that league
// never priced at its NeverSink 2 tier's middle price
// (scripts/gen-poe2-day1-prices.mjs). poe.ninja's own row for an item always
// wins; the stand-ins are marked (est) so the price check says it's an estimate.
import { poe2LeagueStart } from './league-dates'

export interface Day1Table2 {
  league: string
  made: string
  // Chaos per divine over the last league's first days.
  divineChaos: number
  // Prices in divines. est: 0 the last league's first days, 1 NeverSink tier estimate.
  items: Array<[type: string, name: string, variant: string, divines: number, est: 0 | 1]>
}

export type Est = 'day1' | 'tier'

export interface EstRow { name: string, variant?: string, chaos: number, est: Est }

// The table stands in for a new league's first week, as PoE 1's does, from
// its start date (league-dates.ts); a day before too, should the start hour
// be off. Not in the league it was read from, nor in one with no start date
// (Standard, an old league).
export const DAY1_DAYS2 = 7
export function day1Applies2 (league: string, tableLeague: string | undefined, now = Date.now(), startOf = poe2LeagueStart): boolean {
  const startedAt = startOf(league)
  if (!tableLeague || startedAt == null || league.replace(/^HC /, '') === tableLeague) return false
  return now >= startedAt - 86400e3 && now < startedAt + DAY1_DAYS2 * 86400e3
}

// The table is public/data/poe2/day1-prices.json, so a newer one (NeverSink 2's
// file for the new patch) reaches players with the live data download, no release.
let loading: Promise<Day1Table2 | null> | null = null
let watching = false
export async function loadDay1Table2 (league: string, now = Date.now()): Promise<Day1Table2 | null> {
  // Cheap check first: the table is only read in a new league's first week.
  if (poe2LeagueStart(league) == null) return null
  const { dataFileUrl, onSharedDataChange } = await import('@/web/woke/app/live-data')
  if (!watching) {
    watching = true
    onSharedDataChange(() => { loading = null })
  }
  loading ??= fetch(dataFileUrl('poe2/day1-prices.json'))
    .then(async res => res.ok ? await res.json() as Day1Table2 : null)
    .catch(() => null)
  const t = await loading
  // A failed read is tried again next time.
  if (!t) loading = null
  return t && day1Applies2(league, t.league, now) ? t : null
}

// The table's rows by type, priced at `chaosPerDivine`, leaving out every
// name and variant poe.ninja already prices (`has`).
export function day1Rows (table: Day1Table2, chaosPerDivine: number, has: (name: string, variant: string) => boolean): Map<string, EstRow[]> {
  const out = new Map<string, EstRow[]>()
  if (!(chaosPerDivine > 0)) return out
  for (const [type, name, variant, divines, est] of table.items) {
    if (!(divines > 0) || has(name, variant)) continue
    const chaos = Number((divines * chaosPerDivine).toPrecision(6))
    const row: EstRow = variant ? { name, variant, chaos, est: est ? 'tier' : 'day1' } : { name, chaos, est: est ? 'tier' : 'day1' }
    const list = out.get(type)
    if (list) list.push(row)
    else out.set(type, [row])
  }
  return out
}
