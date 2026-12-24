// poe.ninja lists PoE 1's Wombgifts by item level, and the low ones cost the
// most. One you own goes by its own level; one known only by name is a tier 15
// map's drop, in every tool. PoE 2's have one plain row (none in our saved PoE 2
// load, so that row is made up). PoE 1's prices are a real load (helpers/price-feeds.ts).
import { afterEach, describe, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { findRow, findRowByName, findVariants, splitJsonBlob, type PriceDatabase } from '@/web/background/price-blob'
import { useGameData } from '@/assets/data'
import { isMapDropRow, pickRow, wombgiftLevel } from '@/web/woke/shared/price-row'
import { priceGroup } from '@/web/woke/mechanics/data'
import { priceLines } from '@/web/woke/atlas/loadout'
import { priceLookup } from '@/web/woke/loot-filter/economy'
import type { PriceItem } from '@/web/woke/market/types'
import { FEEDS } from '../helpers/price-feeds'

let db: PriceDatabase
vi.mock('@/web/background/Prices', () => ({
  usePoeninja: () => ({
    updatedAt: ref(1),
    xchgRate: ref(200),
    findPriceByQuery: (q: Parameters<typeof findRow>[1]) => {
      const r = findRow(db, q)
      return r ? { ...r.info, url: 'https://poe.ninja/poe1/economy/covens/wombgifts/x' } : null
    },
    findPricesByName: (ns: string, name: string) => findVariants(db, ns, name)
  })
}))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ leagueId: 'Covens' }) }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => null }))
vi.mock('@/web/woke/market/hook', () => ({ lastWokePrices: () => null }))
vi.mock('@/web/woke/shared/price', () => ({ useUnidPrice: () => () => null }))
vi.mock('@/web/woke/shared/unid-art', () => ({ uniqueFromArt: () => null }))
const { ninjaPriceOf } = await import('@/web/woke/net-worth/prices')
const { baselineOf, diffStash, itemKey, kindBaseline, kindPrefs, valueStash } = await import('@/web/woke/net-worth/valuation')
const { lineTip, plainItemName } = await import('@/web/woke/net-worth/tips')

const { saleMenuRef, saleTip } = await import('@/web/woke/net-worth/sale-tip')
const { countHeld } = await import('@/web/woke/ui/tooltip/held')
const poe1 = splitJsonBlob(await FEEDS.poe1())
const poe2 = splitJsonBlob(JSON.stringify({ itemOverviews: [{ type: 'Wombgift', lines: [{ name: 'Lavish Wombgift', chaos: 3, graph: [0, 0, 0, 0, 0, 0, 0] }] }] }))
const gift = (name: string, ilvl?: number, stack = 1) => ({ name: '', typeLine: name, baseType: name, frame: 5, stack, icon: '', ...(ilvl ? { ilvl } : {}) })
const read = (items: Array<ReturnType<typeof gift>>, prefs?: Parameters<typeof valueStash>[2]) =>
  valueStash([{ id: 't', name: 'Breach', items }], ninjaPriceOf(), prefs)
const ANCIENT = 'Ancient Wombgift'

afterEach(() => useGameData('poe1'))

describe('PoE 1', () => {
  it('a level goes with the highest poe.ninja lists that it reaches', () => {
    expect([1, 40, 67, 68, 74, 75, 82, 83, 84, 100].map(l => wombgiftLevel(ANCIENT, l))).toEqual(['40', '40', '40', '68', '68', '75', '75', '75', '84', '84'])
    expect(wombgiftLevel('Divine Orb', 82)).toBeNull()
    // Gear listed by level is not taken for a drop.
    expect(isMapDropRow({ name: 'Imperial Bow', variant: '75' })).toBe(false)
  })

  it('known by name only: the tier 15 row in every tool', () => {
    db = poe1
    const rows = findVariants(db, 'ITEM', ANCIENT)
    expect(rows.map(r => [r.variant, r.chaos])).toEqual(expect.arrayContaining([['40', 174], ['68', 54.8], ['75', 14], ['84', 14]]))
    const items = rows.map(r => ({ ...r, type: 'Wombgift', variant: r.variant ?? '' })) as unknown as PriceItem[]
    for (const list of [items, [...items].reverse()]) {
      expect(pickRow(list)?.variant).toBe('75')
      expect(priceGroup({ label: '' }, list)[0].item.variant).toBe('75')
      expect(priceGroup({ label: '', cheapest: true }, list)[0].item.variant).toBe('75')
      expect(priceLines([{ qty: 1, name: ANCIENT }], list)[0].item?.variant).toBe('75')
    }
    expect(findRowByName(db, 'ITEM', ANCIENT)?.variant).toBe('75')
    // Not just the cheapest: a dearer tier 15 row is still the one taken.
    expect(pickRow([{ name: ANCIENT, variant: '84', chaos: 1 }, { name: ANCIENT, variant: '75', chaos: 9 }])?.chaos).toBe(9)
  })

  it('Net worth counts each one at its own level', () => {
    db = poe1
    const v = read([gift(ANCIENT, 40), gift(ANCIENT, 68), gift(ANCIENT, 83, 2), gift(ANCIENT)])
    expect(v.lines.map(l => [l.name, l.count, l.unitChaos, l.variant])).toEqual([
      ['Ancient Wombgift (Level 40+)', 1, 174, '40'],
      ['Ancient Wombgift (Level 68+)', 1, 54.8, '68'],
      ['Ancient Wombgift (Level 75+)', 2, 14, '75'],
      // Level unread.
      ['Ancient Wombgift', 1, 14, '75']
    ])
    expect(v.chaos).toBeCloseTo(174 + 54.8 + 28 + 14)
    // Marked as a plain item, not currency: the same.
    expect(read([{ ...gift(ANCIENT, 40), frame: 0 }]).chaos).toBe(174)
    // The hover asks for the same row.
    expect(lineTip(v.lines[0])).toMatchObject({ name: ANCIENT, variant: '40', menu: { name: ANCIENT, variant: '40' } })
    expect(plainItemName(v.lines[0].name)).toBe(ANCIENT)
  })

  it('a read saved before levels had their own lines: nothing came or went', () => {
    db = poe1
    const before = baselineOf(read([gift(ANCIENT, undefined, 3)]))
    expect(diffStash(before, read([gift(ANCIENT, 40), gift(ANCIENT, 82, 2)]), 2)).toMatchObject({ added: [], removed: [], netChaos: 0 })
    // The old price isn't the one a level 40 one is held at.
    expect(kindBaseline(before, [gift(ANCIENT, 40)])![itemKey(gift(ANCIENT, 40))]).toBeUndefined()
    // One more is the only gain.
    expect(diffStash(before, read([gift(ANCIENT, 82, 4)]), 2)).toMatchObject({ removed: [], netChaos: 14 })
  })

  it('your own price and leave out carry over to the levels held, once', () => {
    db = poe1
    const key = (l: number) => itemKey(gift(ANCIENT, l))
    // Kinds were already moved over once (the version before).
    const moved = kindPrefs({ prices: { [ANCIENT]: 50 }, ignored: ['Lavish Wombgift'], kindsLeft: [] }, [gift(ANCIENT, 40), gift('Lavish Wombgift', 75)])
    expect(moved.prices[key(40)]).toBe(50)
    expect(moved.ignored).toContain(itemKey(gift('Lavish Wombgift', 75)))
    // Left out: every level.
    expect(moved.ignored).toContain(itemKey(gift('Lavish Wombgift', 40)))
    // Another level found later keeps poe.ninja's price.
    expect(kindPrefs(moved, [gift(ANCIENT, 40), gift(ANCIENT, 82)])).toBe(moved)
    const cleared = { ...moved, prices: { [ANCIENT]: 50 } }
    expect(kindPrefs(cleared, [gift(ANCIENT, 40)])).toBe(cleared)
    // None held yet: it waits.
    const waits = kindPrefs({ prices: { [ANCIENT]: 50 }, ignored: [] }, [])
    expect(kindPrefs(waits, [gift(ANCIENT, 68)]).prices[key(68)]).toBe(50)
  })

  it('a sale is hovered and priced at its level, and held ones are counted by it', () => {
    const sale = { ...gift(ANCIENT, 40), id: 's', at: 1, frameType: 5, price: { amount: 1, currency: 'chaos' } } as never
    expect(saleTip(sale)).toMatchObject({ name: ANCIENT, variant: '40' })
    expect(saleMenuRef(sale)).toEqual({ name: ANCIENT, variant: '40' })
    const held = countHeld({ tabs: [{ items: [gift(ANCIENT, 40), gift(ANCIENT, 82, 4)] }] })
    expect([...held]).toEqual([[ANCIENT, 5], [`${ANCIENT}|40`, 1], [`${ANCIENT}|75`, 4]])
  })

  it('the loot filter tiers one by the tier 15 price, but never hides by it', () => {
    db = poe1
    const items = findVariants(db, 'ITEM', ANCIENT).map(r => ({ ...r, type: 'Wombgift', variant: r.variant ?? '' })) as unknown as PriceItem[]
    const group = { type: 'wombgifts', label: 'Wombgifts', ninja: ['Wombgift'] }
    expect(priceLookup(items, () => [])(group as never, ANCIENT)?.chaos).toBe(14)
    expect(priceLookup(items, () => [], 'safety')(group as never, ANCIENT)?.chaos).toBe(174)
  })
})

describe('PoE 2', () => {
  it('one row whatever the level, and one line', () => {
    useGameData('poe2')
    db = poe2
    const name = 'Lavish Wombgift'
    const row = findRowByName(db, 'ITEM', name)!
    expect(row.variant).toBeUndefined()
    const v = read([gift(name, 40), gift(name, 82)])
    expect(v.lines.map(l => [l.name, l.count, l.unitChaos])).toEqual([[name, 2, row.chaos]])
    expect(itemKey(gift(name, 40))).toBe(name)
  })
})
