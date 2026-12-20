// Exchange items poe.ninja prices exactly (currency, fragments, scarabs…), and
// fixed items it prices by name (cards, beasts, keys: fixedPriceItem):
// the price check shows that cached price as its verdict and searches the
// exchange only on a click, so a check spends no trade search by itself.
// Pure: no Vue or IO.

// The poe.ninja row for the exact item is exactDetailsId (price-check/trends/getDetailsId.ts).

import { VARIABLE_ITEMS } from '../shared/variable-set'
import { isCorpse } from '../shared/corpses'
import { isPoe2Data } from '@/assets/data'
import { worthADivine } from '../ui/format'
import { inDivines, priceUnit } from '../ui/small-unit'

const VARIABLE = VARIABLE_ITEMS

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

/** A PoE 1 Scrying Orb with its map area read: poe.ninja prices it by that area. PoE 2 has none. */
export function isScryingOrbByArea (item: Pick<FixedItem, 'info' | 'mapArea'>): boolean {
  return item.info.refName === 'Scrying Orb' && item.mapArea != null && !isPoe2Data()
}

// Their price is in their text, not their name, so poe.ninja's price isn't theirs.
const PRICED_BY_TEXT = new Set(['Chronicle of Atzoatl', 'Expedition Logbook', 'Mercenary Warrant', 'Filled Coffin', 'Inscribed Ultimatum'])

/**
 * Not sold on the exchange, but one fixed thing poe.ninja prices by name
 * (Guy's picks, WOKEPOET-480): divination cards, captured beasts, and items
 * such as reliquary keys, Wombgifts, Ducats and corpses. Not one whose price
 * follows an area level (Forbidden Tome) or stored experience (Facetor's Lens):
 * poe.ninja's row by name isn't its price. A PoE 1 Scrying Orb is, by its map
 * area: poe.ninja lists one row per area ("Desert Spring"), and getDetailsId
 * asks for that one (Scrying Orbs pick A, 2026-12-20). An area with no row
 * has no price, so it searches trade as before.
 * A corpse has no mods to roll and its item level doesn't change its price
 * (Guy, 2026-11-26), so it gets the quick card too.
 */
export function fixedPriceItem (item: FixedItem): boolean {
  const { info } = item
  if (info.tradeTag || PRICED_BY_TEXT.has(info.refName)) return false
  // A beast's copy can show a level the search never uses.
  if (info.namespace === 'DIVINATION_CARD' || info.namespace === 'CAPTURED_BEAST') return true
  if (info.namespace !== 'ITEM' || info.craftable) return false
  if (isScryingOrbByArea(item)) return true
  if (item.areaLevel != null || (item.storedExperience ?? 0) > 0 || item.mapArea != null) return false
  // A Wombgift's level band is part of its poe.ninja row (getDetailsId).
  return item.itemLevel == null || info.refName.endsWith('Wombgift') || isCorpse(info.refName)
}

/**
 * The kinds of item the instant poe.ninja card is for, when poe.ninja has its
 * row: exchange items, the fixed items above, and gems (with their corruption
 * targets, WOKEPOET-916; PoE 2's are its lineage supports, its uncut gems being currency).
 */
export function instantCardKind (item: FixedItem & { category?: string, gemLevel?: number, imbuedGem?: boolean }, ninjaVariant?: string): boolean {
  if (item.info.tradeTag || fixedPriceItem(item)) return true
  if (item.category !== 'Gem') return false
  // A PoE 1 imbued gem: poe.ninja's row is the gem and its support, whatever
  // the level (getDetailsId: variant "Cast On Critical Strike"), so it's the
  // gem's own (imbued gems pick A, 2026-12-20).
  if (item.imbuedGem) return !isPoe2Data() && ninjaVariant != null
  // PoE 2's gem rows on poe.ninja are its lineage supports, one row each by name
  // (1.0's copies show no level): the row is the gem's.
  if (isPoe2Data() && ninjaVariant == null) return true
  return gemRowIsOwn(item.gemLevel, ninjaVariant)
}

/**
 * poe.ninja's row is the gem's own level: "20/20" for a 20/20, "3" for a level 3
 * Enlighten. A gem under 20 (a 15/20, a 5/20 Awakened Multistrike) is looked up
 * as its level 1 row ("1/20"), whose price isn't the gem's: it gets the window.
 */
export function gemRowIsOwn (gemLevel: number | undefined, ninjaVariant: string | undefined): boolean {
  const m = /^(\d+)/.exec(ninjaVariant ?? '')
  return m != null && Number(m[1]) === (gemLevel ?? 1)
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

/**
 * PoE 2: an unidentified unique the price check has a unique for (guessed from
 * its art or picked): poe.ninja's price for that unique is the verdict, and
 * live offers wait for a click (PoE 2 gaps pick A, 2026-12-01).
 */
export function isPoe2UnidUnique (item: { rarity?: string, isUnidentified: boolean, uniqueBase?: unknown }): boolean {
  return item.rarity === 'Unique' && item.isUnidentified && item.uniqueBase != null && isPoe2Data()
}

// ---- How a poe.ninja price reads on the instant card and the verdict ----

function num (v: number): string {
  if (Math.round(v) >= 1000) return Math.round(v).toLocaleString('en-US')
  if (v >= 100) return String(Math.round(v))
  if (v >= 10) return String(Number(v.toFixed(1)))
  return String(Number(v.toPrecision(2)))
}

export interface NinjaPrice {
  /** "34c", "2.4 div", or "281 per c" for items under a chaos (PoE 2: "46 ex", "12 per ex"). */
  main: string
  /** `main` is the price of one ("each"); false for "N per c". */
  each: boolean
  /** The other way round: "225 per div", or "2,340c" for a div price. */
  sub: string | null
}

/**
 * How an item under a divine reads: 'c' is "34c" or "281 per c", 'div' is
 * how many a divine buys ("5.3 per div"), or "0.4 div" from a tenth of a
 * divine up. A price of a divine or more always reads in div. In PoE 2, 'c'
 * is the small unit, exalts. The player's unit decides it (Guy's pick where A,
 * 2026-12-19: Divines reads 'div').
 */
export type CheapUnit = 'c' | 'div'

/** The player's unit as a poe.ninja price under a divine reads it. */
export function cheapUnit (): CheapUnit {
  return priceUnit.value === 'div' ? 'div' : 'c'
}

/**
 * One item at `chaos`, with `rate` chaos to a divine (unknown: undefined). A
 * Divine Orb reads in chaos. `unit`: how a price under a divine reads.
 * `exalt`: PoE 2's Exalted Orb in chaos (Guy's pick P1 A, 2026-12-01): its
 * small unit, so under a divine it reads "46 ex" or "12 per ex", and a Divine
 * Orb in exalts.
 */
export function ninjaPrice (chaos: number, rate: number | undefined, divine = false, unit: CheapUnit = 'c', exalt?: number): NinjaPrice {
  if (!(chaos > 0)) return { main: '—', each: false, sub: null }
  const ex = exalt != null && exalt > 0 ? exalt : undefined
  const inSmall = ex
    ? (chaos < ex ? `${num(ex / chaos)} per ex` : `${num(chaos / ex)} ex`)
    // Under a chaos "0c" says nothing: how many a chaos buys does.
    : (chaos < 1 ? `${num(1 / chaos)} per c` : `${num(chaos)}c`)
  const smallEach = chaos >= (ex ?? 1)
  if (divine) return { main: ex ? inSmall : `${num(chaos)}c`, each: true, sub: null }
  if (rate && worthADivine(chaos, rate)) return { main: `${num(chaos / rate)} div`, each: true, sub: ex ? `${num(chaos / ex)} ex` : `${num(chaos)}c` }
  if (!rate) return { main: inSmall, each: smallEach, sub: null }
  const inDiv = chaos * 10 >= rate ? `${num(chaos / rate)} div` : `${num(rate / chaos)} per div`
  const divEach = chaos * 10 >= rate
  if (unit === 'div') return { main: inDiv, each: divEach, sub: inSmall }
  return { main: inSmall, each: smallEach, sub: inDiv }
}

/** What a stack is worth: "238c", "1.4 div", "0.07c"; in PoE 2 under a divine "46 ex" (`exalt`, see ninjaPrice). Divines picked: always div. */
export function ninjaTotal (chaos: number, rate: number | undefined, exalt?: number): string {
  if (rate && (inDivines(rate) || worthADivine(chaos, rate))) return `${num(chaos / rate)} div`
  if (exalt != null && exalt > 0) return `${num(chaos / exalt)} ex`
  return `${num(chaos)}c`
}

/**
 * 0.1 to 1 divine in chaos, in tenths: the side panel of the Divine Orb and
 * Chaos Orb instant cards (Guy, 2026-11-23), for paying part of a divine.
 * PoE 2 (`exalt`): in exalts.
 */
export function divineTenths (rate: number, exalt?: number): Array<{ div: string, chaos: string }> {
  const ex = exalt != null && exalt > 0 ? exalt : undefined
  return Array.from({ length: 10 }, (_, i) => {
    const f = (i + 1) / 10
    const part = rate * (i + 1) / 10
    return { div: `${i === 9 ? '1' : f.toFixed(1)} div`, chaos: ex ? `${num(Math.round(part / ex))} ex` : `${num(Math.round(part))}c` }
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
