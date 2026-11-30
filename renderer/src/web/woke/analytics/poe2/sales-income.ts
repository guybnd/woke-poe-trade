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
import { loadSales, rates, sales } from '../../net-worth/sales-store'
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
// night starts, whichever is first. The live night counts up to now.
export function nightWindow (night: Pick<NightStory, 'startedAt' | 'endedAt'>, nextStartedAt: number | null, now: number | null): [number, number] {
  let to = now != null ? Math.max(now, night.endedAt) : night.endedAt + NIGHT_GAP_MS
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
    if (!g.count) { since = g.at; continue }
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
      sales: g.count,
      unpriced: g.unpriced
    })
    since = g.at
  }
  return rows.reverse()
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
  const list = computed(() => priced(sales.value, rates.value, outIdsOf(lineOutDoc.value, league.value, 'sale')))

  function nightProfit (night: Pick<NightStory, 'startedAt' | 'endedAt'>, nextStartedAt: number | null, now: number | null = null): SalesProfit | null {
    const [from, to] = nightWindow(night, nextStartedAt, now)
    return salesProfit(list.value, from, to)
  }
  function rows (maps: readonly MapRecord[]): IncomeRow[] {
    return salesRows(list.value, maps)
  }
  return { nightProfit, rows, list }
})

export type SalesIncome = ReturnType<typeof useSalesIncome>
