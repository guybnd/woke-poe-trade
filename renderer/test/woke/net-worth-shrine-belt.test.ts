// Net worth: Screams of the Desiccated priced by its shrine buffs, read off
// the stash's mod lines (a real Covens sale's), from real Covens ShrineBelt
// rows. Before, every one took the plain belt's 50c row.
import { afterEach, describe, it, expect, vi } from 'vitest'
import { ref } from 'vue'
import * as Data from '@/assets/data'
import { picksByName, picksByQuery } from '../helpers/covens-picks-price'

vi.mock('@/web/background/Prices', () => ({
  usePoeninja: () => ({
    updatedAt: ref(1),
    xchgRate: ref(234.4),
    findPriceByQuery: (q: { ns: string, name: string, variant?: string }) => {
      const r = picksByQuery(q)
      return r ? { ...r, url: 'https://poe.ninja/poe1/economy/covens/shrine-belts/x' } : null
    },
    findPricesByName: (ns: string, name: string) => picksByName(ns, name)
  })
}))
vi.mock('@/web/woke/market/hook', () => ({ lastWokePrices: () => null }))
vi.mock('@/web/woke/shared/price', () => ({ useUnidPrice: () => () => null }))
vi.mock('@/web/woke/shared/unid-art', () => ({ uniqueFromArt: () => null }))
const { ninjaPriceOf } = await import('@/web/woke/net-worth/prices')

// A Covens sale (testing/fixtures/drops/poe1-drops.json), 233 div.
const SOLD = ['+25 to maximum Life', 'Players have Gloom Shrine Buff while affected by no Flasks', 'Players have Impenetrable Shrine Buff while affected by no Flasks', '+36 to Intelligence', '+24% to Chaos Resistance']
const belt = (mods?: string[], name = 'Screams of the Desiccated') => ({ name, typeLine: 'Leather Belt', baseType: 'Leather Belt', frame: 3, stack: 1, icon: '', ...(mods ? { mods } : {}) })

afterEach(() => { Data.useGameData('poe1') })

describe('Net worth: Screams of the Desiccated by shrine buff (PoE 1)', () => {
  it('its buffs\' row, each pair its own price', () => {
    const priceOf = ninjaPriceOf()
    expect(priceOf(belt(SOLD))?.chaos).toBe(40786)
    // Same name, other buffs: not the cached price.
    expect(priceOf(belt(['You have Massive Shrine Buff while affected by no Flasks', 'You have Acceleration Shrine Buff while affected by no Flasks']))?.chaos).toBe(2775852)
    expect(priceOf(belt(['You have Echoing Shrine Buff while affected by no Flasks']))?.chaos).toBe(616856)
  })

  it('buffs unread, or a pair poe.ninja doesn\'t list: the plain belt\'s row, as before', () => {
    const priceOf = ninjaPriceOf()
    expect(priceOf(belt())?.chaos).toBe(50)
    expect(priceOf(belt(['You have Echoing Shrine Buff while affected by no Flasks', 'You have Gloom Shrine Buff while affected by no Flasks']))?.chaos).toBe(50)
  })

  it('PoE 2: the PoE 1 lookup stays off', () => {
    Data.useGameData('poe2')
    expect(ninjaPriceOf()(belt(SOLD))?.chaos).toBe(50)
  })
})
