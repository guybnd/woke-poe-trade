import { SKIPPED_TYPES, typeForSlug } from './types'
import type { PriceItem } from './types'
import { lastWokePrices } from './hook'
import { GRAPH_DAYS, judgedGraph, pastOf } from './past'
import type { PriceLine } from './past'
import { categoryOfType, heldPrice } from '../shared/price-trust'
import { STACKED_DECK, cardChance, withDropRate } from '../shared/card-cap'

// The shape APT keeps after splitting poe.ninja's dense overview:
// one chunk per category, each holding many `{"name":…,"variant":…,"chaos":…,"graph":[…]}` objects.
export interface DenseChunk {
  ns: string
  url: string
  lines: string
}

const ENTRY_START = '{"name":'

export function parseDenseChunks (chunks: DenseChunk[]): PriceItem[] {
  const out: PriceItem[] = []
  const graphs: unknown[] = []
  // Where each category's rows start, for categoryDays.
  const starts: number[] = []
  for (const chunk of chunks) {
    const type = typeForSlug(chunk.url)
    if (!type || SKIPPED_TYPES.has(type)) continue
    starts.push(out.length)

    let pos = chunk.lines.indexOf(ENTRY_START)
    while (pos !== -1) {
      // Entries contain no nested objects (graph is a flat array), so the
      // first closing brace ends the entry. APT's own lookup relies on this too.
      const end = chunk.lines.indexOf('}', pos)
      if (end === -1) break
      try {
        const info = JSON.parse(chunk.lines.slice(pos, end + 1)) as {
          name?: unknown, variant?: unknown, chaos?: unknown, graph?: unknown, judged?: unknown, vol?: unknown
        }
        if (typeof info.name === 'string' && typeof info.chaos === 'number' && Number.isFinite(info.chaos)) {
          out.push({
            type,
            name: info.name,
            variant: typeof info.variant === 'string' ? info.variant : '',
            chaos: info.chaos,
            gaps: 0,
            ...trendPrices(info.chaos, info),
            ...(typeof info.vol === 'number' && Number.isFinite(info.vol) ? { vol: info.vol } : {})
          })
          graphs.push(judgedGraph(info))
        }
      } catch {}
      pos = chunk.lines.indexOf(ENTRY_START, end)
    }
  }
  // Gaps only count inside the days the league has prices for, or every
  // item reads as thin in a league's first week.
  const days = leagueDays(graphs)
  let deck: number | null | undefined
  const deckChaos = () => {
    if (deck === undefined) deck = out.find(i => i.name === STACKED_DECK && i.chaos > 0)?.chaos ?? null
    return deck
  }
  starts.push(out.length)
  for (let c = 0; c + 1 < starts.length; c++) {
    const from = starts[c]
    const to = starts[c + 1]
    const own = graphs.slice(from, to)
    const gapsOf = categoryGaps(own, days)
    for (let i = from; i < to; i++) out[i].gaps = gapsOf(graphs[i])
    // A price that looks fake (shared/price-trust.ts): kept as poe.ninja has
    // it, marked so the windows reading the snapshot count the usual price
    // instead. Days as the category has them: on a category's first tracked
    // day every row is priced on one day only. Gear is left alone: its lines
    // are sparse, and Net worth lets a gear step go after 6 hours, which a
    // snapshot can't time.
    const ownDays = Math.min(days, leagueDays(own))
    for (let i = from; i < to; i++) {
      const category = categoryOfType(out[i].type)
      if (category === 'gear') continue
      const g = graphs[i]
      let held = heldPrice(out[i].chaos, Array.isArray(g) ? g as Array<number | null> : undefined, ownDays, category)
      // A card priced over what its drop rate allows (shared/card-cap.ts).
      if (category === 'cards') held = withDropRate(out[i].chaos, held, cardChance(out[i].name), deckChaos())
      if (held) out[i].held = held
    }
  }
  return out
}

// Gaps for one category's rows. A category poe.ninja started tracking after
// the league did (3.30's Viscera, two days in) counts only the days it has been
// tracked, so a row priced on each of them isn't thin; a row with no history
// at all yet isn't either.
export function categoryGaps (graphs: unknown[], days: number): (graph: unknown) => number {
  const own = Math.min(days, leagueDays(graphs))
  if (own >= days) return graph => graphGaps(graph, days)
  return graph => Array.isArray(graph) && graph.every(v => v == null) ? 0 : graphGaps(graph, own)
}

// poe.ninja's graph is 7 daily values: % change since a week ago, today last.
// PoE 2's is the app's own record: it may not go back a week, or have
// yesterday; the price of the last day it does have is then `before`.
function trendPrices (chaos: number, line: PriceLine): { d1?: number, d7?: number, before?: number } {
  const { graph } = line
  const own = Array.isArray(line.judged)
  if (!Array.isArray(graph) || graph.length !== 7) return {}
  const today = 1 + graph[6] / 100
  const yesterday = 1 + graph[5] / 100
  if (typeof graph[6] !== 'number' || today <= 0) return {}
  return {
    ...(own && graph[0] == null ? {} : { d7: chaos / today }),
    ...(typeof graph[5] === 'number' && yesterday > 0 ? { d1: chaos * yesterday / today } : own ? priceBefore(chaos, line) : {})
  }
}

// No price from yesterday, but one on the last day the app ran before today.
function priceBefore (chaos: number, line: PriceLine): { before?: number } {
  const days = pastOf(chaos, line).days
  return days.length > 1 && (line.judged as unknown[])[GRAPH_DAYS - 2] ? { before: days[days.length - 2].chaos } : {}
}

// Days poe.ninja has priced this item, from its first priced day to today.
export function graphHistory (graph: unknown): number {
  if (!Array.isArray(graph)) return 0
  const tail = graph.slice(-GRAPH_DAYS)
  const first = tail.findIndex(v => v != null)
  return first === -1 ? 0 : tail.length - first
}

// How many of the last 7 days the league has prices for: the longest history
// among the items. Under 7 in a league's first week.
export function leagueDays (graphs: Iterable<unknown>): number {
  let days = 0
  for (const g of graphs) {
    days = Math.max(days, graphHistory(g))
    if (days === GRAPH_DAYS) break
  }
  return days
}

// Days the league has prices for, read from Divine Orb's graph (it trades
// every day). 7 when the feed has no Divine Orb.
export function feedDays (chunks: DenseChunk[]): number {
  for (const chunk of chunks) {
    if (typeForSlug(chunk.url) !== 'Currency') continue
    const pos = chunk.lines.indexOf('{"name":"Divine Orb"')
    if (pos === -1) continue
    const end = chunk.lines.indexOf('}', pos)
    try {
      const days = graphHistory(judgedGraph(JSON.parse(chunk.lines.slice(pos, end + 1)) as PriceLine))
      if (days > 0) return days
    } catch {}
  }
  return GRAPH_DAYS
}

// feedDays of the live prices, undefined before they load.
export function loadedDays (): number | undefined {
  const loaded = lastWokePrices()
  return loaded ? feedDays(loaded.chunks) : undefined
}

// poe.ninja's 7-day graph uses null for days without a price and can be
// shorter or empty for items with little trade. Only the last `days` days
// count, so days before the league started aren't gaps; the count is then
// scaled to 7 days so the thin threshold (3 of 7) still works in a league's
// first days: on day 2, priced only today reads as 4 of 7.
export function graphGaps (graph: unknown, days = GRAPH_DAYS): number {
  if (!Array.isArray(graph)) return 0
  const window = Math.min(GRAPH_DAYS, Math.max(0, Math.floor(days)))
  if (window === 0) return 0
  const tail = graph.slice(-window)
  let gaps = window - tail.length
  for (const v of tail) if (v == null) gaps++
  return Math.round(gaps * GRAPH_DAYS / window)
}

// poe.ninja's 7-day line holds a price today and none on the days before
// (The Web after it dropped off poe.ninja and came back). An empty line is
// just a quiet item, not this, and a league's first day has nothing before.
export function pricedOnlyToday (graph: unknown, days = 7): boolean {
  if (!Array.isArray(graph) || days < 2) return false
  const tail = graph.slice(-Math.min(7, days))
  return tail.length > 0 && tail[tail.length - 1] != null && tail.slice(0, -1).every(v => v == null)
}

export function findDivinePrice (items: PriceItem[]): number | null {
  const divine = items.find(i => i.type === 'Currency' && i.name === 'Divine Orb' && !i.variant)
  return divine && divine.chaos >= 1 ? divine.chaos : null
}

// PoE 2's Exalted Orb in chaos: the Market's small unit there (PoE 1 doesn't use it).
export function findExaltPrice (items: readonly PriceItem[]): number | null {
  const ex = items.find(i => i.type === 'Currency' && i.name === 'Exalted Orb' && !i.variant)
  return ex && ex.chaos > 0 ? ex.chaos : null
}

// The prices windows count: a held one (parseDenseChunks) at its usual price,
// left out when it has none. The same array when nothing is held.
export function countedPrices (items: PriceItem[]): PriceItem[] {
  if (!items.some(i => i.held)) return items
  const out: PriceItem[] = []
  for (const i of items) {
    if (!i.held) out.push(i)
    else if (i.held.chaos != null && i.held.chaos > 0) out.push({ ...i, chaos: i.held.chaos })
  }
  return out
}

// A saved snapshot with the prices windows count (countedPrices).
export function countedSnapshot<T extends { items: PriceItem[] }> (snap: T): T {
  const items = countedPrices(snap.items)
  return items === snap.items ? snap : { ...snap, items }
}
