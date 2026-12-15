// The Prices tab's doubt and week read poe.ninja's row for each item by name
// (loot-filter/ninja-find.ts). Bug hunt 2026-12-15 (WOKEPOET-1009): the
// lookup only found rows with a variant, so it missed PoE 1's currency, cards
// and most uniques and every PoE 2 exchange row: no item there ever needed a
// second look for a thin market or a fake-price sign, and most rows drew no
// week. Run on poe.ninja's real replies (testing/fixtures/http/poe.ninja).
import fs from 'fs'
import path from 'path'
import { describe, it, expect, vi, afterAll } from 'vitest'
import { nextTick, shallowRef } from 'vue'

const state = { poe2: false, blob: '' }
vi.mock('@/assets/data', async (orig) => ({ ...await orig<object>(), isPoe2Data: () => state.poe2 }))
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response(state.blob) } }))
vi.mock('@/web/background/Leagues', () => ({
  useLeagues: () => ({
    selected: shallowRef({ id: 'Mirage', isPopular: true, realm: 'pc-ggg' }),
    selectedId: shallowRef('Mirage')
  })
}))
vi.mock('@/web/background/poe2/ninja', async (orig) => ({ ...await orig<object>(), loadPoe2Overviews: async () => state.blob }))

const { usePoeninja } = await import('@/web/background/Prices')
const { denseBlock, exchangeBlock, itemRows } = await import('@/web/background/poe2/ninja')
const { lootNinjaFind } = await import('@/web/woke/loot-filter/ninja-find')
const { itemDoubt, moveTrust } = await import('@/web/woke/loot-filter/price-review')
const { lootGame } = await import('@/web/woke/loot-filter/loot-game')
type CurrencyItem = import('@/web/woke/loot-filter/currency-weights').CurrencyItem
type PriceReview = import('@/web/woke/loot-filter/step-hold').PriceReview
type NinjaFind = import('@/web/woke/loot-filter/price-review').NinjaFind

afterAll(() => { lootGame.value = 'poe1'; vi.restoreAllMocks() })

const FIXTURES = path.join(__dirname, '../../../testing/fixtures/http/poe.ninja')
const POE1 = fs.readFileSync(path.join(FIXTURES, 'poe1/api/economy/current/dense/overviews.json'), 'utf8')
const poe2Reply = (t: string) => JSON.parse(fs.readFileSync(path.join(FIXTURES, `poe2/1.0-${t}.json`), 'utf8'))

let clock = Date.UTC(2026, 11, 15, 10)
vi.spyOn(Date, 'now').mockImplementation(() => clock)
async function load (blob: string, poe2: boolean) {
  state.blob = blob
  state.poe2 = poe2
  lootGame.value = poe2 ? 'poe2' : 'poe1'
  // Past the 31 min refresh, so each load reads the new reply.
  clock += 32 * 60_000
  const ninja = usePoeninja()
  ninja.queuePricesFetch()
  for (let i = 0; i < 10; i++) {
    await Promise.resolve()
    await nextTick()
  }
  await new Promise(resolve => setTimeout(resolve, 0))
  return ninja
}

const item = (name: string, cat: string, extra: Partial<CurrencyItem> = {}): CurrencyItem =>
  ({ name, cls: 'Stackable Currency', type: 'currency', tier: null, cat, chaos: 1, est: false, full: 1, ...extra })
const move = (it: CurrencyItem, ref: number, live: number): PriceReview =>
  ({ key: it.name, name: it.name, cat: it.cat, ref, live, from: 1, to: 2, item: it })

describe('the Prices tab finds poe.ninja\'s row for every item (PoE 1)', () => {
  it('currency, cards and uniques without a variant: found, with the league\'s days', async () => {
    const ninja = await load(POE1, false)
    const find = lootNinjaFind(ninja)
    expect(find('ITEM', 'Divine Orb')).toMatchObject({ name: 'Divine Orb', chaos: 180, days: 7 })
    expect(find('DIVINATION_CARD', 'The Doctor')).toMatchObject({ name: 'The Doctor', chaos: 900 })
    expect(find('UNIQUE', 'Headhunter')).toMatchObject({ name: 'Headhunter', chaos: 9000 })
    // A unique poe.ninja lists only by variant: its first one, as before.
    expect(find('UNIQUE', 'Lost Unity')).toMatchObject({ variant: 'Formless Ring', chaos: 900 })
    expect(find('ITEM', 'Not An Item')).toBeNull()
    // The week line: The Divination Scarab of The Cloister rose 30 → 40 over the week.
    const scarab = item('Divination Scarab of The Cloister', 'scarabs')
    expect(moveTrust(move(scarab, 20, 30), find).week).toHaveLength(7)
  })

  it('a card priced on one day only (fake listings) needs a second look', async () => {
    // poe.ninja's real reply, The Doctor priced today and on no day before.
    const ninja = await load(POE1.replace('"name":"The Doctor","chaos":900,"graph":[0,0,0,0,0,0,0]', '"name":"The Doctor","chaos":900,"graph":[null,null,null,null,null,null,0]'), false)
    const doubt = itemDoubt(lootNinjaFind(ninja))
    expect(doubt(item('The Doctor', 'cards', { cls: 'Divination Cards', type: 'divination' }))).toBe(true)
    expect(doubt(item('The Apothecary', 'cards', { cls: 'Divination Cards', type: 'divination' }))).toBe(false)
  })
})

describe('the Prices tab finds poe.ninja\'s row for every item (PoE 2)', () => {
  // Real 1.0 Breach reply: both catalysts traded under 0.05 divines. A
  // Constricting Command on a Runemastered Viper Cap listed first, on few
  // listings, and on its own base; a unique flask has no variant.
  const core = poe2Reply('breach').core
  const caps = itemRows('UniqueArmour', {
    core,
    lines: [
      { name: 'Constricting Command', baseType: 'Runemastered Viper Cap', primaryValue: 5.3, listingCount: 3 },
      { name: 'Constricting Command', baseType: 'Viper Cap', primaryValue: 24, listingCount: 40 }
    ]
  })!
  const flasks = itemRows('UniqueFlask', { core, lines: [{ name: 'Olroth\'s Resolve', baseType: 'Ultimate Life Flask', primaryValue: 90, listingCount: 4 }] })!
  const blob = () => `{"overviews":[${[
    exchangeBlock('Breach', poe2Reply('breach'))!,
    exchangeBlock('Ritual', poe2Reply('ritual'))!,
    denseBlock('UniqueArmour', caps),
    denseBlock('UniqueFlask', flasks)
  ].join(',')}]}`

  it('exchange rows have no variant: found, and a thin one needs a second look', async () => {
    const ninja = await load(blob(), true)
    const find = lootNinjaFind(ninja)
    expect(find('ITEM', 'Esh\'s Catalyst')).toMatchObject({ name: 'Esh\'s Catalyst', vol: 0.008919 })
    const doubt = itemDoubt(find)
    expect(doubt(item('Esh\'s Catalyst', 'breach2'))).toBe(true)
    // Omen of Light traded well: a real price.
    expect(find('ITEM', 'Omen of Light')).not.toBeNull()
    expect(doubt(item('Omen of Light', 'omens2'))).toBe(false)
  })

  it('a unique reads its own base\'s row, never the Runemastered copy; a flask its plain row', async () => {
    const ninja = await load(blob(), true)
    const find = lootNinjaFind(ninja)
    expect(find('UNIQUE', 'Constricting Command')).toMatchObject({ variant: 'Viper Cap', list: 40 })
    const doubt = itemDoubt(find)
    const cap = item('Viper Cap', 'uniques', { cls: 'Helmets', type: 'uniques', top: 'Constricting Command' })
    expect(doubt(cap)).toBe(false)
    expect(find('UNIQUE', 'Olroth\'s Resolve')).toMatchObject({ list: 4 })
    expect(doubt(item('Ultimate Life Flask', 'uniques', { cls: 'Life Flasks', type: 'uniques', top: 'Olroth\'s Resolve' }))).toBe(true)
  })
})

// The build (itemDoubt: holds the move) and the Prices tab (moveTrust: the
// "Needs a second look" fold) read the row by one rule, with the context
// every other window gives price-trust.ts.
describe('one doubt rule for the build and the Prices tab', () => {
  const gappy = [null, null, null, 0, null, 10, 172]
  const card = item('The Apothecary', 'cards', { cls: 'Divination Cards', type: 'divination' })
  const belt = item('Leather Belt', 'uniques', { cls: 'Belts', type: 'uniques', top: 'Headhunter' })
  const agree = (it: CurrencyItem, find: NinjaFind) =>
    expect(moveTrust(move(it, 10, 100), find).why != null).toBe(itemDoubt(find)(it))

  it('PoE 1: a market thin only for gaps in its line is no doubt on either', () => {
    state.poe2 = false
    const find = () => ({ chaos: 155, graph: gappy, days: 7 })
    const t = moveTrust(move(card, 57, 155), find)
    expect(t.doubt?.kind).toBe('thin')
    expect(t.why).toBeNull()
    expect(itemDoubt(find)(card)).toBe(false)
    agree(card, find)
  })

  it('PoE 2: few listings is a doubt on both, though poe.ninja\'s line has none', () => {
    state.poe2 = true
    const find = (ns: string) => ns === 'UNIQUE' ? { chaos: 1586, list: 3 } : null
    const shoes = item('Runemastered Hunting Shoes', 'uniques', { cls: 'Boots', type: 'uniques', top: 'Briarpatch' })
    const t = moveTrust(move(shoes, 1.2, 1586), find)
    expect(t.doubt).toBeNull()
    expect(t.why).toBe('3 listings')
    agree(shoes, find)
    state.poe2 = false
  })

  it('PoE 1: a unique priced on one day is real (gear trades on few days); a card isn\'t', () => {
    state.poe2 = false
    const oneDay = [null, null, null, null, null, null, 0]
    const find = (ns: string) => ns === 'UNIQUE' || ns === 'DIVINATION_CARD' ? { chaos: 9000, graph: oneDay, days: 7 } : null
    expect(itemDoubt(find)(belt)).toBe(false)
    expect(itemDoubt(find)(card)).toBe(true)
    agree(belt, find)
    agree(card, find)
  })

  it('PoE 1: a gear step waits for 3 days before it, not 2', () => {
    state.poe2 = false
    // 100c on two days, 1,000c today.
    const step = [null, null, null, null, 0, 0, 900]
    const find = (ns: string) => ns === 'UNIQUE' || ns === 'DIVINATION_CARD' ? { chaos: 1000, graph: step, days: 7 } : null
    expect(itemDoubt(find)(belt)).toBe(false)
    expect(itemDoubt(find)(card)).toBe(true)
  })

  it('PoE 1: on a league\'s first day nothing is "only priced today"', () => {
    state.poe2 = false
    const today = [null, null, null, null, null, null, 0]
    expect(itemDoubt(() => ({ chaos: 900, graph: today, days: 1 }))(card)).toBe(false)
    expect(itemDoubt(() => ({ chaos: 900, graph: today, days: 7 }))(card)).toBe(true)
  })
})

// The week line of a unique base priced by its average draws its top
// unique's week, in the Loot tab's unit like every price the tab prints.
describe('the week line\'s unit', () => {
  const graph = [0, 4, 10, 40, 90, 130, 172]
  const uniques = [{ name: 'Sacred Focus', chaos: 80, tier: null, counted: true, chase: false, out: false }]
  const base = item('Antique Rod', 'uniques', { cls: 'Wands', type: 'uniques', chaos: 30, avg: true, of: 1, uniques })
  for (const game of ['poe1', 'poe2'] as const) {
    it(`${game}: today is the top unique's price on the Loot tab, not poe.ninja's chaos`, () => {
      state.poe2 = game === 'poe2'
      lootGame.value = game
      // PoE 2: poe.ninja's row in chaos (36c), the Loot tab in exalts (80 ex).
      const chaos = game === 'poe2' ? 36 : 80
      const t = moveTrust(move(base, 20, 30), (ns, name) => ns === 'UNIQUE' && name === 'Sacred Focus' ? { chaos, graph } : null)
      expect(t.weekOf).toBe('Sacred Focus')
      expect(t.week[6]).toBeCloseTo(80, 5)
      expect(t.week[0]).toBeCloseTo(80 / 2.72, 3)
      state.poe2 = false
      lootGame.value = 'poe1'
    })
  }
})
