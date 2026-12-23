// The price check's warm-up samples: each reads as an item in its game, and
// no website is asked about one.
import { beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/price-check/one-piece', () => ({ picturesRead: () => true }))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { ItemCategory, ItemRarity } from '@/parser'
import { warmItems } from '@/web/price-check/warm-check'
import { isWarmItem } from '@/web/price-check/warm-state'
/* eslint-enable import-x/first */

function samples (game: 'poe1' | 'poe2') {
  return warmItems(game).map(make => {
    const item = make()
    expect(isWarmItem(item)).toBe(true)
    return item
  })
}

describe('PoE 1 warm-up samples', () => {
  beforeAll(async () => { await Data.init('en') })

  it('read as a map, a unique and a rare, the rare last', () => {
    const items = samples('poe1')
    expect(items.map(i => [i.info.refName, i.rarity, i.unknownModifiers.length])).toEqual([
      ['Map', ItemRarity.Rare, 0], ["Watcher's Eye", ItemRarity.Unique, 0], ['Twilight Regalia', ItemRarity.Rare, 0]])
    expect(items[0].category).toBe(ItemCategory.Map)
    // Only the one drawn now is a sample: the next real item never is.
    expect(items.map(isWarmItem)).toEqual([false, false, true])
    expect(isWarmItem({ ...items[2] })).toBe(false)
  })
})

describe('PoE 2 warm-up samples', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  it('read as a waystone, a unique and a rare, the rare last', () => {
    expect(samples('poe2').map(i => [i.info.refName, i.rarity, i.unknownModifiers.length])).toEqual([
      ['Waystone (Tier 15)', ItemRarity.Rare, 0], ['Mageblood', ItemRarity.Unique, 0], ['Soldier Cuirass', ItemRarity.Rare, 0]])
  })
})
