// Prices for stash items from the poe.ninja data the app already downloads.
// Never a trade search: rares and other gear without a poe.ninja row stay
// unpriced. An unidentified rolled unique (Watcher's Eye...) takes the unid
// trade price another window saved, else stays unpriced.
import { usePoeninja } from '@/web/background/Prices'
import { graphGaps, loadedDays, pricedOnlyToday } from '../market/parse'
import { judgedGraph } from '../market/past'
import type { PriceLine } from '../market/past'
import { THIN_GAPS } from '../market/types'
import { priceHistory } from './history'
import { STACKED_DECK, cardCap, cardChance } from '../shared/card-cap'
import { useUnidPrice } from '../shared/price'
import { VARIABLE_ITEMS } from '../shared/unid-prices'
import { cheapestRow, isMapDropRow, isRunicBase, itemChaos, withoutRunicBases } from '../shared/price-row'
import { uniqueFromArt } from '../shared/unid-art'
import { MOD_KEYED_UNIQUES, forbiddenQuery, modKeyedVariant, shrineBeltQuery } from '../shared/unique-mod-variant'
import { isPoe2Data } from '@/assets/data'
import { categoryOfSlug, gemVariant, giftLevel, isRolledMap, isUniqueFrame, mapBase, modKind } from './valuation'
import type { Priced, PriceOf, StashItemLike } from './valuation'

interface Row { name?: string, chaos: number, variant?: string, graph?: Array<number | null>, recorded?: number[] }

// Gems by poe.ninja's variant (gemVariant), else the cheapest. A gem listed
// at its own level (Awakened 5, Enlighten 3) is found by that first.
function gemRow (rows: Row[], item: StashItemLike): Row | undefined {
  const exact = gemVariant(item, true)
  const want = gemVariant(item)
  return rows.find(r => r.variant === exact) ?? rows.find(r => r.variant === want) ?? cheapestRow(rows)
}

// poe.ninja's base type rows ("86", "Shaper 85"): a price for a crafting
// base at that item level, never for a plain white item.
const BASE_TYPE_VARIANT = /^(\d+|(Shaper|Elder|Crusader|Hunter|Redeemer|Warlord|Searing Exarch|Eater of Worlds)\b.*)$/

// The variant of every poe.ninja Valdo Map row (and of no other item row).
const VALDO_VARIANT = 'T0'

// PoE 1 uniques poe.ninja prices only by a mod (Mageblood's flask count,
// Grand Spectrum's kind, a Forbidden jewel's notable, Screams of the
// Desiccated's shrine buffs): that mod, for the
// cache key. A Wombgift's level too. Empty for every other item.
function modKey (item: StashItemLike): string {
  return isPoe2Data() ? '' : modKind(item) ?? ''
}

// "Imperial Bow, 6L", or "6L" alone: a unique with that many linked sockets.
const LINKED = /(?:^|, )(\d)L$/
const linksOf = (r: Row): number => Number(LINKED.exec(r.variant ?? '')?.[1] ?? 0)

// The row of a unique with 5 or 6 links, on its own base when it can have
// several. Left out: one poe.ninja had no price for on 3 of the last 7 days
// (Arborix 6-linked at 1,740c on none of them, against 8c), and one under the
// unlinked price. 6 links with no such row count as 5: never less than those.
function linkedRow (rows: Row[], links: number, base: string, plain: Row | undefined, gapsOf: (row: PriceLine) => number): Row | undefined {
  const all = rows.filter(r => linksOf(r) === links)
  const own = all.filter(r => r.variant!.split(', ').includes(base))
  const row = cheapestRow((own.length ? own : all).filter(r => gapsOf(r) < THIN_GAPS))
  if (row && !(plain && row.chaos < plain.chaos)) return row
  return links > 5 ? linkedRow(rows, links - 1, base, plain, gapsOf) : undefined
}

// An unidentified unique the stash names by its base only, told by its art:
// valued and counted as the identified one, so identifying it isn't profit.
// Not a rolled one (Watcher's Eye...): its unid price is its own (below).
export function identifyUnid (item: StashItemLike): string | null {
  if (!isUniqueFrame(item.frame) || item.name) return null
  const unid = uniqueFromArt(item.baseType || item.typeLine, item.icon)
  return unid && !VARIABLE_ITEMS.has(unid) ? unid : null
}

export function ninjaPriceOf (): PriceOf {
  const ninja = usePoeninja()
  const unidOf = useUnidPrice()
  const cache = new Map<string, Priced | null>()
  const divine = ninja.xchgRate.value ?? null
  // Days the league has prices for, so a new league's items aren't all thin.
  const days = loadedDays()
  // Thin market (poe.ninja had no price on 3+ of the last 7 days): one fake
  // listing can set its price (valuation.ts holds a sudden jump).
  const gapsOf = (row: PriceLine) => graphGaps(judgedGraph(row), days)
  // For the drop-rate check on cards (shared/card-cap.ts).
  let deck: number | null | undefined
  const deckChaos = () => {
    if (deck === undefined) deck = itemChaos(ninja, STACKED_DECK)
    return deck
  }

  function lookup (item: StashItemLike): Priced | null {
    const p = find(item)
    if (p) {
      const gaps = gapsOf(p)
      p.gaps = gaps
      if (gaps >= THIN_GAPS) p.thin = true
      if (pricedOnlyToday(judgedGraph(p), days)) p.oneDay = true
    }
    return p
  }

  function find (item: StashItemLike): Priced | null {
    if (item.typeLine === 'Chaos Orb') return { chaos: 1, category: 'currency' }
    if (item.typeLine === 'Divine Orb' && divine) return { chaos: divine, category: 'currency' }
    if (item.frame === 6) {
      const row = ninja.findPriceByQuery({ ns: 'DIVINATION_CARD', name: item.typeLine, variant: undefined })
      if (!row) return null
      const cap = cardCap(cardChance(item.typeLine), deckChaos())
      return { chaos: row.chaos, category: 'cards', graph: row.graph, recorded: row.recorded, history: priceHistory('DIVINATION_CARD', item.typeLine), ...(cap != null ? { cap } : {}) }
    }
    // A Valdo Map: poe.ninja lists each by its own name ("Tempting Vine"), one
    // row each, all with variant "T0" (no other item row has it). An area name
    // can be an item's too ("Torture Cage"), so only that variant counts.
    if (item.typeLine === 'Valdo Map' && item.name) {
      const row = ninja.findPriceByQuery({ ns: 'ITEM', name: item.name, variant: VALDO_VARIANT })
      return row ? { chaos: row.chaos, category: 'other', graph: row.graph, recorded: row.recorded } : null
    }
    if (isUniqueFrame(item.frame)) {
      const name = item.name || item.typeLine
      const plainName = name.replace(/^Foulborn /, '')
      if (!isPoe2Data()) {
        // An identified Forbidden Flame or Flesh: its notable's row. A notable
        // poe.ninja doesn't list falls back to the plain jewel's row below.
        const forbidden = forbiddenQuery(name, item.mods ?? [])
        const fRow = forbidden && ninja.findPriceByQuery(forbidden)
        if (forbidden && fRow) return { chaos: fRow.chaos, category: 'gear', graph: fRow.graph, recorded: fRow.recorded, history: priceHistory('ITEM', forbidden.name, forbidden.variant) }
        // Screams of the Desiccated: its shrine buffs' row (ShrineBelt list).
        // Buffs unread, unknown or not listed, or a Foulborn one (poe.ninja has
        // no Foulborn buff rows): the plain belt's row below.
        const shrine = shrineBeltQuery(name, item.mods ?? [])
        const sRow = shrine && ninja.findPriceByQuery(shrine)
        if (shrine && sRow) return { chaos: sRow.chaos, category: 'gear', graph: sRow.graph, recorded: sRow.recorded, history: priceHistory('ITEM', shrine.name, shrine.variant) }
        // Mageblood, Grand Spectrum: every row names the mod ("5 Flasks, Heavy
        // Belt"). Unread (no mod lines, unidentified): unpriced, never the
        // cheapest kind's (a 5-flask Mageblood counted as a 2-flask one).
        if (MOD_KEYED_UNIQUES.has(plainName)) {
          const key = modKeyedVariant(plainName, item.mods ?? [])
          const keyed = key ? (ninja.findPricesByName('UNIQUE', name) as Row[]).find(r => r.variant?.startsWith(`${key}, `)) : undefined
          return keyed ? { chaos: keyed.chaos, category: 'gear', graph: keyed.graph, recorded: keyed.recorded, history: priceHistory('UNIQUE', name, keyed.variant) } : null
        }
      }
      const rows = ninja.findPricesByName('UNIQUE', name) as Row[]
      const exact = ninja.findPriceByQuery({ ns: 'UNIQUE', name, variant: undefined })
      // A PoE 2 unique on a Runemastered or Runeforged base is that row; any
      // other, its own base's (shared/price-row.ts withoutRunicBases).
      const runic = isRunicBase(item.typeLine) ? rows.find(r => r.variant === item.typeLine) : undefined
      const plain = exact ?? runic ?? cheapestRow(withoutRunicBases(rows.filter(r => !linksOf(r)))) ?? undefined
      const links = item.links ?? 0
      const row = (links >= 5 ? linkedRow(rows, links, item.baseType || item.typeLine, plain, gapsOf) : undefined) ?? plain ??
        // Only linked rows (Tabula Rasa, Shadowstitch): never for one known to have fewer links.
        (item.links == null || links >= 5 ? cheapestRow(rows.filter(r => !links || linksOf(r) <= links)) : undefined)
      return row ? { chaos: row.chaos, category: 'gear', graph: row.graph, recorded: row.recorded, history: priceHistory('UNIQUE', name, row.variant) } : null
    }
    if (item.frame === 4) {
      const row = gemRow(ninja.findPricesByName('GEM', item.typeLine) as Row[], item) ??
        ninja.findPriceByQuery({ ns: 'GEM', name: item.typeLine, variant: undefined }) ?? undefined
      return row ? { chaos: row.chaos, category: 'gear', graph: row.graph, recorded: row.recorded, variant: row.variant, history: priceHistory('GEM', item.typeLine, row.variant) } : null
    }
    // Currency, fragments, scarabs, essences, maps...: listed by name.
    const exact = ninja.findPriceByQuery({ ns: 'ITEM', name: item.typeLine, variant: undefined })
    if (exact) {
      // url: https://poe.ninja/poe1/economy/<league>/<category>/<item>
      const slug = exact.url.split('/')[6] ?? ''
      return { chaos: exact.chaos, category: categoryOfSlug(slug), graph: exact.graph, recorded: exact.recorded, history: priceHistory('ITEM', item.typeLine) }
    }
    const rows = ninja.findPricesByName('ITEM', item.typeLine) as Row[]
    // A Wombgift: its own level's row; that one missing, or its level unread, a map drop's.
    const level = giftLevel(item)
    const gift = rows.find(r => level != null && r.variant === level) ?? rows.find(isMapDropRow)
    if (gift) return { chaos: gift.chaos, category: 'other', graph: gift.graph, recorded: gift.recorded, variant: gift.variant, history: priceHistory('ITEM', item.typeLine, gift.variant) }
    const any = cheapestRow(rows
      .filter(r => r.variant !== VALDO_VARIANT && !(item.frame === 0 && !item.mapTier && BASE_TYPE_VARIANT.test(r.variant ?? ''))))
    return any ? { chaos: any.chaos, category: 'other', graph: any.graph, recorded: any.recorded, history: priceHistory('ITEM', item.typeLine, any.variant) } : null
  }

  const priceOf: PriceOf = (item) => {
    // Magic and rare maps (Nightmare Maps drop rare): poe.ninja prices a map
    // by its base, whatever its rarity.
    if (isRolledMap(item)) {
      item = { ...item, name: '', typeLine: mapBase(item), frame: 0 }
    }
    // Other magic and rare items: no poe.ninja price, and no trade searches.
    if (item.frame === 1 || item.frame === 2) return null
    // Unidentified uniques are named by their base only. A rolled one's one
    // poe.ninja price is a guess at the hidden roll, so only its saved unid
    // price counts. Read each time, not cached: a check saves it later.
    // Any other is priced as the identified one.
    if (isUniqueFrame(item.frame) && !item.name) {
      const unid = uniqueFromArt(item.baseType || item.typeLine, item.icon)
      if (unid && VARIABLE_ITEMS.has(unid)) {
        const q = unidOf(unid)
        return q ? { chaos: q.chaos, category: 'gear' } : null
      }
      if (unid) item = { ...item, name: unid }
    }
    const key = `${item.frame}|${item.name}|${item.typeLine}|${item.name ? '' : item.icon}|${item.gemLevel}|${item.quality}|${item.corrupted}|${item.links}|${modKey(item)}`
    if (!cache.has(key)) {
      let p: Priced | null = null
      try { p = lookup(item) } catch { p = null }
      cache.set(key, p)
    }
    return cache.get(key)!
  }
  priceOf.identify = identifyUnid
  return priceOf
}
