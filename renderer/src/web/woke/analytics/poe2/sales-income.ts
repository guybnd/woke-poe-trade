// Session analytics in PoE 2: profit from your sales (WOKEPOET brief 19).
// PoE 2 has no stash reader (the character window ignores realm=poe2), so the
// stash reads that give PoE 1 its profit don't exist. What you sold on the
// trade site (trade2 history, Net worth's sales file) stands in for them: a
// session's profit is what sold during it, and Map history shows the sales
// between maps where PoE 1 shows its stash reads. Loaded with import() only
// when gameProfile().income is 'sales'.
import { computed, watch } from 'vue'
import { createGlobalState } from '@vueuse/core'
import { useLeagues } from '@/web/background/Leagues'
import { loadSales, rates, salesReply } from '../../net-worth/sales-store'
import { saleChaos } from '../../net-worth/sales'
import type { Rates, Sale } from '../../net-worth/sales'
import { lineOutDoc, loadLineOut, outIdsOf } from '../../net-worth/line-out-store'
import { NIGHT_GAP_MS } from '../../session-story/story'
import type { NightStory } from '../../session-story/story'
import type { IncomeRow } from '../../session-story/income'
import type { MapRecord } from '../../session-story/map-log'

// A session's profit as the night card shows it (NightCard's `farm`).
export interface SalesProfit {
  chaos: number
  // Sales counted (priced and not left out).
  sessions: number
  // Sales with no price (a currency poe.ninja has no rate for): not counted.
  unpriced: number
  from: string
  perMap: true
}

interface Priced { at: number, chaos: number | null }

function priced (list: readonly Sale[], r: Rates, out: ReadonlySet<string>): Priced[] {
  return list.filter(s => !out.has(s.id)).map(s => ({ at: s.at, chaos: saleChaos(s, r) }))
}

// The sales that count for a night: from its start until it's over (15
// minutes after its last log line, as Net worth's reads count) or the next
// night starts, whichever is first. The live night counts up to its last log
// line, the same span its per hour divides by.
export function nightWindow (night: Pick<NightStory, 'startedAt' | 'endedAt'>, nextStartedAt: number | null, live: boolean): [number, number] {
  let to = live ? night.endedAt + 1 : night.endedAt + NIGHT_GAP_MS
  if (nextStartedAt != null) to = Math.min(to, nextStartedAt)
  return [night.startedAt, to]
}

export function salesProfit (list: readonly Priced[], from: number, to: number): SalesProfit | null {
  let chaos = 0
  let count = 0
  let unpriced = 0
  for (const s of list) {
    if (s.at < from || s.at >= to) continue
    if (s.chaos == null) unpriced++
    else { chaos += s.chaos; count++ }
  }
  if (!count && !unpriced) return null
  const many = (n: number) => `${n} ${n === 1 ? 'sale' : 'sales'}`
  const from_ = `From your sales on the trade site: ${many(count)} during this session${unpriced ? `, ${unpriced} without a price left out` : ''}.\nPoE 2 has no stash reads, so what you sold stands in for your loot.`
  return { chaos, sessions: count, unpriced, from: from_, perMap: true }
}

// Map history's income rows: the sales between two maps as one row, where
// PoE 1 shows a stash read. A row says what sold since the row before and
// which maps that covers. No per hour on a row: when an item sells isn't
// when you played for it.
export function salesRows (list: readonly Priced[], maps: readonly Pick<MapRecord, 'enteredAt' | 'leftAt'>[]): IncomeRow[] {
  const entries = maps.map(m => m.enteredAt).sort((a, b) => a - b)
  // Sales before the first map listed belong to maps outside the list (an
  // earlier day, another range): left out, or one row would add them all up.
  const first = entries[0]
  if (first == null) return []
  // The stretch a sale falls in: after the last map you entered before it.
  const stretchOf = (at: number) => {
    let lo = 0
    let hi = entries.length
    while (lo < hi) {
      const mid = (lo + hi) >> 1
      if (entries[mid] <= at) lo = mid + 1
      else hi = mid
    }
    return lo
  }
  const groups = new Map<number, { at: number, chaos: number, count: number, unpriced: number }>()
  for (const s of list) {
    if (s.at < first) continue
    const k = stretchOf(s.at)
    const g = groups.get(k) ?? { at: s.at, chaos: 0, count: 0, unpriced: 0 }
    g.at = Math.max(g.at, s.at)
    if (s.chaos == null) g.unpriced++
    else { g.chaos += s.chaos; g.count++ }
    groups.set(k, g)
  }
  const rows: IncomeRow[] = []
  let since: number | null = null
  for (const g of [...groups.values()].sort((a, b) => a.at - b.at)) {
    const from = since
    rows.push({
      at: g.at,
      since: from,
      chaos: g.chaos,
      rate: null,
      spent: 0,
      purchase: false,
      maps: from == null ? 0 : maps.filter(m => m.leftAt > from && m.leftAt <= g.at).length,
      perHour: null,
      sales: g.count + g.unpriced,
      unpriced: g.unpriced
    })
    since = g.at
  }
  return rows.reverse()
}

// The maps that count with one league's sales: that league's, and maps saved
// before leagues were noted.
export function leagueMaps<M extends Pick<MapRecord, 'league'>> (maps: readonly M[], league: string | null): M[] {
  return maps.filter(m => !m.league || m.league === league)
}

export const useSalesIncome = createGlobalState(() => {
  const leagues = useLeagues()
  const league = computed(() => leagues.selectedId.value ?? null)
  // The file main keeps (no site call): main reads the site quietly when you
  // enter your hideout and tells the store.
  watch(league, (l) => {
    loadSales(l).catch(() => {})
    if (l) loadLineOut(l).catch(() => {})
  }, { immediate: true })
  // Net worth's window shares the sales store and may load another league's
  // file: only this league's sales count.
  const list = computed(() => {
    const r = salesReply.value
    return r && r.league === league.value ? priced(r.sales, rates.value, outIdsOf(lineOutDoc.value, league.value, 'sale')) : []
  })

  function nightProfit (night: Pick<NightStory, 'startedAt' | 'endedAt'>, nextStartedAt: number | null, live = false): SalesProfit | null {
    const [from, to] = nightWindow(night, nextStartedAt, live)
    return salesProfit(list.value, from, to)
  }
  // Only this league's maps: the sales are this league's (the trade site's
  // history is read one league at a time), so on Map history's All range
  // another league's maps would split the rows and pad their map counts.
  // Maps saved before leagues were noted count as this one.
  function rows (maps: readonly MapRecord[]): IncomeRow[] {
    return salesRows(list.value, leagueMaps(maps, league.value))
  }
  return { nightProfit, rows, list }
})

export type SalesIncome = ReturnType<typeof useSalesIncome>
