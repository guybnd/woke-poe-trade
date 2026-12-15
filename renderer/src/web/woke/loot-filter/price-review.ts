// The Prices tab's review list (Guy's picks, 2026-12-15): what each waiting
// price move says about the market, and how the tab groups and orders them.
// The moves themselves come from step-hold.ts.
import type { PriceReview } from './step-hold'
import { bigJump } from './step-hold'
import type { CurrencyItem } from './currency-weights'
import { categoryOfNs, graphChaos, ninjaDoubt } from '../shared/price-trust'
import type { Category, NinjaDoubt } from '../shared/price-trust'

// poe.ninja's row for an item: its 7-day line (% change, today last), and in
// PoE 2 the divines traded.
export interface NinjaRow {
  chaos: number
  graph?: Array<number | null>
  vol?: number
  // PoE 2: the listings poe.ninja's price rests on.
  list?: number
  est?: 'day1' | 'tier'
  // Days the league has prices for (market/parse feedDays), from the find:
  // on a league's first days a price isn't "only today" for having no week.
  days?: number
  // Set by ninjaRowOf from where the row was found: gear's one-day and
  // spike rules differ (price-trust.ts ninjaDoubt).
  category?: Category
}
export type NinjaFind = (ns: string, name: string) => NinjaRow | null | undefined

export function isUp (m: Pick<PriceReview, 'from' | 'to'>): boolean {
  return m.to > m.from
}

// How far the price moved, in %: +190, -64.
export function movePct (m: Pick<PriceReview, 'ref' | 'live'>): number {
  return m.ref > 0 ? Math.round((m.live / m.ref - 1) * 100) : 0
}

// The change chip (Guy's pick, 2026-12-15): ×N from three times the old
// price up ("×85", "×1,300"), a % below that ("+190%", "−64%").
export function changeText (m: Pick<PriceReview, 'ref' | 'live'>): string {
  if (!(m.ref > 0)) return ''
  const r = m.live / m.ref
  if (r >= 3) return `×${(r < 10 ? Number(r.toFixed(1)) : r < 100 ? Math.round(r) : Number(r.toPrecision(2))).toLocaleString('en-US')}`
  const p = movePct(m)
  return p > 0 ? `+${p}%` : p < 0 ? `\u2212${-p}%` : '0%'
}

// The steps a move jumps: Small → Tink is 4, Decent → Big is 1.
export const stepsJumped = (m: Pick<PriceReview, 'from' | 'to'>): number => Math.abs(m.to - m.from)

// Going up and Going down (Guy's pick group=A, 2026-12-15): the moves that
// change what you see most on top (most steps jumped), then biggest price.
export function byJump (a: Pick<PriceReview, 'from' | 'to' | 'live' | 'name'>, b: Pick<PriceReview, 'from' | 'to' | 'live' | 'name'>): number {
  return stepsJumped(b) - stepsJumped(a) || byWorth(a, b)
}

// Biggest first: today's price, so what matters most sits on top.
export function byWorth (a: Pick<PriceReview, 'live' | 'name'>, b: Pick<PriceReview, 'live' | 'name'>): number {
  return b.live - a.live || a.name.localeCompare(b.name)
}

// The poe.ninja row the move's price came from. A unique base reads its top
// unique; a gem band or an average of uniques has no one row.
export function ninjaRowOf (m: Pick<PriceReview, 'name' | 'item'>, find: NinjaFind): NinjaRow | null {
  const it = m.item
  if (it?.bt || it?.avg) return null
  if (it?.top) return withCategory(find('UNIQUE', it.top), 'UNIQUE')
  for (const ns of ['ITEM', 'DIVINATION_CARD', 'UNIQUE']) {
    const row = find(ns, m.name)
    if (row) return withCategory(row, ns)
  }
  return null
}

function withCategory (row: NinjaRow | null | undefined, ns: string): NinjaRow | null {
  return row ? { ...row, category: categoryOfNs(ns) } : null
}

// What price-trust.ts doubts about a row, with the context every other
// window passes it: the item's category and the league's days.
function doubtOfRow (row: NinjaRow): NinjaDoubt | null {
  return ninjaDoubt({ chaos: row.chaos, graph: row.graph, vol: row.vol, est: row.est, days: row.days, category: row.category })
}

// Needs a second look (Guy's pick, 2026-12-15, WOKEPOET-997): a move whose
// new price rests on fewer listings than this, shows a fake-price sign, or
// rises 10x or more never moves an item by itself (a 10x drop to a
// well-traded price does: Guy's pick doubt=A, WOKEPOET-1002). In Automatic
// it waits until the price has held 3 days; on the Prices tab it waits in
// its own fold, unticked and left out of the Going up fold's Apply all. Launch
// week's Runemastered Hunting Shoes went 1.2 ex → 1,586 ex that way.
// The jump and the 3 days live in step-hold.ts, which holds the moves.
export const SURE_LISTINGS = 5

// Why an item's new price is doubtful on its own (the jump aside), or null.
// A PoE 1 market that's only "thin" for gaps in poe.ninja's line isn't: most
// cheap items are, and their prices are real.
export function rowDoubt (row: NinjaRow | null): string | null {
  if (!row) return null
  if (row.list != null && row.list < SURE_LISTINGS) return `${row.list} listing${row.list === 1 ? '' : 's'}`
  const d = doubtOfRow(row)
  if (!d || (d.kind === 'thin' && d.vol == null)) return null
  return doubtLabel(d)
}

// For the sticky steps (step-hold.ts holdSteps): does this item's price need
// a second look before it moves the item?
export function itemDoubt (find: NinjaFind): (it: CurrencyItem) => boolean {
  return it => {
    try { return rowDoubt(ninjaRowOf({ name: it.name, item: it }, find)) != null } catch { return false }
  }
}

// The poe.ninja row whose 7-day line the move's row draws (Guy's pick,
// 2026-12-15: a line on every row). The price's own row, or for a unique
// base priced by its average, its top unique's: the one that moves it most.
// `at`: the top unique's price in the Loot tab's unit (exalts in PoE 2), the
// line's today; poe.ninja's own row is in chaos.
export function weekRowOf (m: Pick<PriceReview, 'name' | 'item'>, find: NinjaFind): { row: NinjaRow, of?: string, at?: number } | null {
  const row = ninjaRowOf(m, find)
  if (row) return { row }
  const us = m.item?.avg ? (m.item.uniques ?? []) : []
  const pool = us.filter(u => u.counted && !u.out).length ? us.filter(u => u.counted && !u.out) : us
  const top = [...pool].sort((a, b) => b.chaos - a.chaos)[0]
  if (!top || !(top.chaos > 0)) return null
  const own = find('UNIQUE', top.name)
  return own ? { row: own, of: top.name, at: top.chaos } : null
}

// The unique a unique base's row names (Guy 2026-12-15): the one whose
// price it carries, or for a base priced by its average drop, that average.
export function topUniqueOf (it: CurrencyItem | undefined): { name: string, avg?: true, of?: number } | null {
  if (it?.type !== 'uniques') return null
  if (it.avg && (it.of ?? 0) > 1) return { name: it.name, avg: true, of: it.of }
  if (it.top) return { name: it.top }
  const top = [...(it.uniques ?? [])].filter(u => !u.out).sort((a, b) => b.chaos - a.chaos)[0]
  return top ? { name: top.name } : null
}

export interface MoveTrust {
  // The week's prices (chaos each, today last), when poe.ninja has a line.
  week: number[]
  // The unique the week belongs to, when it isn't the row's own (an average).
  weekOf?: string
  // What poe.ninja's row says may be wrong (thin market, a one-day spike).
  doubt: NinjaDoubt | null
  // Why the move needs a second look, by the rule the build holds moves
  // with (rowDoubt), or null: the tab's "Needs a second look" fold reads this.
  why: string | null
}

export function moveTrust (m: PriceReview, find: NinjaFind): MoveTrust {
  const row = ninjaRowOf(m, find)
  const w: { row: NinjaRow, of?: string, at?: number } | null = row ? { row } : weekRowOf(m, find)
  // Today is the move's own price, or the top unique's: both in the Loot
  // tab's unit, as every price the tab prints.
  const week = w ? graphChaos(w.at ?? m.live, w.row.graph).filter((v): v is number => v != null && v > 0) : []
  return {
    week: week.length >= 2 ? week : [],
    ...(w?.of && week.length >= 2 ? { weekOf: w.of } : {}),
    // An average's top unique only draws the line: it isn't the price.
    doubt: row ? doubtOfRow(row) : null,
    why: rowDoubt(row)
  }
}

// A short word for a doubt, on the row's warning chip.
export function doubtLabel (d: NinjaDoubt): string {
  if (d.kind === 'thin') return 'thin market'
  if (d.kind === 'spike') return 'sudden spike'
  if (d.kind === 'one-day') return 'one day only'
  if (d.kind === 'estimate') return 'estimate'
  return 'doubtful'
}

export function doubtTitle (d: NinjaDoubt): string {
  if (d.kind === 'thin') return d.vol != null ? 'Thin market: little traded on poe.ninja, so one listing can set this price.' : `Thin market: poe.ninja had no price on ${d.gaps} of the last 7 days, so one listing can set this price.`
  if (d.kind === 'spike') return 'A sudden step from its usual price that hasn\'t held 3 days yet: often a few fake listings.'
  if (d.kind === 'one-day') return 'poe.ninja priced it today and on none of the days before.'
  if (d.kind === 'estimate') return 'Not a poe.ninja price yet: a stand-in for a new league\'s first days.'
  return 'This price may not be real.'
}

// A 64x18 line through the week's prices, as SVG points.
export function sparkPoints (week: readonly number[], w = 64, h = 18): string {
  if (week.length < 2) return ''
  const lo = Math.min(...week)
  const hi = Math.max(...week)
  return week.map((v, i) => `${((i / (week.length - 1)) * (w - 2) + 1).toFixed(1)},${(h - 2 - ((v - lo) / (hi - lo || 1)) * (h - 4)).toFixed(1)}`).join(' ')
}

export const DAY_MS = 24 * 3_600_000

// A kept item the market has left behind: kept a day or more, and today's
// price at least twice or at most half the price it counts at.
export function keptDrift (m: Pick<PriceReview, 'ref' | 'live' | 'keptAt'>, now = Date.now()): number | null {
  if (!(m.ref > 0) || !(m.live > 0)) return null
  if (m.keptAt == null || now - m.keptAt < DAY_MS) return null
  const r = m.ref / m.live
  return r >= 2 || r <= 0.5 ? r : null
}

export function driftText (ratio: number): string {
  return ratio >= 1 ? `${Number(ratio.toPrecision(2))}x the market` : `${Math.round(ratio * 100)}% of the market`
}

export function daysAgo (at: number, now = Date.now()): string {
  const d = Math.floor((now - at) / DAY_MS)
  return d < 1 ? 'today' : d === 1 ? 'yesterday' : `${d} days ago`
}

// Why a move needs a second look, in a few words (Guy's pick reason=B, the
// ! after the name): the new price's own doubt, else the rise (rounded the
// way the change chip is, so the two never disagree).
export function doubtWhy (m: Pick<PriceReview, 'ref' | 'live'>, row: NinjaRow | null, d: NinjaDoubt | null): string {
  return rowDoubt(row) ?? (bigJump(m) ? `${changeText(m)} jump` : d ? doubtLabel(d) : 'price moved')
}

// Section chips on one line (Guy's pick chips=A): All, the biggest few, and
// More for the rest. A section picked from More takes a spot on the line.
export function chipLine<T extends { id: string }> (cats: readonly T[], picked: string | null, top = 5): { line: T[], more: T[] } {
  const line = cats.slice(0, top)
  const p = picked != null && !line.some(c => c.id === picked) ? cats.find(c => c.id === picked) : undefined
  if (p) line.push(p)
  return { line, more: cats.filter(c => !line.includes(c)) }
}

// poe.ninja's week runs against the move: the price is above the filter's but
// fell over the week, or below it but rose. The Prices tab draws that week
// amber and says so, rather than a green move beside a red line.
export function weekRunsAgainst (week: readonly number[], m: { ref: number, live: number }): boolean {
  if (week.length < 2 || m.live === m.ref) return false
  return (week[week.length - 1] >= week[0]) !== (m.live > m.ref)
}

// Whether a move starts ticked on the Prices tab: not when its price is
// doubtful, and not when it would hide the item (Guy, 2026-12-15): you look
// at those before they go. A fold's tick box or Select ticks them in one go.
export function startsTicked (m: Pick<PriceReview, 'to'>, doubtful: boolean): boolean {
  return !doubtful && m.to > 0
}
