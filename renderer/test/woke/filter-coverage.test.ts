// Every PoE 1 item reaches a rule of ours (Guy 2026-12-01, WOKEPOET-857, pick
// C on the reference filter gap page): each base, unique, gem, card and
// currency the game data has must land on a rule woke wrote or a class rule of
// our own skeleton, never the pink catch-all at its bottom (own-base.ts, tier
// "unknown"). A new league item with no rule fails here, before a player
// sees it pink. PoE 2 has its own skeleton and pink catch-all (own-base2.ts):
// test/woke/poe2/loot-filter-port.test.ts checks every Loot row item, gear
// base and real PoE 2 copy (testing/fixtures/poe2) against it.
import { describe, it, expect, beforeAll } from 'vitest'
import { matchItem } from '@/web/woke/loot-filter/match'
import { OWN_REST_TYPE } from '@/web/woke/loot-filter/own-base'
import { loadOwnTables } from '@/web/woke/loot-filter/own-lists'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { loadGameData } from '../helpers/game-data'
import { ownFilter } from '../helpers/own-filter'
import { everyItem } from '../helpers/every-item'

beforeAll(async () => { await loadGameData(); await loadOwnTables() }, 60000)

const isPink = (b: { type: string | null, tier: string | null } | undefined) => !b || (b.type === OWN_REST_TYPE && b.tier === 'unknown')

describe('every PoE 1 item reaches a rule of ours', () => {
  it('no base, unique, gem, card or currency falls to the pink catch-all', () => {
    // The default strictness (Regular), in maps and while levelling.
    const doc = ownFilter('1-REGULAR')
    const pink = new Set<string>()
    for (const areaLevel of [83, 40]) {
      const { items, noClass } = everyItem(areaLevel)
      expect(items.length).toBeGreaterThan(3000)
      // An item the data gives no class: tell guessClass (item-search.ts)
      // its filter Class, or it can't be checked.
      expect(noClass).toEqual([])
      for (const g of items) {
        if (isPink(matchItem(doc, g.facts, { brief: true }).final?.block)) pink.add(`${g.label} (${g.facts.itemClass}, area ${areaLevel})`)
      }
    }
    expect([...pink].sort()).toEqual([])
  }, 60000)

  it('would catch an item no rule knows', () => {
    const odd = { name: 'Odd Thing', baseType: 'Odd Thing', itemClass: 'Odd Things', rarity: 'Normal', areaLevel: 83, influences: [], explicitModNames: [] } as unknown as ItemFacts
    expect(isPink(matchItem(ownFilter('1-REGULAR'), odd, { brief: true }).final?.block)).toBe(true)
  })
})
