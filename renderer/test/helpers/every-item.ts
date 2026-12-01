// Every PoE 1 item the game data has, as a loot filter sees it on the ground
// in an area of the given level: each base in each rarity gear drops in,
// uniques, gems, cards, currency, maps. Items the filter can't tell apart
// (many uniques on one base) come once. For tests and reports that run all
// of them through a filter. Call loadGameData() and loadOwnTables() first.
import { buildCatalog, searchFacts } from '@/web/woke/loot-filter/item-search'
import type { SearchItem } from '@/web/woke/loot-filter/item-search'
import type { FilterRarity, ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { ownTables } from '@/web/woke/loot-filter/own-lists'

// Rows of the game data that never drop: "Viscera" is the name of the
// Viscera class itself, every real one has its own name.
const NOT_DROPS = new Set(['Viscera'])

export interface GroundItem {
  item: SearchItem
  rarity?: FilterRarity
  facts: ItemFacts
  // What a person reads: "Unique Kaom's Heart", "Rare Glorious Plate".
  label: string
}

export function everyItem (areaLevel: number): { items: GroundItem[], noClass: string[] } {
  const classes = new Map((ownTables.value?.lists ?? []).map(([n, c]) => [n, c] as [string, string]))
  const items: GroundItem[] = []
  const noClass: string[] = []
  const seen = new Set<string>()
  for (const it of buildCatalog()) {
    if (NOT_DROPS.has(it.name)) continue
    const rarities: Array<FilterRarity | undefined> = it.gear ? ['Normal', 'Magic', 'Rare'] : [undefined]
    for (const rarity of rarities) {
      const facts = searchFacts(it, { areaLevel, rarity, classes })
      // Gear as it lies on the ground: no sockets linked (a filter's socket
      // rules don't take it), its drop tier the lowest. Left unknown, every
      // rule on them would be skipped and the item land on a catch-all.
      if (it.gear && !/Maps?$/.test(facts.itemClass ?? '')) Object.assign(facts, { socketGroups: [], unidentifiedItemTier: rarity === 'Normal' ? 0 : 1 })
      if (!facts.itemClass) { noClass.push(`${it.kind} ${it.name}`); break }
      const key = [facts.itemClass, facts.baseType, facts.rarity, facts.replica, facts.transfigured, facts.filterBase].join('|')
      if (seen.has(key)) continue
      seen.add(key)
      const label = it.kind === 'Unique' ? `Unique ${it.name} (${it.baseType})` : `${rarity ? `${rarity} ` : ''}${it.name}`
      items.push({ item: it, rarity, facts, label })
    }
  }
  return { items, noClass }
}
