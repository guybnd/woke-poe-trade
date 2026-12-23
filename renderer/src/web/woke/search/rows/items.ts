// Ctrl+Space's price and item rows: the price list, a base's uniques, uniques
// by their mods, and items with no price. In PoE 2 its item cards
// (poe2/cards.ts) are the item rows, each with its price block, so the price
// list doesn't list them twice.
import { ITEM_BY_REF, isPoe2Data } from '@/assets/data'
import type { BaseType } from '@/assets/data/interfaces'
import { usePoeninja } from '@/web/background/Prices'
import type { PriceItem } from '../../market/types'
import { basesOfUnique, uniquesOnBase } from '../../shared/uniques-on-base'
import { cardEntry, itemEntry, onBaseEntry, priceEntry } from '../entries'
import type { Entry, Found, ItemEntry } from '../entries'
import { basesWithUniques, gameItems } from '../game-items'
import type { LookupCard } from '../lookups/types'
import { modSection } from '../mod-search'
import type { SearchPrices } from '../prices'
import type { SearchProvider } from '../provider'
import { PRICE_GROUP_LIMIT, baseUniqueName, closestName, groupKey, searchNamed, searchPrices, uniquePrices } from '../search'

// `itemsListed`: PoE 2's item cards are in, which list every item with more
// than the plain rows say.
export function itemRows (prices: SearchPrices, itemsListed: () => boolean): SearchProvider {
  return {
    id: 'items-and-prices',
    rows (q) {
      const items = prices.items.value
      const corrupted = prices.corrupted.value
      const priceRows = isPoe2Data() ? [] : items
      const groups = searchPrices(priceRows, q, { corrupted })
      const priced = prices.names.value
      const other = itemsListed()
        ? []
        : searchNamed(gameItems().filter(i => !priced.has(i.refName)), q, i => i.name, 8).map(info => itemEntry(info, prices.itemSub(info)))
      // A base brings its uniques: "shagreen" lists Three-step Assault.
      const bases = basesWithUniques(q)
      const listed = new Set(groups.map(groupKey))
      const onBase = uniquePrices(priceRows, new Set(bases.flatMap(b => uniquesOnBase(b.refName))), { corrupted })
        .filter(g => !listed.has(groupKey(g)))
      const shownBases = new Set(bases.map(b => b.refName))
      // Those with no price row still show, after the priced ones: a new league's
      // unpriced ones, and all of PoE 2's (Guy, 12 Dec: "Blood Price only showed
      // once I picked the base").
      const unpriced = otherUniquesOnBase(prices, priceRows, bases).filter(e => !other.some(o => o.id === e.id))
      return {
        items: [
          { label: 'Prices', entries: groups.map(priceEntry), capped: groups.length >= PRICE_GROUP_LIMIT },
          { label: bases.length === 1 ? `Uniques on ${bases[0].name}` : 'Uniques on these bases', entries: [...onBase.map(g => onBaseEntry(g, shownBases)), ...unpriced] },
          modSection(q, items, () => prices.uniqueNames.value, new Set([...listed, ...onBase.map(groupKey), ...other.map(e => e.id)]), corrupted),
          { label: 'Other items', entries: other }
        ],
        place: sections => tuckUnderBases(bases, sections)
      }
    }
  }
}

// The uniques on these bases the price rows don't list: PoE 1's with no
// price at all (any corruption), and in PoE 2, whose item cards stand in for
// price rows, every one with its loaded price or estimate (itemSub). Each
// says its base; priciest first, then by name.
function otherUniquesOnBase (prices: SearchPrices, rows: readonly PriceItem[], bases: readonly BaseType[]): ItemEntry[] {
  const names = new Set(bases.flatMap(b => uniquesOnBase(b.refName)))
  if (!names.size) return []
  const poe2 = isPoe2Data()
  const has = new Set(uniquePrices(rows, names, { limit: 1000 }).map(g => baseUniqueName(g.name)))
  const out: Array<{ entry: ItemEntry, chaos: number }> = []
  for (const b of bases) {
    for (const n of uniquesOnBase(b.refName)) {
      if (has.has(n)) continue
      has.add(n)
      const info = ITEM_BY_REF('UNIQUE', n)?.find(u => u.unique?.base === b.refName) ?? ITEM_BY_REF('UNIQUE', n)?.[0]
      if (!info) continue
      const chaos = poe2 ? usePoeninja().findPriceByQuery({ ns: 'UNIQUE', name: n, variant: undefined })?.chaos ?? -1 : -1
      const price = poe2 ? prices.itemSub(info) : prices.snapshot.value ? 'no price yet' : prices.none.value
      out.push({ entry: { ...itemEntry(info, `${b.name} · ${price}`), id: `i:UNIQUE:${info.name}` }, chaos })
    }
  }
  return out.sort((a, b) => b.chaos - a.chaos || a.entry.name.localeCompare(b.entry.name)).map(o => o.entry)
}

// A base's uniques go right under the base's own row, wherever it is (a
// price row, an item row, PoE 2's item card), indented (Guy's pick B, 12 Dec:
// "I have to pick the base and scroll down to see it"). A base with no row
// keeps them in the "Uniques on" group.
export function tuckUnderBases (bases: ReadonlyArray<Pick<BaseType, 'refName'>>, sections: Found[]): Found[] {
  const pool = sections.find(s => s.label.startsWith('Uniques on '))
  if (!pool || !bases.length) return sections
  const baseOf = (e: Entry): string | undefined => e.kind === 'price'
    ? basesOfUnique(baseUniqueName(e.group.name)).find(b => bases.some(x => x.refName === b))
    : e.kind === 'item' ? e.info.unique?.base : undefined
  const isRowOf = (e: Entry, b: string) => !e.under && (
    (e.kind === 'price' && e.group.type === 'BaseType' && e.group.name === b) ||
    (e.kind === 'item' && e.info.namespace === 'ITEM' && e.info.refName === b) ||
    (e.kind === 'lookup' && e.card.item?.namespace === 'ITEM' && e.card.item.name === b))
  const placed = new Set<string>()
  const out = sections.map(s => {
    if (s === pool) return s
    const entries: Entry[] = []
    for (const e of s.entries) {
      entries.push(e)
      const b = bases.find(b => !placed.has(b.refName) && isRowOf(e, b.refName))
      if (!b) continue
      placed.add(b.refName)
      for (const u of pool.entries) {
        if (baseOf(u) !== b.refName) continue
        // The base is right above: the row says its price, not the base again.
        const sub = u.kind === 'price' ? priceEntry(u.group).sub : u.sub.split(' · ').slice(1).join(' · ') || u.sub
        entries.push({ ...u, sub, under: true })
      }
    }
    return { ...s, entries }
  })
  return out.map(s => s === pool ? { ...s, entries: s.entries.filter(u => { const b = baseOf(u); return !b || !placed.has(b) }) } : s)
    .filter(s => s.entries.length)
}

// Every name the closest-name guess may land on: this game's items and prices.
function * allNames (items: readonly PriceItem[]) {
  for (const i of items) yield i.name
  for (const i of gameItems()) yield i.name
}
/** The item a letter or two away from a query that found nothing: its row, or
 *  only its name when it has none. `cards`: the cards a search gives. */
export function closestItem (prices: SearchPrices, q: string, cards: (q: string) => LookupCard[]): { name: string, entry?: Entry } | null {
  const items = prices.items.value
  const name = closestName(allNames(items), q)
  if (!name) return null
  if (isPoe2Data()) {
    // woke: a PoE 2 item is its item card, as everywhere in the list.
    const card = cards(name).find(c => c.item?.name === name || c.name === name)
    if (card) return { name, entry: cardEntry(card) }
  } else {
    const group = searchPrices(items.filter(i => i.name === name), name, { limit: 1 })[0]
    if (group) return { name, entry: priceEntry(group) }
  }
  const info = gameItems().find(i => i.name === name)
  return { name, ...info ? { entry: itemEntry(info, prices.itemSub(info)) } : {} }
}
