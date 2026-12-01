// Listing rows from a real trade2 fetch (testing/fixtures/poe2-trade2/fetch-gold-rings.json:
// ten rare Gold Rings from the Runes of Aldur league, Dec 2026, account names
// replaced). trade2 sends mods as objects ({ description, domain }) with
// [Tag|Text] markup, prices in any currency and a gold fee for merchant tabs.
// PoE 1's listings are read the same way (listing-tip tests).
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture } from '../helpers/game-data'

const FETCH = fixture('poe2-trade2/fetch-gold-rings.json')
const asked: string[] = []
vi.mock('@/web/background/IPC', () => ({
  Host: { proxy: async (url: string) => { asked.push(url); return new Response(FETCH) } }
}))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: 'exile3#1003' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { requestResults } from '@/web/price-check/trade/pathofexile-trade'
import type { PricingResult } from '@/web/price-check/trade/pathofexile-trade'
import { ninjaCurrencies } from '@/web/woke/price-insight/useInsight'
import { toChaos } from '@/web/woke/price-insight/insight'
/* eslint-enable import-x/first */

const raw = JSON.parse(FETCH) as { result: Array<{ id: string }> }

describe('PoE 2 listing rows from a real trade2 fetch', () => {
  let rows: PricingResult[]
  beforeAll(async () => {
    Data.useGameData('poe2')
    rows = await requestResults('Qp2', raw.result.map(r => r.id), { accountName: 'exile3#1003' })
  })
  afterAll(() => { Data.useGameData('poe1') })

  it('fetches from trade2', () => {
    expect(asked[0]).toMatch(/^www\.pathofexile\.com\/api\/trade2\/fetch\/[0-9a-f]{64},/)
    expect(asked[0]).toMatch(/\?query=Qp2$/)
  })

  it('reads each price, its currency and the item level', () => {
    expect(rows).toHaveLength(10)
    expect(rows.map(r => r.priceCurrency)).toEqual(['transmute', 'transmute', 'aug', 'regal', 'regal', 'regal', 'regal', 'regal', 'regal', 'regal'])
    expect(rows.every(r => r.priceAmount === 1)).toBe(true)
    expect(rows.map(r => r.itemLevel)).toEqual(['67', '41', '67', '75', '55', '65', '70', '81', '67', '67'])
  })

  it('a merchant tab listing (gold fee) is online, and yours is marked', () => {
    expect(rows.every(r => r.hasFee && r.accountStatus === 'online')).toBe(true)
    expect(rows.filter(r => r.isMine).map(r => r.accountName)).toEqual(['exile3#1003'])
    expect(rows[0].stash).toEqual({ name: '~sell 0', x: 10, y: 11 })
  })

  it("the tooltip has the ring's mods as plain text, its rarity implicit apart", () => {
    const tip = rows[0].tipItem!
    expect(tip).toMatchObject({ rarity: 'RARE', name: 'Honour Grasp', base: 'Gold Ring' })
    expect(tip.implicits).toEqual(['7% increased Rarity of Items found'])
    expect(tip.mods).toEqual([
      'Adds 4 to 10 Physical Damage to Attacks',
      'Adds 12 to 19 Fire damage to Attacks',
      '+77 to maximum Mana',
      '+29% to Lightning Resistance'
    ])
    for (const r of rows) {
      expect(r.tipItem, r.id).not.toBeNull()
      for (const line of [...r.tipItem!.implicits, ...r.tipItem!.mods]) expect(line, r.id).not.toMatch(/\[|\]/)
    }
  })

  it('every currency the sellers ask in has a poe.ninja rate to value it by', () => {
    const ids = ninjaCurrencies(true)
    const rates = Object.fromEntries(Object.keys(ids).map(id => [id, 0.01]))
    for (const r of rows) {
      expect(['chaos', 'divine', ...Object.keys(ids)], r.priceCurrency).toContain(r.priceCurrency)
      expect(toChaos(r.priceAmount, r.priceCurrency, { divine: 14, otherRates: rates }), r.priceCurrency).toBe(0.01)
    }
    expect(ids.transmute).toBe('Orb of Transmutation')
    // Each is a row of poe.ninja's PoE 2 currency page (fixtures/poe2-ninja), PoE 1-only ones aside.
    const ninja = new Set((JSON.parse(fixture('poe2-ninja/Currency.json')) as { items: Array<{ name: string }> }).items.map(i => i.name))
    const poe1Only = ['Chromatic Orb', 'Orb of Fusing']
    for (const name of Object.values(ids)) if (!poe1Only.includes(name)) expect(ninja.has(name), name).toBe(true)
    // PoE 1's list stays as it was.
    expect(ninjaCurrencies(false).transmute).toBeUndefined()
    expect(ninjaCurrencies(false).regal).toBe('Regal Orb')
  })
})
