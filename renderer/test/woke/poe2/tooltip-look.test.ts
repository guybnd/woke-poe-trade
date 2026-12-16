// PoE 2 tooltips as the game draws them (Guy's in-game shots, 17 Dec 2026):
// rune lines above the implicits, the item class line first.
import { beforeAll, describe, expect, it } from 'vitest'
import { listingDetail } from '@/web/woke/price-insight/listing-tip-detail'
import type { ListingItem } from '@/web/woke/price-insight/listing-tip'
import { classLines } from '@/web/woke/ui/tooltip/poe2/tip'
import * as Data from '@/assets/data'

describe('PoE 2 tooltip look', () => {
  beforeAll(() => { Data.useGameData('poe2'); return Data.init('poe2/en') })

  it("draws a listing's rune lines first, in the enchant blue (Kraken Roar's 18% increased Physical Damage)", () => {
    const item: ListingItem = {
      frameType: 2,
      rarity: 'Rare',
      name: 'Kraken Roar',
      typeLine: 'Crown Mace',
      baseType: 'Crown Mace',
      runeMods: ['18% increased Physical Damage'],
      explicitMods: ['155% increased Physical Damage', '+160 to Accuracy Rating']
    }
    const d = listingDetail(item)
    expect(d.implicits.map(l => [l.parts.map(p => p.text).join(''), l.kind])).toEqual([['18% increased Physical Damage', 'enchant']])
  })

  it('names the item class first, as the game does', () => {
    expect(classLines('Crown Mace').map(l => l.map(p => p.text).join(''))).toEqual(['One Hand Mace'])
    expect(classLines('Rhoahide Coat').map(l => l.map(p => p.text).join(''))).toEqual(['Body Armour'])
    expect(classLines(undefined)).toEqual([])
  })
})
