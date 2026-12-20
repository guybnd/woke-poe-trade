// Net worth: PoE 1 uniques poe.ninja prices only by a mod, read off the
// stash's mod lines and priced from real Covens rows. Before, every
// Mageblood took the cheapest row (a 5-flask one counted as a 2-flask one,
// ~50 div for ~2,360), every Grand Spectrum the 10c Avoid Elemental Ailments
// row, and an identified Forbidden Flame the plain jewel's 97c.
import { afterEach, describe, it, expect, vi } from 'vitest'
import { ref } from 'vue'
import * as Data from '@/assets/data'
import { covensByName, covensByQuery } from '../helpers/covens-mod-keyed'

vi.mock('@/web/background/Prices', () => ({
  usePoeninja: () => ({
    updatedAt: ref(1),
    xchgRate: ref(234.4),
    findPriceByQuery: (q: { ns: string, name: string, variant?: string }) => {
      const r = covensByQuery(q)
      return r ? { ...r, url: 'https://poe.ninja/poe1/economy/covens/unique-jewels/x' } : null
    },
    findPricesByName: (ns: string, name: string) => covensByName(ns, name)
  })
}))
vi.mock('@/web/woke/market/hook', () => ({ lastWokePrices: () => null }))
vi.mock('@/web/woke/shared/price', () => ({ useUnidPrice: () => () => null }))
vi.mock('@/web/woke/shared/unid-art', () => ({ uniqueFromArt: (base: string) => base === 'Heavy Belt' ? 'Mageblood' : null }))
const { ninjaPriceOf } = await import('@/web/woke/net-worth/prices')

const MB_MODS = (n: number) => ['+30 to Strength', '+50 to Dexterity', '+25% to Fire Resistance', '+25% to Cold Resistance',
  'Magic Utility Flasks cannot be Used', `Leftmost ${n} Magic Utility Flasks constantly apply their Flask Effects to you`, 'Magic Utility Flask Effects cannot be removed']
const unique = (name: string, typeLine: string, mods?: string[]) => ({ name, typeLine, baseType: typeLine, frame: 3, stack: 1, icon: '', ...(mods ? { mods } : {}) })

afterEach(() => { Data.useGameData('poe1') })

describe('Net worth: uniques poe.ninja prices by a mod (PoE 1)', () => {
  it('Mageblood by flask count, each count its own price', () => {
    const priceOf = ninjaPriceOf()
    expect(priceOf(unique('Mageblood', 'Heavy Belt', MB_MODS(5)))?.chaos).toBe(553770)
    // Same name, other count: not the cached 5-flask price.
    expect(priceOf(unique('Mageblood', 'Heavy Belt', MB_MODS(2)))?.chaos).toBe(11720)
    expect(priceOf(unique('Foulborn Mageblood', 'Heavy Belt', MB_MODS(4)))?.chaos).toBe(67976)
  })

  it('a relic or foil Mageblood keeps its mod lines from the stash and is priced by its count', async () => {
    const { parseItem } = await import('../../../main/src/woke/personal/stash-parse')
    const priceOf = ninjaPriceOf()
    for (const frameType of [9, 10]) {
      const item = parseItem({ frameType, name: 'Mageblood', typeLine: 'Heavy Belt', implicitMods: ['+30 to Strength'], explicitMods: MB_MODS(5).slice(1) })
      expect(item?.mods?.length, `frame ${frameType}`).toBe(7)
      expect(priceOf(item!)?.chaos, `frame ${frameType}`).toBe(553770)
    }
  })

  it('a Mageblood whose count is unknown is unpriced, not the cheapest count', () => {
    const priceOf = ninjaPriceOf()
    expect(priceOf(unique('Mageblood', 'Heavy Belt'))).toBeNull()
    // Unidentified, told by its art: no flask line either.
    expect(priceOf(unique('', 'Heavy Belt', ['+30 to Strength']))).toBeNull()
  })

  it('Grand Spectrum by kind', () => {
    const priceOf = ninjaPriceOf()
    expect(priceOf(unique('Grand Spectrum', 'Crimson Jewel', ['+1 to Minimum Endurance Charges per Grand Spectrum']))?.chaos).toBe(35160)
    expect(priceOf(unique('Grand Spectrum', 'Viridian Jewel', ['12% chance to Avoid Elemental Ailments per Grand Spectrum']))?.chaos).toBe(10)
    expect(priceOf(unique('Grand Spectrum', 'Cobalt Jewel'))).toBeNull()
  })

  it('an identified Forbidden Flame or Flesh by its notable; an unlisted notable keeps the jewel\'s row', () => {
    const priceOf = ninjaPriceOf()
    expect(priceOf(unique('Forbidden Flame', 'Crimson Jewel', ['Allocates Unnatural Strength if you have the matching modifier on Forbidden Flesh']))?.chaos).toBe(128920)
    expect(priceOf(unique('Forbidden Flesh', 'Cobalt Jewel', ['Allocates Vile Bastion if you have the matching modifier on Forbidden Flame']))?.chaos).toBe(109887)
    expect(priceOf(unique('Forbidden Flame', 'Crimson Jewel', ['Allocates Chieftain if you have the matching modifier on Forbidden Flesh']))?.chaos).toBe(97.5)
  })

  it('other uniques are priced as before', () => {
    expect(ninjaPriceOf()(unique('Headhunter', 'Leather Belt', ['+50 to Strength']))?.chaos).toBeGreaterThan(0)
  })

  it('PoE 2: the PoE 1 mod lookups stay off', () => {
    Data.useGameData('poe2')
    // No flask line read in PoE 2: the plain rows path (here the cheapest, as before).
    expect(ninjaPriceOf()(unique('Mageblood', 'Heavy Belt', MB_MODS(5)))?.chaos).toBe(11720)
  })
})
