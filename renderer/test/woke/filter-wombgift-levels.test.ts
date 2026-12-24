// The loot filter reads a Wombgift's item level, and poe.ninja prices PoE 1's
// by it (the low ones are the dear ones): each is ranked by its own level's
// price. PoE 2's go by name. Whole filters, on frozen Covens prices.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { WOMBGIFTS, splitGiftEdits } from '@/web/woke/loot-filter/wombgift-rows'
import { NET_GROUPS, priceLookup } from '@/web/woke/loot-filter/economy'
import type { PriceItem } from '@/web/woke/market/types'
import { lootTipRef } from '@/web/woke/loot-filter/base-tip'
import { normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import { matchItem } from '@/web/woke/loot-filter/match'
import { ninjaRowOf } from '@/web/woke/loot-filter/price-review'
import { lootRows } from '@/web/woke/loot-filter/loot-rows'
import { rowsCase, setupRows, teardownRows } from '../helpers/loot-rows'

vi.mock('@/web/background/IPC', () => ({ Host: { onEvent: () => {}, sendEvent: () => {} }, MainProcess: { onEvent: () => {}, sendEvent: () => {} } }))

const gift = (name: string, itemLevel: number): ItemFacts => ({ name, baseType: name, itemClass: 'Wombgifts', rarity: 'Normal', itemLevel, areaLevel: itemLevel, influences: [], explicitModNames: [] } as unknown as ItemFacts)
const ANCIENT = 'Ancient Wombgift'

describe('PoE 1', () => {
  beforeAll(() => setupRows('poe1'))
  afterAll(() => teardownRows('poe1'))

  const rowsOf = (c: ReturnType<typeof rowsCase>) => lootRows(c.store).filter(i => i.cat === 'lgwomb')

  it('has a row per level, each at its own price', () => {
    const rows = rowsOf(rowsCase('poe1'))
    expect(rows).toHaveLength(WOMBGIFTS.length * 4)
    expect(rows.filter(r => r.bt === ANCIENT).map(r => [r.name, r.chaos])).toEqual([
      ['Ancient Wombgift, item level under 68', 174],
      ['Ancient Wombgift, item level 68 to 74', 54.8],
      ['Ancient Wombgift, item level 75 to 83', 14],
      ['Ancient Wombgift, item level 84+', 14]
    ])
    // Mysterious at 40 is 599c with no price on any of 7 days: held near the guess.
    expect(rows.find(r => r.name === 'Mysterious Wombgift, item level under 68')).toMatchObject({ chaos: 10, est: true })
  })

  it('a dropped one is ranked by its own level, at every edge', () => {
    const { out } = rowsCase('poe1')
    const step = (l: number) => Number(/^s(\d)$/.exec(matchItem(out.doc, gift(ANCIENT, l)).final?.block.tier ?? '')?.[1])
    // 174c is Tink; 54.8c and 14c are both Big at Strict.
    expect([1, 40, 67].map(step)).toEqual([5, 5, 5])
    expect([68, 74, 75, 83, 84, 100].map(step)).toEqual([4, 4, 4, 4, 4, 4])
  })

  it('what you set on one level stays on it', () => {
    const { out } = rowsCase('poe1', { items: { 'Ancient Wombgift, item level 75 to 83': { step: 0 } } })
    expect(matchItem(out.doc, gift(ANCIENT, 82)).visibility).toBe('Hide')
    expect(matchItem(out.doc, gift(ANCIENT, 40)).visibility).toBe('Show')
    expect(matchItem(out.doc, gift(ANCIENT, 84)).visibility).toBe('Show')
  })

  it('what you set while it was one row goes to every level, once', () => {
    const split = splitGiftEdits({ [ANCIENT]: { step: 0 }, 'Ancient Wombgift, item level 84+': { step: 4 }, 'Divine Orb': { step: 5 } })
    expect(split).toEqual({
      'Ancient Wombgift, item level under 68': { step: 0 },
      'Ancient Wombgift, item level 68 to 74': { step: 0 },
      'Ancient Wombgift, item level 75 to 83': { step: 0 },
      'Ancient Wombgift, item level 84+': { step: 4 },
      'Divine Orb': { step: 5 }
    })
    expect(splitGiftEdits(split)).toBe(split)
    // Where every saved copy is read: settings, undo steps, share codes.
    expect(Object.keys(normalizeCurrency({ items: { [ANCIENT]: { step: 1 } } }).items)).toHaveLength(4)
  })

  it('a level with no price never takes another level\'s', () => {
    const page = NET_GROUPS.find(g => g.type === 'wombgifts')!
    const row = (variant: string | undefined, chaos: number) => ({ type: 'Wombgift', name: ANCIENT, variant, chaos } as unknown as PriceItem)
    const at = (rows: PriceItem[], level: string) => priceLookup(rows, () => [])({ ...page, level }, ANCIENT)?.chaos ?? null
    expect(at([row('40', 174)], '75')).toBeNull()
    expect(at([row('40', 174), row('75', 14)], '75')).toBe(14)
    // Listed without levels: that one price.
    expect(at([row(undefined, 9)], '40')).toBe(9)
  })

  it('hovering a row prices that level', () => {
    const rows = rowsOf(rowsCase('poe1')).filter(r => r.bt === ANCIENT)
    expect(rows.map(r => lootTipRef(r, null, 1))).toEqual(['40', '68', '75', '84'].map(variant => ({ name: ANCIENT, variant })))
  })

  it('the price review asks poe.ninja for the same level', () => {
    const asked: unknown[] = []
    const item = rowsOf(rowsCase('poe1')).find(r => r.bt === ANCIENT)!
    ninjaRowOf({ name: item.name, item }, (...q) => { asked.push(q); return { chaos: 174 } })
    expect(asked).toEqual([['ITEM', ANCIENT, '40']])
  })
})

describe('PoE 2', () => {
  beforeAll(() => setupRows('poe2'))
  afterAll(() => teardownRows('poe2'))

  it('goes by name, whatever the level', () => {
    const c = rowsCase('poe2')
    const rows = lootRows(c.store).filter(i => / Wombgift/.test(i.name))
    expect(rows.map(r => r.name).sort()).toEqual(['Banded Wombgift', 'Lavish Wombgift', 'Ornate Wombgift', 'Revelatory Wombgift', 'Signet Wombgift'])
    expect(rows.every(r => !r.conds && !r.level)).toBe(true)
    const at = (l: number) => matchItem(c.out.doc, gift('Lavish Wombgift', l)).final?.block
    expect(at(40)).toBe(at(84))
    expect(Object.keys(normalizeCurrency({ items: { 'Lavish Wombgift': { step: 1 } } }).items)).toEqual(['Lavish Wombgift'])
  })
})
