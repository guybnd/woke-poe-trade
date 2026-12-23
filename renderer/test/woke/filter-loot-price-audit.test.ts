// Guy's price audit (2026-11-28): Loot rows priced from poe.ninja data the
// filter used to skip (flasks by item level, Chronicles by room, the Sanctum
// relics), and an honest "no price" where there's none.
import { describe, it, expect, beforeAll } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import { currencyItems } from '@/web/woke/loot-filter/priced-rows'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { forcedHidden, stacksFor } from '@/web/woke/loot-filter/loot-steps'
import { scaled } from '@/web/woke/loot-filter/loot-strictness'
import { dropLookup } from '@/web/woke/loot-filter/economy'
import { RETIRED } from '@/web/woke/loot-filter/own-rules'
import { loadOwnTables, ownTables } from '@/web/woke/loot-filter/own-lists'
import type { PriceItem } from '@/web/woke/market/types'
import { uniquesOnBase } from '@/web/woke/shared/uniques-on-base'
import { loadGameData } from '../helpers/game-data'

const line = (type: string, name: string, chaos: number, variant = '', gaps = 0): PriceItem => ({ type, name, variant, chaos, gaps })
const BASE: PriceItem[] = [line('Currency', 'Divine Orb', 160), line('Currency', 'Orb of Alchemy', 0.3)]
const rows = (items: PriceItem[], withTables = false) => {
  const lookup = dropLookup([...BASE, ...items], uniquesOnBase, null)
  return currencyItems(parseFilter(ownBaseText('2-SEMI-STRICT')), lookup, {}, null, null, withTables ? ownTables.value : null)
}
const row = (items: PriceItem[], name: string, withTables = false) => rows(items, withTables).find(r => r.name === name)!

beforeAll(async () => { await loadGameData(); await loadOwnTables() })

describe('white top flasks in maps (pick flasks B, 13 Dec)', () => {
  it('are Off by default whatever their price, and a step or price of your own shows them', () => {
    const items = [line('Flask', 'Eternal Life Flask', 40, '84+')]
    const c = defaultCurrency()
    for (const name of ['White Divine Life Flask, item level 82+', 'White Eternal Life Flask, item level 82+', 'White Hallowed Hybrid Flask, item level 82+', 'White Divine or Eternal Mana Flask, item level 82+']) {
      const r = row(items, name)
      expect(r.off).toBe(true)
      expect(stacksFor(r, c)).toEqual([null, null, null, null, null])
      expect(stacksFor(r, { ...c, items: { [name]: { step: 2 } } } as never)).toEqual([null, 1, null, null, null])
      // Soft still shows them (a looser Strictness for a flask craft).
      expect(stacksFor(r, { ...c, level: 0 }).some(s => s != null)).toBe(true)
      // Never Faint either (review: Faint caught what the steps hid).
      expect(forcedHidden(r, { ...c, level: 2 })).toBe(true)
      expect(forcedHidden(r, { ...c, level: 0 })).toBe(false)
      // Older settings (no per-slot line, so no level): Soft still shows them.
      const old = scaled({ ...c, slotV: 0 }, '0-SOFT')
      expect(old.level).toBeUndefined()
      expect(stacksFor(r, old).some(s => s != null)).toBe(true)
      expect(stacksFor(r, scaled({ ...c, slotV: 0 }, '1-REGULAR')).every(s => s == null)).toBe(true)
      expect(stacksFor(r, { ...c, items: { [name]: { price: 50 } } } as never).some(s => s != null)).toBe(true)
    }
    // Quality rows keep their price ladder.
    expect(row(items, 'Top life or mana flask, quality 30%').off).toBeUndefined()
  })
})

describe('Loot price audit', () => {
  it('prices white top flasks at a trade guess, never poe.ninja\'s Flask page', () => {
    const items = [line('Flask', 'Divine Life Flask', 10, '82'), line('Flask', 'Divine Life Flask', 7, '83'), line('Flask', 'Divine Life Flask', 10, '84+'),
      line('Flask', 'Divine Mana Flask', 2, '84+'), line('Flask', 'Eternal Mana Flask', 1, '82')]
    // 2026-12-01: poe.ninja said 7c, a white one sells for 1c on trade.
    expect(row(items, 'White Divine Life Flask, item level 82+')).toMatchObject({ chaos: 1, est: true, why: expect.stringMatching(/guess from trade/) })
    expect(row(items, 'White Eternal Life Flask, item level 82+')).toMatchObject({ chaos: 2, est: true })
    expect(row(items, 'White Divine or Eternal Mana Flask, item level 82+')).toMatchObject({ chaos: 1, est: true })
    expect(row(items, 'White Hallowed Hybrid Flask, item level 82+')).toMatchObject({ chaos: 1, est: true })
    // Quality rows: the cheapest base as a floor, est. with where it comes from.
    expect(row(items, 'Top life or mana flask, quality 21-29%')).toMatchObject({ chaos: 1, est: true, why: expect.stringMatching(/quality not counted/) })
    expect(row(items, 'Top life or mana flask, quality 30%').chaos).toBe(5)
    expect(row([line('Flask', 'Divine Life Flask', 12, '84+'), ...['Divine Mana Flask', 'Eternal Life Flask', 'Eternal Mana Flask', 'Hallowed Hybrid Flask'].map(n => line('Flask', n, 8, '84+'))], 'Top life or mana flask, quality 30%').chaos).toBe(8)
  })

  it('prices a Chronicle of Atzoatl by its cheapest solid temple room', () => {
    const items = [line('IncursionTemple', 'Doryani\'s Institute (Tier 3)', 250), line('IncursionTemple', 'Torture Cages (Tier 2)', 50), line('IncursionTemple', 'Vault (Tier 1)', 20, '', 6)]
    expect(row(items, 'Chronicle of Atzoatl')).toMatchObject({ chaos: 50, est: false, why: expect.stringMatching(/by room/) })
    expect(row([], 'Chronicle of Atzoatl')).toMatchObject({ chaos: 3, est: true })
  })

  it('prices a relic base from the UniqueRelic page', () => {
    const relic = uniquesOnBase('Censer Relic')[0]
    expect(relic).toBeTruthy()
    const r = row([line('UniqueRelic', relic, 250, 'Relic')], 'Censer Relic', true)
    expect(r).toMatchObject({ chaos: 250, est: false })
    // A unique's relic copy on another page still doesn't count.
    expect(row([line('UniqueArmour', relic, 999, 'Relic')], 'Censer Relic', true).chaos).not.toBe(999)
  })

  it('says "no price" for an item with no price now or last league, and retires old league items', () => {
    const all = rows([], true)
    const facetor = all.find(r => r.name === "Facetor's Lens")!
    expect(facetor).toMatchObject({ none: true, free: true, est: true })
    // Last league's price is a guess, not "no price".
    const guessed = all.find(r => ownTables.value!.guesses.has(r.name) && r.type !== 'gems')!
    expect(guessed.none).toBeUndefined()
    for (const n of ["Harbinger's Orb", 'Orb of Binding', 'Vial of Fate', 'Grand Order Artifact', 'Power Core', 'Primal Delirium Orb', 'Honoured Tattoo of the Oak', "Xoph's Breachstone", 'Splinter of Xoph', 'Delirium Orb']) {
      expect(RETIRED.test(n), n).toBe(true)
      expect(all.some(r => r.name === n), n).toBe(false)
    }
    for (const n of ['Orb of Alchemy', 'Ancient Orb', 'Scrap Metal', 'Fine Delirium Orb', 'Tattoo of the Ramako Sniper', "Facetor's Lens"]) expect(RETIRED.test(n), n).toBe(false)
  })
})
