// Ctrl+Space in PoE 2 names the loot filter step that takes an item, from the
// live filter (the store the Loot filter tool publishes). It waited on the
// retired PoE 2 editor's store, which nothing set, so it never answered.
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { effectScope, shallowRef } from 'vue'
import { publishActiveFilter } from '@/web/woke/loot-filter/active-filter'
import type { LootFilterStore } from '@/web/woke/loot-filter/store'
import { ownTables } from '@/web/woke/loot-filter/own-lists'
import { settleDoc } from '@/web/woke/loot-filter/match'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { provider } from '@/web/woke/loot-filter/poe2/search'
import type { LookupContext } from '@/web/woke/search/lookups/types'
import { fixture } from '../../helpers/game-data'
import { poe2, poe2Filter, poe2Prices, setupPoe2Filter, teardownPoe2Filter } from '../../helpers/poe2/poe2-filter'

const heard = vi.hoisted(() => [] as Array<(e: { topic: string, data: unknown }) => void>)
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: (_: string, f: (typeof heard)[number]) => { heard.push(f); return { abort () {} } } }, Host: {} }))
vi.mock('@/web/Config', () => ({ AppConfig: () => undefined, saveConfig () {} }))

const areaLevel = shallowRef<number | null>(82)
function publish (level: string) {
  publishActiveFilter({
    doc: shallowRef(settleDoc(poe2Filter(level))),
    areaLevel,
    config: { fallbackAreaLevel: 83 },
    stepHold: shallowRef(null),
    prices: { lootLookup: shallowRef(poe2Prices().loot), items: shallowRef([]), currentLeague: shallowRef('Standard'), doubt: () => false }
  } as unknown as LootFilterStore)
}
const ask = (q: string) => effectScope().run(() => provider.lookup()(q, {} as LookupContext))!

beforeAll(async () => {
  await setupPoe2Filter()
  ownTables.value = poe2.own
}, 60_000)
afterAll(() => { ownTables.value = null; teardownPoe2Filter() })
beforeEach(() => { areaLevel.value = 82 })

describe('Ctrl+Space in PoE 2: which loot filter step takes this item', () => {
  it('a Divine Orb: shown, by its Loot tab section and step', () => {
    publish('3-STRICT')
    const [card] = ask('divine orb')
    expect(card).toMatchObject({ group: 'Loot filter', name: 'Divine Orb', icon: 'fas fa-filter', actions: [{ tool: 'woke-loot-filter' }] })
    expect(card.sub).toMatch(/^Shown by Loot › .+, Tink$/)
  })

  it('follows the Strictness: a cheap orb shows at Soft, hides at Uber plus strict', () => {
    publish('0-SOFT')
    expect(ask('orb of transmutation')[0].sub).toMatch(/^Shown by /)
    publish('6-UBER-PLUS-STRICT')
    expect(ask('orb of transmutation')[0]).toMatchObject({ icon: 'fas fa-eye-slash', sub: expect.stringMatching(/^Hidden by /) })
  })

  it("the base of a real PoE 2 unique answers as a unique, and the area you're in counts", () => {
    publish('6-UBER-PLUS-STRICT')
    const base = itemFacts(fixture('poe2/UniqueItem.txt'), null).baseType!
    expect(ask(base)[0]).toMatchObject({ name: base, sub: expect.stringMatching(/^Unique: Shown by /) })
    const at = (lvl: number) => { areaLevel.value = lvl; return ask('waystone (tier 1)')[0].sub }
    expect([at(65), at(82)]).toEqual([expect.stringMatching(/^Shown/), expect.stringMatching(/^Hidden/)])
  })

  it('at most three cards, the exact name first; nothing under three letters', () => {
    publish('3-STRICT')
    const cards = ask('chaos orb')
    expect(cards.length).toBeLessThanOrEqual(3)
    expect(cards[0].name).toBe('Chaos Orb')
    expect(ask('ch')).toEqual([])
  })

  it('the native app is asked about the items found, and its answers make the cards', () => {
    publishActiveFilter(null as unknown as LootFilterStore)
    expect(ask('divine orb')).toEqual([])
    const told: Array<{ filterTakes: Record<string, object> }> = []
    vi.stubGlobal('wokeNative', ['woke-loot-filter'])
    vi.stubGlobal('window', { wokeTell: (x: unknown) => told.push(x as (typeof told)[number]) })
    try {
      expect(ask('divine orb')).toEqual([])
      expect(told[0].filterTakes['item|Divine Orb']).toMatchObject({ baseType: 'Divine Orb', itemClass: 'Stackable Currency' })
      heard.forEach(f => f({ topic: 'loot-filter-takes', data: { 'item|Divine Orb': { shown: true, where: 'Loot › Orbs, Tink' } } }))
      expect(ask('divine orb')[0]).toMatchObject({ name: 'Divine Orb', icon: 'fas fa-filter', sub: 'Shown by Loot › Orbs, Tink' })
      // The same words again at once don't ask twice.
      expect(told.length).toBe(1)
    } finally { vi.unstubAllGlobals() }
  })
})
