// Which side moved: the divine or chaos (WOKEPOET-905). Inflation is measured
// against divines (inflation.ts), but a divine at more chaos can mean the
// divine got dearer or chaos got cheaper. A fixed basket of everyday
// currencies, priced in chaos and in divines from the app's own saved price
// snapshots (market-store.ts) over the same window, tells which: the side the
// basket held still against is the one that kept its value. Pure: no Vue, no
// requests. PoE 1 only, like Net worth (basket-now.ts checks the game).

// The basket: staple orbs players use up every day, so poe.ninja prices them
// from deep markets in every league, all from one category (Currency) so one
// saved-price read covers them. Left out on purpose: Jeweller's and other
// sub-0.05c orbs (poe.ninja's rounding swings them by whole percents),
// fragments and league items (prices follow one mechanic's drop rate), and
// scarabs (not in the saved snapshots). Each counts the same (a geometric
// mean), so no single dear orb carries the basket.
export const BASKET: readonly string[] = [
  'Exalted Orb',
  'Chromatic Orb',
  'Orb of Fusing',
  'Orb of Alchemy',
  'Orb of Scouring',
  'Vaal Orb',
  "Gemcutter's Prism",
  'Orb of Annulment',
  'Regal Orb',
  'Orb of Regret',
  'Stacked Deck',
  'Ancient Orb'
]
export const BASKET_CATEGORY = 'Currency'
export const DIVINE = 'Divine Orb'

// Moves smaller than this (2%) count as holding still.
const FLAT = 0.02
// A price more than 3x up or down within the window is a bad read, not a market.
const MAX_RATIO = 3

export type Mover = 'divine' | 'chaos' | 'both' | 'neither'

export interface BasketMove {
  // How many of the basket's orbs had a price at both ends.
  items: number
  // The basket's change over the window, in chaos and in divines (0.06 = +6%).
  chaos: number
  divines: number
  // The divine's change in chaos over the same window.
  divine: number
  moved: Mover
}

type Prices = Readonly<Record<string, number | null | undefined>>

const ok = (n: number | null | undefined): n is number => typeof n === 'number' && Number.isFinite(n) && n > 0

// The basket's change from `before` to `after` (chaos prices by name, with
// the Divine Orb). Null without a divine price at both ends or with fewer
// than half the basket priced at both.
export function basketMove (before: Prices, after: Prices): BasketMove | null {
  const d0 = before[DIVINE]
  const d1 = after[DIVINE]
  if (!ok(d0) || !ok(d1)) return null
  const dr = d1 / d0
  if (dr > MAX_RATIO || dr < 1 / MAX_RATIO) return null
  let logSum = 0
  let items = 0
  for (const name of BASKET) {
    const p0 = before[name]
    const p1 = after[name]
    if (!ok(p0) || !ok(p1)) continue
    const r = p1 / p0
    if (r > MAX_RATIO || r < 1 / MAX_RATIO) continue
    logSum += Math.log(r)
    items++
  }
  if (items < Math.ceil(BASKET.length / 2)) return null
  const inChaos = Math.exp(logSum / items)
  const inDivines = inChaos / dr
  const chaos = inChaos - 1
  const divines = inDivines - 1
  const divine = dr - 1
  return { items, chaos, divines, divine, moved: mover(chaos, divines, divine) }
}

// The side that moved: the divine when the basket held in chaos, chaos when
// it held in divines. Both when neither held; neither when the divine kept
// its chaos price.
export function mover (chaos: number, divines: number, divine: number): Mover {
  if (Math.abs(divine) < FLAT) return 'neither'
  const c = Math.abs(chaos)
  const d = Math.abs(divines)
  if (c < FLAT || c <= d / 2) return 'divine'
  if (d < FLAT || d <= c / 2) return 'chaos'
  return 'both'
}

// A change as "−35%" / "+8%" / "0%".
export const movePct = (x: number) => Math.round(x * 100) === 0 ? '0%' : `${x > 0 ? '+' : '−'}${Math.round(Math.abs(x) * 100)}%`

// The one plain sentence under the two numbers (mock option A).
export function basketSentence (m: BasketMove): string {
  if (m.moved === 'divine') return `Mostly the divine ${m.divine > 0 ? 'rose' : 'fell'}, not your items.`
  if (m.moved === 'chaos') return `Mostly chaos ${m.chaos > 0 ? 'fell' : 'rose'}; your items held in divines.`
  if (m.moved === 'both') return 'The divine and your items both moved.'
  return 'The divine held its chaos price.'
}

const pct = (x: number) => `${Math.round(Math.abs(x) * 100)}%`
const way = (x: number) => Math.round(x * 100) === 0 ? 'flat' : `${x > 0 ? 'up' : 'down'} ${pct(x)}`

// One line for the inflation hover, e.g. "Last 24h: Divine fell 8% vs a
// basket of 12 staple currencies (basket flat in chaos, up 9% in divines)".
export function basketLine (m: BasketMove, span: string): string {
  const basket = `a basket of ${m.items} staple currencies`
  const both = `basket ${way(m.chaos)} in chaos, ${way(m.divines)} in divines`
  if (m.moved === 'neither') return `Last ${span}: Divine held its chaos price (${way(m.divine)}); ${basket} went ${way(m.chaos)} in chaos, ${way(m.divines)} in divines`
  if (m.moved === 'divine') {
    // The divine against the basket: its basket price, after over before.
    const vs = 1 / (1 + m.divines) - 1
    return `Last ${span}: Divine ${vs >= 0 ? 'rose' : 'fell'} ${pct(vs)} vs ${basket} (${both})`
  }
  if (m.moved === 'chaos') {
    const vs = 1 / (1 + m.chaos) - 1
    return `Last ${span}: Chaos ${vs >= 0 ? 'rose' : 'fell'} ${pct(vs)} vs ${basket} (${both})`
  }
  return `Last ${span}: Divine ${way(m.divine)} in chaos, and both moved vs ${basket} (${both})`
}
