// Exchange items poe.ninja prices exactly (currency, fragments, scarabs…), and
// fixed items it prices by name (cards, beasts, keys: fixedPriceItem):
// the price check shows that cached price as its verdict and searches the
// exchange only on a click, so a check spends no trade search by itself.
// Pure: no Vue or IO.

// The poe.ninja row for the exact item is exactDetailsId (price-check/trends/getDetailsId.ts).

import { VARIABLE_UNIQUE_NAMES } from '../shared/variable-uniques'
import { isCorpse } from '../shared/corpses'
import { isPoe2Data } from '@/assets/data'

const VARIABLE = new Set(VARIABLE_UNIQUE_NAMES)

export interface HoldOptions {
  /** Which trade API the item is searched with. */
  api: 'trade' | 'bulk'
  /** The setting (unset counts as on). */
  enabled: boolean | undefined
  /** The check was asked for from inside the overlay ("Price check" in a menu, Ctrl+Space): it wants listings. */
  live: boolean
  /** poe.ninja's chaos price for the exact item, if it has one. */
  chaos: number | null | undefined
  /** Not on the exchange but priced as a whole by poe.ninja (fixedPriceItem): holds its trade search too. */
  fixed?: boolean
}

/** True when the first exchange search waits for a click. */
export function holdBulkSearch (o: HoldOptions): boolean {
  return o.enabled !== false && !o.live && (o.api === 'bulk' || o.fixed === true) && o.chaos != null && o.chaos > 0
}

export interface FixedItem {
  info: {
    namespace: string
    refName: string
    craftable?: unknown
    tradeTag?: string
  }
  // What the trade site prices some of them by, which poe.ninja's one row by name doesn't know.
  areaLevel?: number
  storedExperience?: number
  mapArea?: unknown
  itemLevel?: number
}

// Their price is in their text, not their name, so poe.ninja's price isn't theirs.
const PRICED_BY_TEXT = new Set(['Chronicle of Atzoatl', 'Expedition Logbook', 'Mercenary Warrant', 'Filled Coffin', 'Inscribed Ultimatum'])

/**
 * Not sold on the exchange, but one fixed thing poe.ninja prices by name
 * (Guy's picks, WOKEPOET-480): divination cards, captured beasts, and items
 * such as reliquary keys, Wombgifts, Ducats and corpses. Not one whose price
 * follows an area level (Forbidden Tome), stored experience (Facetor's Lens)
 * or map area (Scrying Orb): poe.ninja's row by name isn't its price.
 * A corpse has no mods to roll and its item level doesn't change its price
 * (Guy, 2026-11-26), so it gets the quick card too.
 */
export function fixedPriceItem (item: FixedItem): boolean {
  const { info } = item
  if (info.tradeTag || PRICED_BY_TEXT.has(info.refName)) return false
  // A beast's copy can show a level the search never uses.
  if (info.namespace === 'DIVINATION_CARD' || info.namespace === 'CAPTURED_BEAST') return true
  if (info.namespace !== 'ITEM' || info.craftable) return false
  if (item.areaLevel != null || (item.storedExperience ?? 0) > 0 || item.mapArea != null) return false
  // A Wombgift's level band is part of its poe.ninja row (getDetailsId).
  return item.itemLevel == null || info.refName.endsWith('Wombgift') || isCorpse(info.refName)
}

/** An unidentified unique jewel the price check has a unique for (picked or guessed, WOKEPOET-481). */
export function isUnidUniqueJewel (item: { rarity?: string, isUnidentified: boolean, uniqueBase?: unknown, category?: string }): boolean {
  return item.rarity === 'Unique' && item.isUnidentified && item.uniqueBase != null &&
    (item.category === 'Jewel' || item.category === 'Abyss Jewel')
}

/** An unidentified unique on the variable list (picked or guessed): its price is the unid trade price, on a click. */
export function isUnidVariableUnique (item: { rarity?: string, isUnidentified: boolean, uniqueBase?: unknown, info: { refName: string } }): boolean {
  return item.rarity === 'Unique' && item.isUnidentified && item.uniqueBase != null && VARIABLE.has(item.info.refName)
}

// ---- How a poe.ninja price reads on the instant card and the verdict ----

function num (v: number): string {
  if (Math.round(v) >= 1000) return Math.round(v).toLocaleString('en-US')
  if (v >= 100) return String(Math.round(v))
  if (v >= 10) return String(Number(v.toFixed(1)))
  return String(Number(v.toPrecision(2)))
}

export interface NinjaPrice {
  /** "34c", "2.4 div", or "281 per c" for items under a chaos. */
  main: string
  /** `main` is the price of one ("each"); false for "N per c". */
  each: boolean
  /** The other way round: "225 per div", or "2,340c" for a div price. */
  sub: string | null
  /** The unit a click on `main` switches it to, for an item under a divine (null: no switch). */
  flip: CheapUnit | null
}

/**
 * How an item under a divine reads (Guy, 2026-11-24): 'c' is "34c" or
 * "281 per c", 'div' is how many a divine buys ("5.3 per div"), or "0.4 div"
 * from a tenth of a divine up. A price of a divine or more always reads in div.
 */
export type CheapUnit = 'c' | 'div'

/**
 * One item at `chaos`, with `rate` chaos to a divine (unknown: undefined). A
 * Divine Orb reads in chaos. `unit`: how a price under a divine reads.
 */
export function ninjaPrice (chaos: number, rate: number | undefined, divine = false, unit: CheapUnit = 'c'): NinjaPrice {
  if (!(chaos > 0)) return { main: '—', each: false, sub: null, flip: null }
  if (divine) return { main: `${num(chaos)}c`, each: true, sub: null, flip: null }
  if (rate && chaos >= rate * 0.94) return { main: `${num(chaos / rate)} div`, each: true, sub: `${num(chaos)}c`, flip: null }
  // Under a chaos "0c" says nothing: how many a chaos buys does.
  const inChaos = chaos < 1 ? `${num(1 / chaos)} per c` : `${num(chaos)}c`
  if (!rate) return { main: inChaos, each: chaos >= 1, sub: null, flip: null }
  const inDiv = chaos * 10 >= rate ? `${num(chaos / rate)} div` : `${num(rate / chaos)} per div`
  const divEach = chaos * 10 >= rate
  if (unit === 'div') return { main: inDiv, each: divEach, sub: inChaos, flip: 'c' }
  return { main: inChaos, each: chaos >= 1, sub: inDiv, flip: 'div' }
}

/** What a stack is worth: "238c", "1.4 div", "0.07c". */
export function ninjaTotal (chaos: number, rate: number | undefined): string {
  if (rate && chaos >= rate * 0.94) return `${num(chaos / rate)} div`
  if (chaos < 1) return `${num(chaos)}c`
  return `${num(chaos)}c`
}

/**
 * 0.1 to 1 divine in chaos, in tenths: the side panel of the Divine Orb and
 * Chaos Orb instant cards (Guy, 2026-11-23), for paying part of a divine.
 */
export function divineTenths (rate: number): Array<{ div: string, chaos: string }> {
  return Array.from({ length: 10 }, (_, i) => {
    const f = (i + 1) / 10
    return { div: `${i === 9 ? '1' : f.toFixed(1)} div`, chaos: `${num(Math.round(rate * (i + 1) / 10))}c` }
  })
}

/**
 * poe.ninja prices everything in chaos, so it has no row for a Chaos Orb
 * itself. This one lets it get the instant card (Guy, 2026-11-23): 1c, with
 * how many a divine buys and its fraction chips. Only once poe.ninja's divine
 * rate is known: without prices (not loaded yet, or a league poe.ninja doesn't
 * cover) a Chaos Orb checks like any other currency.
 */
export function chaosOrbRow (item: { info: { refName: string, namespace: string } }, divineRate: number | null | undefined, divineGraph?: unknown) {
  if (!divineRate || item.info.namespace !== 'ITEM' || item.info.refName !== 'Chaos Orb') return null
  // No slug: poe.ninja has no line of its own for it. Its line is the Divine
  // Orb's turned over: a chaos is worth less as a divine costs more.
  return { name: 'Chaos Orb', variant: undefined, chaos: 1, graph: invertGraph(divineGraph), slug: '', url: `https://poe.ninja/${isPoe2Data() ? 'poe2' : 'poe1'}/economy/currency` }
}

/** poe.ninja's % line for the other side of a rate: +100% becomes -50%. */
export function invertGraph (graph: unknown): Array<number | null> {
  if (!Array.isArray(graph)) return []
  return graph.map(v => typeof v === 'number' && Number.isFinite(v) && 1 + v / 100 > 0 ? (1 / (1 + v / 100) - 1) * 100 : null)
}

/** The app's saved divine prices as a Chaos Orb's line: today's rate over each, so the line ends near 1. */
export function invertSaved (line: Array<number | null> | null | undefined, divineRate: number): Array<number | null> | null {
  if (!line?.length || !(divineRate > 0)) return null
  return line.map(v => v != null && v > 0 ? divineRate / v : null)
}

/** The hint on a price a click switches (NinjaPrice.flip). */
export function flipTitle (price: Pick<NinjaPrice, 'flip'> | null | undefined): string | undefined {
  if (!price?.flip) return undefined
  return price.flip === 'div' ? 'Click to show it in divines' : 'Click to show it in chaos'
}

/** One side of an exchange rate: a count of the item or of a currency (ex: PoE 2's Exalted Orb). */
export interface RateSide { n: string, of: 'item' | 'c' | 'div' | 'ex' }
/** "1 c ⇄ 1.1 Exalted", or "1 Mirror Shard ⇄ 5 div": whichever side is worth less gets the count. */
export interface NinjaRate { left: RateSide, right: RateSide }

/**
 * The instant card's exchange rates (Guy's pick D, 2026-11-25): the item
 * against a chaos and against a divine, as the game's Currency Exchange shows
 * them, so there's no unit to switch. A Divine Orb has no divine line, a Chaos
 * Orb no chaos line. `exalt`: a PoE 2 Exalted Orb's chaos price, where the
 * exalt is the everyday unit (Guy, 2026-11-30): a line against it too, but an
 * Exalted Orb's own card has none.
 */
export function ninjaRates (chaos: number, rate: number | undefined, kind: 'divine' | 'chaos' | 'exalted' | null = null, exalt?: number): NinjaRate[] {
  if (!(chaos > 0)) return []
  const row = (worth: number, of: 'c' | 'div' | 'ex'): NinjaRate => worth >= 1
    ? { left: { n: '1', of: 'item' }, right: { n: num(worth), of } }
    : { left: { n: '1', of }, right: { n: num(1 / worth), of: 'item' } }
  const out: NinjaRate[] = []
  if (kind !== 'exalted' && exalt != null && exalt > 0) out.push(row(chaos / exalt, 'ex'))
  if (kind !== 'chaos') out.push(row(chaos, 'c'))
  if (kind !== 'divine' && rate) out.push(row(chaos / rate, 'div'))
  return out
}

/**
 * A PoE 2 stack under a divine, in exalts too: "1.6c · 46 ex" (`exalt`: an
 * Exalted Orb's chaos price). From a divine up, the divines say enough.
 */
export function withExalts (total: string, chaos: number, rate: number | undefined, exalt: number | undefined): string {
  if (!(exalt != null && exalt > 0) || (rate && chaos >= rate * 0.94)) return total
  return `${total} · ${num(chaos / exalt)} ex`
}
