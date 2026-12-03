// Flips' "Sell for" tab: per currency, whether selling it for divines or for
// the small unit (chaos in PoE 1, exalts in PoE 2) pays more, once the divines
// are counted in the small unit at the divine's own price that day.
//
// poe.ninja reads the in-game Currency Exchange: each currency's detail page
// has its pairs (how many of the pair currency one of it trades for) and a
// daily history of each. A currency sold through its divine pair and through
// its small pair can come out a few percent apart: that's the gap.
//
// The view is the last 7 days the item's two pairs and the divine all have
// (each day's divine pair counted at that day's divine price), so one odd hour
// doesn't flip it. With no history it falls back to the current rates, and the
// row says so. Plain functions, so they test without the app.

export const BIG = 'divine'
export type SmallId = 'chaos' | 'exalted'

export interface HistoryPoint { at: string, rate: number, volume: number }
export interface Pair {
  // poe.ninja's id of the other side: divine, chaos or exalted.
  id: string
  // How many of the other side one of this currency trades for.
  rate: number
  // What went through the pair in its last day, in poe.ninja's primary unit.
  volume: number
  // Newest first, as poe.ninja lists it.
  history: HistoryPoint[]
}

// The divine's price in the small unit, now and per day (newest first).
export interface DivinePrice { now: number, history: HistoryPoint[] }

// The days the view averages over.
export const DAYS = 7
// A pair counts as thin under this much traded a day, in divines: its rate can
// read well off (the same line as Ctrl+Space's PoE 2 exchange flips).
export const MIN_VOLUME = 10
// A gap under this is called even: the exchange's fee and a moving price eat it.
export const EVEN = 0.01
// A gap over this is shown as "check in game", not as a number: checked live,
// gaps that size were poe.ninja's averages, not something a seller gets.
export const WILD = 0.3
// Under this many divines each (over 100 to a divine), the divine pair's
// rate is a poor guide to what sellers get, so a cheap currency's gap over
// CHEAP_WILD reads "check in game" too.
export const CHEAP_DIVINE = 0.01
export const CHEAP_WILD = 0.1
// A new league's first days trade wildly: they leave the average.
export const LEAGUE_START_DAYS = 3

export interface SellGap {
  name: string
  // Which way pays more; 'either' under EVEN.
  sellFor: 'divine' | SmallId | 'either'
  small: SmallId
  // How much more the better way pays, 0.06 = 6%.
  gap: number
  // Days averaged: 0 means the current rates (no history).
  days: number
  // Divines one of it sells for, and that in the small unit; small units one
  // sells for; a divine in the small unit. Averages over the days.
  divineRate: number
  divineValue: number
  smallRate: number
  divinePrice: number
  // Divines traded a day through the thinner of the two pairs.
  volume: number
  thin: boolean
  // Over 100 to a divine: the divine pair's rate is a poor guide (see CHEAP_WILD).
  cheap: boolean
  // Days left out as the league's first days.
  startDropped: number
}

export interface GapOptions {
  // The league's start (ms): history in its first LEAGUE_START_DAYS days is left out.
  leagueStart?: number | null
}

const day = (at: string) => at.slice(0, 10)
const mean = (xs: number[]) => xs.reduce((n, x) => n + x, 0) / xs.length

// One currency's gap, or null when it lacks either pair. `primaryPerDivine`
// turns poe.ninja's volume into divines: the divine's price in chaos in PoE 1
// (volume is in chaos), 1 in PoE 2 (volume is in divines).
export function sellGap (name: string, pairs: Pair[], small: SmallId, divine: DivinePrice, primaryPerDivine: number, opts: GapOptions = {}): SellGap | null {
  const big = pairs.find(p => p.id === BIG && p.rate > 0)
  const low = pairs.find(p => p.id === small && p.rate > 0)
  if (!big || !low || !(divine.now > 0)) return null

  const lowByDay = new Map(low.history.filter(h => h.rate > 0).map(h => [day(h.at), h]))
  const divByDay = new Map(divine.history.filter(h => h.rate > 0).map(h => [day(h.at), h.rate]))
  const settled = opts.leagueStart != null ? opts.leagueStart + LEAGUE_START_DAYS * 86400e3 : null
  let startDropped = 0
  const days: Array<{ big: HistoryPoint, low: HistoryPoint, price: number }> = []
  for (const h of big.history) {
    if (days.length >= DAYS) break
    // A day that began before the league had run LEAGUE_START_DAYS days.
    if (settled != null && Date.parse(h.at) < settled) { startDropped++; continue }
    const l = lowByDay.get(day(h.at))
    // The divine's own history, when it was read; else today's price for every day.
    const price = divine.history.length ? divByDay.get(day(h.at)) : divine.now
    if (h.rate > 0 && l && price) days.push({ big: h, low: l, price })
  }

  const used = days.length
    ? days
    : [{ big: { at: '', rate: big.rate, volume: big.volume }, low: { at: '', rate: low.rate, volume: low.volume }, price: divine.now }]
  const divineRate = mean(used.map(d => d.big.rate))
  const divineValue = mean(used.map(d => d.big.rate * d.price))
  const smallRate = mean(used.map(d => d.low.rate))
  const divinePrice = mean(used.map(d => d.price))
  const per = primaryPerDivine > 0 ? primaryPerDivine : 1
  const volume = Math.min(mean(used.map(d => d.big.volume)), mean(used.map(d => d.low.volume))) / per

  const ratio = divineValue / smallRate
  const gap = ratio >= 1 ? ratio - 1 : 1 / ratio - 1
  return {
    name,
    sellFor: gap < EVEN ? 'either' : ratio >= 1 ? 'divine' : small,
    small,
    gap,
    days: days.length,
    divineRate,
    divineValue,
    smallRate,
    divinePrice,
    volume,
    thin: volume < MIN_VOLUME,
    cheap: divineRate < CHEAP_DIVINE,
    startDropped
  }
}

// ---- words ----

const UNIT: Record<string, string> = { divine: 'div', chaos: 'c', exalted: 'ex' }
const PLURAL: Record<string, string> = { divine: 'divines', chaos: 'chaos', exalted: 'exalts' }

export const unitWord = (id: string) => PLURAL[id] ?? id

// The "Sell for" cell: divines, chaos, exalts, or either.
export function sellForText (g: SellGap): string {
  return g.sellFor === 'either' ? 'either' : unitWord(g.sellFor)
}

// Too big to be a gap a seller gets: shown as "check in game". Over WILD for
// any currency, over CHEAP_WILD for a cheap one.
export const isWild = (g: SellGap) => g.gap > WILD || (g.cheap && g.gap > CHEAP_WILD)

// "+6%", "<1%" for an even one, "check in game" for a wild one.
export function gapText (g: SellGap): string {
  if (g.sellFor === 'either') return '<1%'
  return isWild(g) ? 'check in game' : `+${Math.round(g.gap * 100)}%`
}

// A rate as the exchange would show it: enough digits for small ones.
export function num (x: number): string {
  if (x >= 100) return String(Math.round(x))
  if (x >= 10) return x.toFixed(1).replace(/\.0$/, '')
  if (x >= 1) return x.toFixed(2).replace(/\.?0+$/, '')
  return Number(x.toPrecision(3)).toString()
}

// The gap's hover: both ways with their numbers, and what the view is.
export function gapTitle (g: SellGap): string {
  const s = UNIT[g.small]
  const span = g.days ? `${g.days}-day average` : 'Current rates (poe.ninja has no usable history for it)'
  const lines = [
    `${g.name}, ${span}:`,
    g.days
      ? `Sold for divines: ${num(g.divineRate)} div each on average, worth ${num(g.divineValue)}${s} on average (each day's rate at that day's divine price; the divine averaged ${num(g.divinePrice)}${s})`
      : `Sold for divines: ${num(g.divineRate)} div each, worth ${num(g.divineValue)}${s} at ${num(g.divinePrice)}${s} a divine`,
    `Sold for ${unitWord(g.small)}: ${num(g.smallRate)}${s} each${g.days ? ' on average' : ''}`,
    g.sellFor === 'either'
      ? 'Both ways pay about the same.'
      : `Selling for ${unitWord(g.sellFor)} pays ${Math.round(g.gap * 100)}% more${isWild(g) ? ' by these averages. A gap this big is rarely there for a seller: check the exchange in game before you count on it.' : '.'}`
  ]
  if (g.startDropped) lines.push(`The league's first ${LEAGUE_START_DAYS} days are left out (${g.startDropped} ${g.startDropped === 1 ? 'day' : 'days'}): prices then jump around.`)
  if (g.cheap && isWild(g)) lines.push(`Over 100 to a divine: poe.ninja's divine rate for something this cheap is a poor guide to what sellers get, so a gap over ${Math.round(CHEAP_WILD * 100)}% is one to check.`)
  if (g.thin) lines.push(`Thin: only ${num(g.volume)} div a day goes through one of the two pairs, so its rate may be off.`)
  lines.push('These are poe.ninja\'s averages of the in-game Currency Exchange, not prices you are sure to get, and the exchange\'s gold fee isn\'t counted.')
  return lines.join('\n')
}

// ---- order ----

export type GapSortKey = 'item' | 'gap'
export interface GapSort { key: GapSortKey, dir: 'asc' | 'desc' }
export const DEFAULT_GAP_SORT: GapSort = { key: 'gap', dir: 'desc' }

// Thin rows go after the rest whatever the order: their gap is the least sure.
export const isUnsure = (g: SellGap) => g.thin
export function sortGaps (rows: SellGap[], sort: GapSort): SellGap[] {
  const sign = sort.dir === 'asc' ? 1 : -1
  return [...rows].sort((a, b) => {
    if (isUnsure(a) !== isUnsure(b)) return isUnsure(a) ? 1 : -1
    const by = sort.key === 'item' ? a.name.localeCompare(b.name) : a.gap - b.gap
    return by * sign || a.name.localeCompare(b.name)
  })
}

// ---- reading poe.ninja's replies ----

export interface Overview {
  core?: { rates?: Record<string, number>, primary?: string }
  items?: Array<{ id?: string, name?: string, detailsId?: string }>
  lines?: Array<{ id?: string, volumePrimaryValue?: number }>
}
export interface Details {
  pairs?: Array<{ id?: string, rate?: number, volumePrimaryValue?: number, history?: Array<{ timestamp?: string, rate?: number, volumePrimaryValue?: number }> }>
}

export function readPairs (d: Details | null | undefined): Pair[] {
  return (d?.pairs ?? [])
    .filter(p => p.id && typeof p.rate === 'number' && p.rate > 0)
    .map(p => ({
      id: p.id!,
      rate: p.rate!,
      volume: p.volumePrimaryValue ?? 0,
      history: (p.history ?? [])
        .filter(h => typeof h.timestamp === 'string' && typeof h.rate === 'number')
        .map(h => ({ at: h.timestamp!, rate: h.rate!, volume: h.volumePrimaryValue ?? 0 }))
        .sort((a, b) => b.at.localeCompare(a.at))
    }))
}

// The divine's price in the small unit now, from the overview's rates: PoE 1's
// are per chaos (primary chaos: divines a chaos), PoE 2's per divine (exalts
// and chaos a divine). Null when the overview has neither.
export function divineNow (o: Overview, small: SmallId): number | null {
  const rates = o.core?.rates ?? {}
  const primary = o.core?.primary
  if (primary === BIG) return rates[small] > 0 ? rates[small] : null
  if (primary === small) return rates[BIG] > 0 ? 1 / rates[BIG] : null
  return null
}

// poe.ninja's volume unit in divines: its primary is chaos in PoE 1 (so a
// divine's worth of chaos) and divines in PoE 2.
export function primaryPerDivine (o: Overview, small: SmallId, divine: number): number {
  return o.core?.primary === BIG ? 1 : o.core?.primary === small ? divine : 1
}

// The busiest currencies' detail pages, leaving out the divine and the small
// unit themselves (selling a divine for divines says nothing).
export const BUSIEST = 30
export function busiest (o: Overview, small: SmallId, n = BUSIEST): Array<{ name: string, detailsId: string }> {
  const byId = new Map((o.items ?? []).map(i => [i.id, i]))
  return [...o.lines ?? []]
    .sort((a, b) => (b.volumePrimaryValue ?? 0) - (a.volumePrimaryValue ?? 0))
    .map(l => byId.get(l.id))
    .filter((i): i is { id: string, name: string, detailsId: string } => !!i?.name && !!i.detailsId && i.id !== BIG && i.id !== small)
    .slice(0, n)
}

// The divine's own detail page: its price in the small unit, per day.
export function divineHistory (d: Details | null | undefined, small: SmallId): HistoryPoint[] {
  return readPairs(d).find(p => p.id === small)?.history ?? []
}
