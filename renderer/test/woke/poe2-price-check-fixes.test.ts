// PoE 2 price check fixes: PoE 1-only behaviour gated off in PoE 2 (struck
// exalt asks, the chaos hunt, poeprices.info, PoE 1 drop/boss/vault/tooltip
// data, PoE 1 What's new samples), and PoE 2 lookups that now line up (lineage
// gems on poe.ninja, waystones on the exchange, poe.ninja links, families).
import { describe, it, expect, beforeAll, afterEach, vi } from 'vitest'
vi.mock('@/web/background/IPC', () => ({ Host: { isElectron: false, proxy: async () => new Response('{}'), onEvent: () => {}, sendEvent: () => {} } }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ language: 'en', apiLatencySeconds: 2, accountName: '' }), poeWebApi: () => 'www.pathofexile.com', rootFontPx: () => 16 }))
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { strikesAsk, chaosMayHide } from '@/web/woke/price-insight/price-currency'
import { poepricesWorks, requestPoeprices } from '@/web/price-check/price-prediction/poeprices'
import { bossOf } from '@/web/woke/related-family/boss-drops'
import { loadVaults } from '@/web/woke/vaults/vaults'
import { loadTipDrops, loadTipItems, loadTipUniques } from '@/web/woke/ui/tooltip/item-tip'
import { poe2Tip } from '@/web/woke/ui/tooltip/poe2/tip'
import { Poe2ItemText, Poe2Uniques } from '@/assets/data/poe2/wiki'
import { familiesOf } from '@/web/woke/related-family/family'
import { getDetailsId } from '@/web/price-check/trends/getDetailsId'
import { namespaceForType, slugForType, typeForSlug } from '@/web/woke/market/types'
import { exchangeBlock, POE2_EXCHANGE_TYPES } from '@/web/background/poe2/ninja'
import { poe2NinjaLeague } from '@/web/background/Prices'
import { mapExchange } from '@/web/woke/price-insight/map-exchange'
import { hasShowMe } from '@/web/woke/tab-bar/news-demos'
import { tourSteps, TOUR_STEPS } from '@/web/woke/price-insight/tour-steps'
import { chaosOrbRow } from '@/web/woke/price-insight/ninja-first'

const POE2_DATA = path.resolve(__dirname, '../../public/data/poe2')
const read = (name: string) => parseItem(fixture(`poe2/${name}.txt`))
// The pure gates read the game on each call: switch it for a PoE 1 check.
const inPoe1 = <T>(fn: () => T): T => {
  Data.useGameData('poe1')
  try { return fn() } finally { Data.useGameData('poe2') }
}

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
  useGameReader(POE2_READER)
})
afterEach(() => { Data.useGameData('poe2') })

describe('trade listings', () => {
  it('strikes PoE 1 exalt asks only', () => {
    expect(strikesAsk('exalted')).toBe(false)
    expect(inPoe1(() => strikesAsk('exalted'))).toBe(true)
    expect(inPoe1(() => strikesAsk('chaos'))).toBe(false)
  })

  it('never hunts for chaos asks in PoE 2', () => {
    const divOnly = [{ priceCurrency: 'divine', priceAmount: 2 }]
    expect(chaosMayHide(divOnly, null)).toBe(false)
    expect(inPoe1(() => chaosMayHide(divOnly, null))).toBe(true)
  })
})

describe('poeprices.info', () => {
  it('is never asked in PoE 2', async () => {
    expect(poepricesWorks()).toBe(false)
    expect(inPoe1(poepricesWorks)).toBe(true)
    await expect(requestPoeprices(read('RareItem'))).rejects.toThrow(/PoE 2/)
  })
})

describe('PoE 1 data stays out of PoE 2', () => {
  it('loads no PoE 1 drop groups', () => {
    expect(Data.ITEM_DROP).toEqual([])
  })

  it('names no PoE 1 boss or vault for a PoE 2 unique', async () => {
    const poe1Boss = inPoe1(() => bossOf('Crown of the Tyrant'))
    expect(poe1Boss?.boss).toBeTruthy()
    expect(bossOf('Crown of the Tyrant')).toBeNull()
    expect(await loadVaults()).toBeNull()
  })

  it('reads no PoE 1 tooltip files', async () => {
    const spy = vi.spyOn(globalThis, 'fetch')
    expect(await loadTipDrops()).toBeNull()
    expect(await loadTipItems()).toBeNull()
    expect(await loadTipUniques()).toBeNull()
    expect(spy.mock.calls.some(c => String(c[0]).includes('tips/'))).toBe(false)
    spy.mockRestore()
  })
})

describe('PoE 2 item tooltip', () => {
  const uniques = new Poe2Uniques(JSON.parse(fs.readFileSync(path.join(POE2_DATA, 'uniques.json'), 'utf8')))
  const text = new Poe2ItemText(JSON.parse(fs.readFileSync(path.join(POE2_DATA, 'item-text.json'), 'utf8')))
  const lines = (m: { sections: Array<Array<Array<{ text: string }>>> }) => m.sections.flat().map(l => l.map(p => p.text).join(''))

  it("shows PoE 2's Mageblood, not PoE 1's flask mods", () => {
    const tip = poe2Tip('Mageblood', 'unique', uniques, text)!
    expect(tip.base).toBe('Utility Belt')
    expect(tip.frame).toBe('unique')
    expect(lines(tip)).toContain('Has (1-2) Charm Slots') // (1-3) up to 0.5
    expect(lines(tip).join('\n')).not.toMatch(/Magic Utility Flask/)
  })

  it('shows a gem and a stackable from the wiki pack', () => {
    const gem = poe2Tip("Ahn's Citadel", 'gem', uniques, text)!
    expect(gem.frame).toBe('gem-b')
    expect(lines(gem).join(' ')).toMatch(/fissure/)
    const orb = poe2Tip('Exalted Orb', 'item', uniques, text)!
    expect(orb.frame).toBe('currency')
    expect(lines(orb).join(' ')).toMatch(/new random modifier/)
  })

  it('leaves a name the pack lacks to the fallback tooltip', () => {
    expect(poe2Tip('No Such Item', 'item', null, null)).toBeNull()
  })
})

describe('related families', () => {
  const byRef = (ref: string) => Data.ITEM_BY_REF('ITEM', ref)?.[0]
  const search = (needle: string) => Data.ITEMS_ITERATOR(needle)

  it('lists the Exalted Orbs for a PoE 2 Exalted Orb (trade tags count as bulk)', () => {
    const fams = familiesOf(byRef('Greater Exalted Orb')!, search, byRef)
    const exalts = fams.find(f => f.label === 'Exalted Orbs')
    expect(exalts?.members.map(m => m.refName)).toEqual(expect.arrayContaining(['Exalted Orb', 'Greater Exalted Orb', 'Perfect Exalted Orb']))
  })

  it('lists the omens', () => {
    const omen = [...search('"refName":"Omen of ')][0]
    expect(familiesOf(omen, search, byRef)[0]?.label).toBe('Omens')
  })
})

describe('poe.ninja in PoE 2', () => {
  it('prices a lineage support gem by name', () => {
    const item = read('LineageSupportGem')
    const id = getDetailsId(item)
    expect(id).toEqual({ ns: 'GEM', name: "Ahn's Citadel", variant: undefined })
    expect(namespaceForType('LineageSupportGems')).toBe('GEM')
    const block = exchangeBlock('LineageSupportGems', {
      core: { rates: { chaos: 13.36 }, primary: 'divine' },
      items: [{ id: 'ahns-citadel', name: "Ahn's Citadel" }],
      lines: [{ id: 'ahns-citadel', primaryValue: 2.93 }]
    })!
    // Prices.ts finds a row by this text.
    const query = JSON.stringify({ name: id!.name, variant: id!.variant, chaos: 0 }).replace(':0}', ':')
    expect(block).toContain(query)
  })

  it('looks a waystone up by its own name, with no PoE 1 map variant', () => {
    const id = getDetailsId(read('RareWaystoneT15Corrupted'))
    expect(id).toEqual({ ns: 'ITEM', name: 'Waystone (Tier 15)', variant: undefined })
  })

  it("reads omens from Ritual, not the empty 'Omen' category", () => {
    expect(POE2_EXCHANGE_TYPES).toContain('Ritual')
    expect(POE2_EXCHANGE_TYPES).not.toContain('Omen')
  })

  it("links poe.ninja's PoE 2 league and category pages", () => {
    expect(poe2NinjaLeague('Forbidden Rites')).toBe('forbiddenrites')
    expect(poe2NinjaLeague('HC Forbidden Rites')).toBe('forbiddenriteshc')
    expect(poe2NinjaLeague('Hardcore Runes of Aldur')).toBe('runesofaldurhc')
    expect(poe2NinjaLeague('Standard')).toBe('standard')
    expect(poe2NinjaLeague('Hardcore')).toBe('hardcore')
    const slugs = Object.fromEntries(['Abyss', 'Delirium', 'Breach', 'Ritual', 'Expedition', 'Verisium', 'Currency', 'SoulCores', 'UncutGems', 'LineageSupportGems', 'Idols']
      .map(t => [t, slugForType(t)]))
    expect(slugs).toEqual({
      Abyss: 'abyssal-bones', Delirium: 'distilled-emotions', Breach: 'breach-catalyst', Ritual: 'omens', Expedition: 'expedition', Verisium: 'verisium',
      Currency: 'currency', SoulCores: 'soul-cores', UncutGems: 'uncut-gems', LineageSupportGems: 'lineage-support-gems', Idols: 'idols'
    })
    expect(typeForSlug('omens')).toBe('Ritual')
    // PoE 1 keeps its own.
    expect(inPoe1(() => typeForSlug('omens'))).toBe('Omen')
    expect(chaosOrbRow({ info: { refName: 'Chaos Orb', namespace: 'ITEM' } }, 400)?.url).toBe('https://poe.ninja/poe2/economy/currency')
  })
})

describe('waystones on the exchange', () => {
  it('maps a waystone to its tier entry', () => {
    expect(mapExchange(read('RareWaystoneT15Corrupted'))).toMatchObject({ tag: 'waystone-15', label: 'Waystone (Tier 15)' })
  })

  it('has the exchange tags trade2 lists', () => {
    for (const [name, tag] of [['Idol of Estazunti', 'idol-of-estazunti'], ['Lavish Wombgift', 'lavish-wombgift'], ["Ulaman's Gaze", 'ulamans-gaze']]) {
      expect(Data.ITEM_BY_REF('ITEM', name)?.[0]?.tradeTag, name).toBe(tag)
    }
  })
})

describe("What's new and the tour", () => {
  it('offers no PoE 1 sample check in PoE 2', () => {
    const line = { id: 'price-check-seller-hover', wmType: 'price-check' }
    // The dock passes byName false in PoE 2 (WhatsNew.vue sampleChecks).
    expect(hasShowMe(line, false)).toBe(false)
    expect(hasShowMe(line, true)).toBe(true)
  })

  it('says exalts, not chaos, in PoE 2', () => {
    const price = (steps: typeof TOUR_STEPS) => JSON.stringify(steps.find(s => s.id === 'price')!.text)
    expect(price(tourSteps())).toMatch(/in exalts/)
    expect(price(tourSteps())).not.toMatch(/chaos/)
    expect(inPoe1(() => tourSteps())).toBe(TOUR_STEPS)
  })
})
