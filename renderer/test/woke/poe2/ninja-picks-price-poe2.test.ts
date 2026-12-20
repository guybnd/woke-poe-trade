// PoE 2 keeps its own gem and currency rows: the PoE 1 price picks (imbued
// gems, Scrying Orbs by map area; ninja-picks-price.test.ts) never run there.
import { afterEach, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { instantCardKind, fixedPriceItem, isScryingOrbByArea } from '@/web/woke/price-insight/ninja-first'

afterEach(() => { Data.useGameData('poe1') })

describe('PoE 1 price picks, PoE 2', () => {
  it('no imbued gem card and no Scrying Orb by area', () => {
    const orb = { info: { namespace: 'ITEM', refName: 'Scrying Orb' }, mapArea: { refName: 'Desert Spring' } }
    const imbued = { info: { namespace: 'GEM', refName: 'Cyclone' }, category: 'Gem', gemLevel: 20, imbuedGem: true }
    expect(isScryingOrbByArea(orb)).toBe(true)
    expect(instantCardKind(imbued, 'Fortify')).toBe(true)
    Data.useGameData('poe2')
    expect(isScryingOrbByArea(orb)).toBe(false)
    expect(fixedPriceItem(orb)).toBe(false)
    expect(instantCardKind(imbued, 'Fortify')).toBe(false)
  })
})
