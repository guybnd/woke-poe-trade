// Currency Exchange helper in PoE 2's Ctrl+Space. poe.ninja reads the in-game
// Currency Exchange: for each currency, what it trades at against Divine,
// Exalted and Chaos Orbs, and how much went through each pair. Bought in one
// of them and sold in another, a currency can come back worth more: a flip.
//
//   "flip", "flips", "exchange": the currencies whose pairs disagree most,
//     each with its route (buy with ..., sell for ...) and the gain.
//   "exchange <currency>": that currency's ratio in each pair.
//
// The pairs come from poe.ninja's per-currency page, fetched on the first ask
// (the busiest currencies only) and kept 15 minutes by exchange.ts, the
// provider of registry.ts. Plain functions here, so they test without the app.
import { formatAmount } from '../../ui/format'
import { divinesPerOrb } from '@/web/background/ninja-units'
import { matchRank } from '../search'
import type { Lookup, LookupCard, LookupContext, LookupRow } from '../lookups/types'

// The pair currencies poe.ninja lists, by its id.
export const PAIR_NAMES: Record<string, string> = { divine: 'Divine Orb', exalted: 'Exalted Orb', chaos: 'Chaos Orb' }
const PAIR_SHORT: Record<string, string> = { divine: 'div', exalted: 'ex', chaos: 'c' }

export interface Pair {
  // poe.ninja's id of the other side: divine, exalted or chaos.
  id: string
  // How many of the other side one of this currency trades for.
  rate: number
  // What went through the pair, in divines.
  volume: number
}
export interface ExchangeItem {
  name: string
  pairs: Pair[]
}
// Divines per one of each pair currency (divine 1).
export type PairValues = Record<string, number>

// poe.ninja's overview `core.rates` as divines per one of each pair currency,
// whichever orb the reply is priced in (poe2/ninja-units.ts).
export function pairValues (rates: Record<string, number> | undefined, primary = 'divine'): PairValues | null {
  const core = { rates, primary }
  const out: PairValues = {}
  for (const id of Object.keys(PAIR_NAMES)) {
    const v = divinesPerOrb(core, id)
    if (!v) return null
    out[id] = v
  }
  return out
}

// A pair counts with at least this much traded through it, in divines a day:
// thinner pairs read wildly off (a Greater Chaos Orb "+235%" through 1.4 div of
// trade), so both legs of a flip need real trade.
export const MIN_VOLUME = 10
// A flip worth a look gains at least this much, before the exchange's gold fee.
export const MIN_GAIN = 0.05

export interface Flip {
  name: string
  // Bought with this pair, sold for that one.
  buy: Pair
  sell: Pair
  // One of the currency in divines, each way.
  buyAt: number
  sellAt: number
  gain: number
}

// The best round trip a currency has: bought where it's cheapest, sold where
// it's priciest, over pairs with enough trade. Null with fewer than two.
export function bestFlip (item: ExchangeItem, values: PairValues): Flip | null {
  const legs = item.pairs
    .filter(p => p.volume >= MIN_VOLUME && p.rate > 0 && values[p.id] != null && p.id !== nameToId(item.name))
    .map(p => ({ p, at: p.rate * values[p.id] }))
  if (legs.length < 2) return null
  legs.sort((a, b) => a.at - b.at)
  const lo = legs[0]
  const hi = legs[legs.length - 1]
  return { name: item.name, buy: lo.p, sell: hi.p, buyAt: lo.at, sellAt: hi.at, gain: hi.at / lo.at - 1 }
}
const nameToId = (name: string) => Object.keys(PAIR_NAMES).find(id => PAIR_NAMES[id] === name)

// "9 per ex" or "0.11 ex each", the way the exchange window reads it.
export function ratioText (rate: number, pairId: string): string {
  const unit = PAIR_SHORT[pairId] ?? pairId
  return rate >= 1 ? `${formatAmount(rate)} ${unit} each` : `${formatAmount(1 / rate)} per ${unit}`
}
const pct = (v: number) => `${v >= 0 ? '+' : ''}${Math.round(v * 100)}%`

// "Flip +12%: buy with ex, sell for div", for a flip worth a look; else null.
export function flipText (f: Flip | null): string | null {
  return f && f.gain >= MIN_GAIN ? `Flip ${pct(f.gain)}: buy with ${PAIR_SHORT[f.buy.id]}, sell for ${PAIR_SHORT[f.sell.id]}` : null
}

// The price card's Exchange block: the currency's pairs (not against itself),
// each as the exchange reads it and whether too little goes through it, and
// its flip line when one is worth a look.
export interface CardPair { id: string, text: string, thin: boolean }
export function cardPairs (item: ExchangeItem, values: PairValues | null): { pairs: CardPair[], flip: string | null } {
  const own = nameToId(item.name)
  const pairs = item.pairs
    .filter(p => PAIR_NAMES[p.id] && p.id !== own)
    .map(p => ({ id: p.id, text: ratioText(p.rate, p.id), thin: p.volume < MIN_VOLUME }))
  return { pairs, flip: values ? flipText(bestFlip(item, values)) : null }
}

export const EXCHANGE_GROUP = 'Currency Exchange'

export function flipsCard (items: readonly ExchangeItem[], values: PairValues, ctx: LookupContext): LookupCard {
  const flips = items.map(i => bestFlip(i, values)).filter((f): f is Flip => f != null).sort((a, b) => b.gain - a.gain)
  const worth = flips.filter(f => f.gain >= MIN_GAIN)
  const shown = (worth.length ? worth : flips).slice(0, 12)
  const route = (f: Flip) => `${f.name}: buy at ${ratioText(f.buy.rate, f.buy.id)}, sell at ${ratioText(f.sell.rate, f.sell.id)} (${pct(f.gain)})`
  return {
    id: 'poe2:exchange:flips',
    group: EXCHANGE_GROUP,
    name: 'Currency Exchange flips',
    sub: worth.length ? `${worth.length} worth a look · ${pct(worth[0].gain)} best` : 'No pair gap worth flipping right now',
    icon: 'fas fa-right-left',
    sections: [
      { rows: shown.map((f): LookupRow => ({ label: f.name, item: { name: f.name }, note: pct(f.gain), chaos: ctx.price(f.name), bulk: true })) },
      ...shown.length ? [{ label: 'Route', text: shown.map(route) }] : [],
      { text: [`From poe.ninja's read of the in-game exchange: pairs with ${MIN_VOLUME} div or more traded a day, the ${items.length} busiest currencies. These are average rates, not prices you can both buy and sell at, and the exchange's gold fee isn't counted.`] }
    ],
    actions: [{ label: 'Type exchange and a currency for its pairs', search: 'exchange ' }]
  }
}

export function pairsCard (item: ExchangeItem, values: PairValues | null, ctx: LookupContext): LookupCard {
  const flip = values ? bestFlip(item, values) : null
  const divineChaos = ctx.price('Divine Orb')
  const rows: LookupRow[] = item.pairs.filter(p => PAIR_NAMES[p.id]).map(p => ({
    label: PAIR_NAMES[p.id],
    item: { name: PAIR_NAMES[p.id] },
    note: `${ratioText(p.rate, p.id)}${p.volume < MIN_VOLUME ? ' · thin' : ''}`,
    // This currency's price through the pair, so the pairs line up.
    chaos: values && divineChaos ? p.rate * values[p.id] * divineChaos : null,
    bulk: true
  }))
  return {
    id: `poe2:exchange:${item.name}`,
    group: EXCHANGE_GROUP,
    name: `${item.name} on the exchange`,
    title: item.name,
    sub: flipText(flip) ?? `${rows.length} pairs`,
    icon: 'fas fa-right-left',
    tip: { name: item.name },
    sections: [
      { label: 'Its price in each pair', rows },
      { rows: [{ label: 'poe.ninja', item: { name: item.name }, chaos: ctx.price(item.name), bulk: true }] },
      {
        text: [flip && flip.gain >= MIN_GAIN
          ? `Buy at ${ratioText(flip.buy.rate, flip.buy.id)}, sell at ${ratioText(flip.sell.rate, flip.sell.id)}: ${pct(flip.gain)} before the gold fee.`
          : 'Its pairs agree: no flip worth the gold fee.']
      }
    ],
    actions: []
  }
}

const ASK = /^(?:flips?|flipping|exchange|currency exchange|cx)$/

export function exchangeLookup (state: { items: readonly ExchangeItem[], values: PairValues | null } | null): Lookup {
  return (query, ctx) => {
    const q = query.trim().toLowerCase().replace(/\s+/g, ' ')
    if (q.length < 4 && q !== 'cx') return []
    if (ASK.test(q)) {
      if (!state) return [loadingCard()]
      return state.values ? [flipsCard(state.items, state.values, ctx)] : [loadingCard(true)]
    }
    const m = /^(?:exchange|flip|cx) (.{3,})$/.exec(q) ?? /^(.{3,}) (?:exchange|flip)$/.exec(q)
    if (!m) return []
    if (!state) return [loadingCard()]
    if (!state.values) return [loadingCard(true)]
    const hits = state.items.filter(i => { const r = matchRank(i.name, m[1]); return r >= 0 && r < 2 }).slice(0, 3)
    return hits.map(i => pairsCard(i, state.values, ctx))
  }
}

function loadingCard (failed = false): LookupCard {
  return {
    id: 'poe2:exchange:loading',
    group: EXCHANGE_GROUP,
    name: 'Currency Exchange flips',
    sub: failed ? "poe.ninja didn't answer" : 'Reading the exchange from poe.ninja…',
    icon: 'fas fa-right-left',
    sections: [{ text: ['Reading each currency\'s pairs from poe.ninja. This takes a few seconds the first time.'] }],
    actions: []
  }
}

// ---- reading poe.ninja ----

// How many of the busiest currencies get their pairs read.
export const BUSIEST = 25

export interface Overview {
  core?: { rates?: Record<string, number>, primary?: string }
  items?: Array<{ id?: string, name?: string, detailsId?: string }>
  lines?: Array<{ id?: string, volumePrimaryValue?: number }>
}
export interface Details { pairs?: Array<{ id?: string, rate?: number, volumePrimaryValue?: number }> }

// The busiest currencies' detail pages, from the overview.
export function busiest (o: Overview, n = BUSIEST): Array<{ name: string, detailsId: string }> {
  const byId = new Map((o.items ?? []).map(i => [i.id, i]))
  return [...o.lines ?? []]
    .sort((a, b) => (b.volumePrimaryValue ?? 0) - (a.volumePrimaryValue ?? 0))
    .map(l => byId.get(l.id))
    .filter((i): i is { name: string, detailsId: string } => !!i?.name && !!i.detailsId && i.id !== 'divine')
    .slice(0, n)
}

// Volume comes in the reply's primary orb: divPerPrimary turns it into the
// divines MIN_VOLUME counts in (1 when poe.ninja quotes in divines).
export function readPairs (d: Details, divPerPrimary = 1): Pair[] {
  return (d.pairs ?? [])
    .filter(p => p.id && typeof p.rate === 'number' && p.rate > 0)
    .map(p => ({ id: p.id!, rate: p.rate!, volume: (p.volumePrimaryValue ?? 0) * divPerPrimary }))
}

// Divines per one of the overview's primary orb, for readPairs: 0 (every pair
// thin) when another orb's reply has no divine rate to convert with.
export function divPerPrimary (o: Overview | null | undefined): number {
  const primary = o?.core?.primary ?? 'divine'
  return primary === 'divine' ? 1 : divinesPerOrb(o?.core, primary) ?? 0
}
