// The flip families: Thread and catalyst recipes, Harvest rerolls, tier
// upgrades, and how each is priced.
import { describe, it, expect } from 'vitest'
import { DEFAULT_FLIP_SORT, buyList, flipModel, flipRange, parseExchange, sortFlips, supplyLevel, upgradeRows } from '@/web/woke/scarab-flip/calc'
import type { Quote } from '@/web/woke/scarab-flip/calc'
import { FAMILIES, bestFlip, familyById, flipRecipe, harvestCost, parseLifeforce, priceFlip, pricedFamilies, rangeOnly, shortName, shownFamily, unpricedShare, weightForPercent, weightRows } from '@/web/woke/scarab-flip/families'
import type { Exchanges, WeightOverrides } from '@/web/woke/scarab-flip/families'
import { CORRUPTION_ONLY, ESSENCE_TYPES } from '@/web/woke/essence-scan/essences'
import type { PriceItem } from '@/web/woke/market/types'

const PLAIN = { sellDiscount: 0, reroll: false }
const delirium = familyById('delirium')
const catalysts = familyById('catalysts')
const vendorCatalyst = catalysts.methods.find(m => m.id === 'vendor')!
const harvestCatalyst = catalysts.methods.find(m => m.id === 'harvest')!

function item (type: string, name: string, chaos: number): PriceItem {
  return { type, name, variant: '', chaos }
}

function quotes (prices: Record<string, number>) {
  return new Map<string, Quote>(Object.entries(prices).map(([name, chaos]) => [name, { chaos, tradedChaos: 1000 }]))
}

describe('Harvest rerolls', () => {
  it('costs one input plus lifeforce and never gives back the input', () => {
    const recipe = { inputs: 1, cost: 2, excludeInput: true, rareShare: null, weightOf: (n: string) => ({ A: { weight: 1, source: 'sample' as const }, B: { weight: 3, source: 'sample' as const } })[n] ?? null }
    const m = flipModel(quotes({ A: 4, B: 8 }), PLAIN, recipe)
    expect(m.recipeValue).toBeCloseTo((1 * 4 + 3 * 8) / 4, 8)
    // Rerolling A can only give B.
    expect(m.rows.find(r => r.name === 'A')!.profit).toBeCloseTo(8 - 4 - 2, 8)
    expect(m.rows.find(r => r.name === 'B')!.profit).toBeCloseTo(4 - 8 - 2, 8)
  })

  it('prices the craft from the right lifeforce, per item', () => {
    const method = familyById('delirium').methods[0]
    const items = [item('Currency', 'Primal Crystallised Lifeforce', 0.03), item('Currency', 'Vivid Crystallised Lifeforce', 0.2)]
    expect(method.lifeforce).toBe('Primal')
    expect(harvestCost(method, 30, items, null)).toBeCloseTo(0.9, 8)
    expect(harvestCost(harvestCatalyst, 30, items, null)).toBeCloseTo(6, 8)
    expect(harvestCost(method, 30, [], null)).toBeNull()
    expect(harvestCost(vendorCatalyst, 30, [], null)).toBe(0)
  })

  it('says so when there is no lifeforce price, instead of calling it free', () => {
    const items = [item('DeliriumOrb', 'Fine Delirium Orb', 30)]
    expect(priceFlip(delirium, delirium.methods[0], items, new Map(), PLAIN, 30)).toEqual({ kind: 'no-cost' })
  })

  it('solves rerolling exactly, even when almost everything gets rerolled', () => {
    // Weight 1 at 1000c, weight 999 at 1c, 1c a reroll: reroll until the 1000c.
    const recipe = { inputs: 1, cost: 1, excludeInput: false, rareShare: null, weightOf: (n: string) => ({ A: { weight: 1, source: 'sample' as const }, B: { weight: 999, source: 'sample' as const } })[n] ?? null }
    const m = flipModel(quotes({ A: 1000, B: 1 }), { sellDiscount: 0, reroll: true }, recipe)
    // worth = 1000 - 1000 = 0 is below B's 1c, so B sells instead: no reroll pays.
    expect(m.recipeValue).toBeCloseTo((1000 + 999) / 1000, 8)
    const pricey = flipModel(quotes({ A: 100000, B: 1 }), { sellDiscount: 0, reroll: true }, recipe)
    // Worth rerolling now: worth = 100000 - 1000 = 99000 as an input, plus the 1c.
    expect(pricey.buyUnder).toBeCloseTo(99000, 6)
    expect(pricey.recipeValue).toBeCloseTo(99001, 6)
  })

  it('reads a typed lifeforce cost: blank, zero or negative mean the listed cost', () => {
    expect(parseLifeforce('')).toBeUndefined()
    expect(parseLifeforce(0)).toBeUndefined()
    expect(parseLifeforce('-30')).toBeUndefined()
    expect(parseLifeforce('12')).toBe(12)
    expect(parseLifeforce(12)).toBe(12)
  })

  it('never treats a free or negative craft as profit from nothing', () => {
    const items = [item('Currency', 'Primal Crystallised Lifeforce', 0.03), item('Currency', 'Vivid Crystallised Lifeforce', 0)]
    expect(harvestCost(delirium.methods[0], -30, items, null)).toBe(0)
    // A zero price means poe.ninja has none, not that lifeforce is free.
    expect(harvestCost(harvestCatalyst, 30, items, null)).toBeNull()
  })

  it('rerolling cheap results settles even at one input per flip', () => {
    const family = familyById('delirium')
    const recipe = flipRecipe(family, family.methods[0], 1)
    const m = flipModel(quotes({ 'Fine Delirium Orb': 40, "Armoursmith's Delirium Orb": 5, "Jeweller's Delirium Orb": 10 }), { sellDiscount: 0, reroll: true }, recipe)
    expect(Number.isFinite(m.recipeValue)).toBe(true)
    expect(m.recipeValue).toBeGreaterThan(flipModel(quotes({ 'Fine Delirium Orb': 40, "Armoursmith's Delirium Orb": 5, "Jeweller's Delirium Orb": 10 }), PLAIN, recipe).recipeValue)
  })
})

describe('catalysts', () => {
  it('compares 3-for-1 vendoring, which can give the same type back, with Harvest', () => {
    expect(vendorCatalyst.inputs).toBe(3)
    expect(vendorCatalyst.excludeInput).toBe(false)
    expect(harvestCatalyst.inputs).toBe(1)
    expect(harvestCatalyst.excludeInput).toBe(true)
    const m = flipModel(quotes({ 'Imbued Catalyst': 2, 'Prismatic Catalyst': 100 }), PLAIN, flipRecipe(catalysts, vendorCatalyst, 0))
    expect(m.rows.find(r => r.name === 'Imbued Catalyst')!.profit).toBeCloseTo(m.recipeValue - 6, 8)
  })

  it('leaves Tainted out: the recipe never returns it', () => {
    const flip = priceFlip(catalysts, vendorCatalyst, [item('Currency', 'Imbued Catalyst', 2), item('Currency', 'Tainted Catalyst', 20), item('Currency', 'Divine Orb', 400)], new Map(), PLAIN, 30)
    expect(flip?.kind === 'pool' && flip.model.rows.map(r => r.name)).toEqual(['Imbued Catalyst'])
    expect(flip?.kind === 'pool' && flip.model.unrated).toEqual([])
  })
})

describe('upgrades', () => {
  it('prices 3 of a tier against 1 of the next, walking up the chain', () => {
    const rows = upgradeRows(quotes({ 'Black Oil': 13, 'Opalescent Oil': 44, 'Crimson Oil': 6 }), [['Crimson Oil', 'Black Oil', 'Opalescent Oil']], 0)
    expect(rows.map(r => [r.name, r.profit])).toEqual([
      ['Crimson to Black Oil', 13 - 18],
      ['Black to Opalescent Oil', 44 - 39]
    ])
    expect(rows[1].tradedPerDay).toBeCloseTo(1000 / 13, 8)
    // 25.6 recipes' worth of Black a day, but only 22.7 Opalescent sell.
    expect(rows[1].profitPerDay).toBeCloseTo(5 * 1000 / 44, 8)
    expect(buyList(rows, true).map(r => r.name)).toEqual(['Black to Opalescent Oil'])
  })

  it('hides a recipe whose result nobody trades', () => {
    const q = quotes({ 'Silver Oil': 100, 'Golden Oil': 500 })
    q.get('Golden Oil')!.tradedChaos = 0
    const rows = upgradeRows(q, [['Silver Oil', 'Golden Oil']], 0)
    expect(rows[0].profit).toBe(200)
    expect(rows[0].profitPerDay).toBe(0)
    expect(buyList(rows, true)).toEqual([])
    expect(buyList(rows, false).length).toBe(1)
  })

  it('shows profit per item put in', () => {
    const [row] = upgradeRows(quotes({ 'Black Oil': 13, 'Opalescent Oil': 44 }), [['Black Oil', 'Opalescent Oil']], 0)
    expect(row.profitEach).toBeCloseTo(5 / 3, 8)
    const recipe = flipRecipe(catalysts, vendorCatalyst, 0)
    const m = flipModel(quotes({ 'Imbued Catalyst': 2, 'Prismatic Catalyst': 100 }), PLAIN, recipe)
    const imbued = m.rows.find(r => r.name === 'Imbued Catalyst')!
    expect(imbued.profitEach).toBeCloseTo(imbued.profit / 3, 8)
  })

  it('does not count rounding noise as profit', () => {
    const rows = upgradeRows(quotes({ 'Violet Oil': 0.7, 'Crimson Oil': 2.1 }), [['Violet Oil', 'Crimson Oil']], 0)
    expect(buyList(rows, true)).toEqual([])
  })

  it('skips tiers with no price', () => {
    expect(upgradeRows(quotes({ 'Clear Oil': 1, 'Amber Oil': 9 }), [['Clear Oil', 'Sepia Oil', 'Amber Oil']], 0)).toEqual([])
  })

  it('takes the sell discount off the result', () => {
    const [row] = upgradeRows(quotes({ 'Black Oil': 10, 'Opalescent Oil': 100 }), [['Black Oil', 'Opalescent Oil']], 0.1)
    expect(row.profit).toBeCloseTo(60, 8)
  })

  it('builds essence lines that stay within one type', () => {
    const line = familyById('essences').chains!.find(c => c[0].endsWith('of Anger'))!
    expect(line[0]).toBe('Whispering Essence of Anger')
    expect(line[line.length - 1]).toBe('Deafening Essence of Anger')
    expect(line.every(n => n.endsWith('Essence of Anger'))).toBe(true)
  })
})

describe('priceFlip', () => {
  const essences = familyById('essences')
  const items = [
    item('Essence', 'Deafening Essence of Anger', 7),
    item('Essence', 'Deafening Essence of Greed', 4),
    item('Essence', 'Shrieking Essence of Anger', 1),
    item('Currency', 'Primal Crystallised Lifeforce', 0.03)
  ]

  it('rerolls essences within the priced tier, without counting others as unrated', () => {
    const flip = priceFlip(essences, essences.methods[0], items, new Map(), PLAIN, 30)
    expect(flip?.kind).toBe('pool')
    if (flip?.kind !== 'pool') return
    expect(flip.model.rows.map(r => r.name).sort()).toEqual(['Deafening Essence of Anger', 'Deafening Essence of Greed'])
    expect(flip.model.unrated).toEqual([])
    expect(flip.cost).toBeCloseTo(0.9, 8)
  })

  it('leaves the corruption-only essences out, however pricey they are', () => {
    const specials = CORRUPTION_ONLY.map(type => item('Essence', `Essence of ${type}`, 5000))
    const reroll = priceFlip(essences, essences.methods[0], items, new Map(), PLAIN, 30)
    const withSpecials = priceFlip(essences, essences.methods[0], [...items, ...specials], new Map(), PLAIN, 30)
    if (reroll?.kind !== 'pool' || withSpecials?.kind !== 'pool') throw new Error('expected a pool')
    expect(withSpecials.model.recipeValue).toBe(reroll.model.recipeValue)
    expect(withSpecials.model.rows).toEqual(reroll.model.rows)
    expect(withSpecials.model.unrated).toEqual([])
    const upgrades = priceFlip(essences, essences.methods[1], [...items, ...specials], new Map(), PLAIN, 30)
    expect(upgrades).toEqual(priceFlip(essences, essences.methods[1], items, new Map(), PLAIN, 30))
  })

  it('covers every essence type that has tiers', () => {
    const types = essences.chains!.map(c => c[0].replace('Whispering Essence of ', ''))
    expect([...types].sort()).toEqual([...ESSENCE_TYPES].sort())
    for (const type of ESSENCE_TYPES) expect(essences.weights![`Deafening Essence of ${type}`]).toBeGreaterThan(0)
  })

  it('counts Doubt in rerolls and tier upgrades', () => {
    const doubt = [
      item('Essence', 'Deafening Essence of Doubt', 2),
      item('Essence', 'Shrieking Essence of Doubt', 0.5),
      ...items
    ]
    const reroll = priceFlip(essences, essences.methods[0], doubt, new Map(), PLAIN, 30)
    if (reroll?.kind !== 'pool') throw new Error('expected a pool')
    expect(reroll.model.unrated).toEqual([])
    expect(reroll.model.rows.map(r => r.name)).toContain('Deafening Essence of Doubt')
    const upgrades = priceFlip(essences, essences.methods[1], doubt, new Map(), PLAIN, 30)
    if (upgrades?.kind !== 'upgrade') throw new Error('expected upgrades')
    expect(upgrades.rows.map(r => r.name)).toContain('Shrieking to Deafening Essence of Doubt')
  })

  it('upgrades across every tier', () => {
    const flip = priceFlip(essences, essences.methods[1], items, new Map(), PLAIN, 30)
    expect(flip?.kind === 'upgrade' && flip.rows.map(r => r.name)).toEqual(['Shrieking to Deafening Essence of Anger'])
  })

  it('tells prices nobody can use apart from no prices at all', () => {
    const lower = [item('Essence', 'Shrieking Essence of Anger', 1), item('Currency', 'Primal Crystallised Lifeforce', 0.03)]
    expect(priceFlip(essences, essences.methods[0], lower, new Map(), PLAIN, 30)).toEqual({ kind: 'no-pool' })
  })

  it('returns nothing when the family has no prices', () => {
    expect(priceFlip(delirium, delirium.methods[0], items, new Map(), PLAIN, 30)).toBeNull()
  })

  it('treats a feed holding only other items as no volume data', () => {
    const scarabsOnly = parseExchange({ core: { primary: 'chaos' }, items: [{ id: 'a', name: 'Abyss Scarab' }], lines: [{ id: 'a', primaryValue: 5, volumePrimaryValue: 100 }] })
    const flip = priceFlip(essences, essences.methods[0], items, new Map([['Essence', scarabsOnly]]), PLAIN, 30)
    expect(flip?.kind === 'pool' && flip.model.rows[0].tradedChaos).toBeNull()
  })
})

describe('bestFlip', () => {
  const feed = (name: string, chaos: number, traded: number) => parseExchange({
    core: { primary: 'chaos' },
    items: [{ id: name, name }],
    lines: [{ id: name, primaryValue: chaos, volumePrimaryValue: traded }]
  })
  const items = [
    item('DeliriumOrb', 'Fine Delirium Orb', 40),
    item('DeliriumOrb', "Armoursmith's Delirium Orb", 5),
    item('Oil', 'Black Oil', 10),
    item('Oil', 'Opalescent Oil', 100),
    item('Currency', 'Primal Crystallised Lifeforce', 0.03)
  ]

  it('picks across families by the profit the market can supply', () => {
    const exchanges: Exchanges = new Map([
      ['DeliriumOrb', feed("Armoursmith's Delirium Orb", 5, 500)],
      ['Oil', feed('Black Oil', 10, 100)]
    ])
    const best = bestFlip(items, exchanges, PLAIN, 30)
    expect(best?.family.id).toBe('delirium')
    expect(best?.name).toBe("Armoursmith's Delirium Orb")
    expect(best?.item).toBe("Armoursmith's Delirium Orb")
  })

  it('names the item to buy when the best flip is a recipe', () => {
    const oils = parseExchange({
      core: { primary: 'chaos' },
      items: [{ id: 'b', name: 'Black Oil' }, { id: 'o', name: 'Opalescent Oil' }],
      lines: [{ id: 'b', primaryValue: 10, volumePrimaryValue: 100 }, { id: 'o', primaryValue: 100, volumePrimaryValue: 100 }]
    })
    const exchanges: Exchanges = new Map([['Oil', oils]])
    const best = bestFlip([item('Oil', 'Black Oil', 10), item('Oil', 'Opalescent Oil', 100)], exchanges, PLAIN, 30)
    expect(best?.name).toBe('Black to Opalescent Oil')
    expect(best?.item).toBe('Black Oil')
  })

  it('never picks a low-confidence family', () => {
    const rich = [item('Runegraft', 'Runegraft of Quaffing', 1), item('Runegraft', 'Runegraft of the Bound', 2000)]
    const exchanges: Exchanges = new Map([['Runegraft', parseExchange({
      core: { primary: 'chaos' },
      items: [{ id: 'q', name: 'Runegraft of Quaffing' }, { id: 'b', name: 'Runegraft of the Bound' }],
      lines: [{ id: 'q', primaryValue: 1, volumePrimaryValue: 900 }, { id: 'b', primaryValue: 2000, volumePrimaryValue: 900 }]
    })]])
    expect(familyById('runegrafts').lowConfidence).toBeTruthy()
    expect(bestFlip(rich, exchanges, PLAIN, 30)).toBeNull()
  })

  it('ranks by profit without volume, below any flip with volume', () => {
    // Per item, the orb's +34c beats the oil's +23c, though the oil's recipe makes more.
    const noVolume = bestFlip(items, new Map(), PLAIN, 30)
    expect(noVolume?.name).toBe("Armoursmith's Delirium Orb")
    expect(noVolume?.profitEach).toBeCloseTo(34.1, 1)
    expect(noVolume?.profitPerDay).toBeNull()
    const oneFeed = bestFlip(items, new Map([['DeliriumOrb', feed("Armoursmith's Delirium Orb", 5, 500)]]), PLAIN, 30)
    expect(oneFeed?.family.id).toBe('delirium')
  })
})

describe('family data', () => {
  it('every family can be priced some way', () => {
    for (const f of FAMILIES) {
      for (const m of f.methods) {
        if (m.id === 'upgrade') expect(f.chains?.length, f.id).toBeGreaterThan(0)
        else expect(Boolean(f.weights || f.weightOf), f.id).toBe(true)
      }
    }
  })

  it('every weighted item belongs to its family', () => {
    for (const f of FAMILIES) {
      for (const name of Object.keys(f.weights ?? {})) expect(f.match(name), name).toBe(true)
    }
  })

  it('reports the weight sitting on unpriced items', () => {
    const family = { ...delirium, weights: { 'Fine Delirium Orb': 3, 'Imperial Delirium Orb': 1 } }
    expect(unpricedShare(family, quotes({ 'Fine Delirium Orb': 30 }))).toBeCloseTo(0.25, 8)
  })

  it('shortens names without losing what tells them apart', () => {
    expect(shortName("Armoursmith's Delirium Orb")).toBe("Armoursmith's")
    expect(shortName('Scorched Fossil')).toBe('Scorched')
    expect(shortName('Imbued Catalyst')).toBe('Imbued')
    expect(shortName('Deafening Essence of Anger')).toBe('Deafening Anger')
    expect(shortName('Runegraft of the Bound')).toBe('Bound')
    expect(shortName('Legion Thread')).toBe('Legion')
    expect(shortName('Black to Opalescent Oil')).toBe('Black to Opalescent Oil')
  })
})

describe('flip supply and sorting', () => {
  it('grades daily volume as a word on one scale', () => {
    expect(supplyLevel(null)).toBeNull()
    expect(supplyLevel(0)).toBe('None')
    expect(supplyLevel(0.5)).toBe('Low')
    expect(supplyLevel(19.9)).toBe('Low')
    expect(supplyLevel(20)).toBe('Medium')
    expect(supplyLevel(99.9)).toBe('Medium')
    expect(supplyLevel(100)).toBe('High')
  })

  it('grades an upgrade by the thinner side of the market', () => {
    // 3000 of the input a day, but only 10 of the result, so 30 inputs.
    const quotes = new Map([
      ['Black Oil', { chaos: 1, tradedChaos: 3000 }],
      ['Opalescent Oil', { chaos: 10, tradedChaos: 100 }]
    ])
    const [row] = upgradeRows(quotes, [['Black Oil', 'Opalescent Oil']], 0)
    expect(row.tradedPerDay).toBe(3000)
    expect(row.supplyPerDay).toBeCloseTo(30, 8)
    expect(supplyLevel(row.supplyPerDay)).toBe('Medium')
  })

  const row = (name: string, chaos: number, profitEach: number, supplyPerDay: number | null) => ({ name, chaos, profitEach, supplyPerDay })
  const a = row('Alpha', 5, 1, 500)
  const b = row('Bravo', 1, 9, 30)
  const c = row('Charlie', 9, 4, 5)
  const d = row('Delta', 2, 2, 150)
  const rows = [a, b, c, d]
  const order = (list: typeof rows) => list.map(r => r.name[0]).join('')

  it('defaults to the biggest profit each', () => {
    expect(DEFAULT_FLIP_SORT).toEqual({ key: 'profit', dir: 'desc' })
    expect(order(sortFlips(rows, DEFAULT_FLIP_SORT))).toBe('BCDA')
  })

  it('sorts each column both ways without touching the input', () => {
    expect(order(sortFlips(rows, { key: 'profit', dir: 'asc' }))).toBe('ADCB')
    expect(order(sortFlips(rows, { key: 'price', dir: 'desc' }))).toBe('CADB')
    expect(order(sortFlips(rows, { key: 'price', dir: 'asc' }))).toBe('BDAC')
    expect(order(sortFlips(rows, { key: 'item', dir: 'asc' }))).toBe('ABCD')
    expect(order(sortFlips(rows, { key: 'item', dir: 'desc' }))).toBe('DCBA')
    expect(order(rows)).toBe('ABCD')
  })

  it('sorts supply by word, best profit first inside a word in both directions', () => {
    expect(order(sortFlips(rows, { key: 'supply', dir: 'desc' }))).toBe('DABC')
    expect(order(sortFlips(rows, { key: 'supply', dir: 'asc' }))).toBe('CBDA')
  })

  it('puts rows with no trades below Low, and unknown supply below those', () => {
    const none = row('Echo', 1, 100, 0)
    const unknown = row('Foxtrot', 1, 100, null)
    expect(order(sortFlips([...rows, none, unknown], { key: 'supply', dir: 'desc' })).slice(-3)).toBe('CEF')
  })

  it('sorts names as shown', () => {
    const named = [row('Zed Scarab of A', 1, 1, 1), row('Abe Scarab of B', 1, 1, 1)]
    expect(sortFlips(named, { key: 'item', dir: 'asc' }, n => n.split(' of ')[1])[0].name).toBe('Zed Scarab of A')
  })
})

describe('estimated and your own weights', () => {
  const opts = { sellDiscount: 0, reroll: false }
  const orbs = (): PriceItem[] => [
    item('DeliriumOrb', 'Fine Delirium Orb', 10),
    item('DeliriumOrb', 'Singular Delirium Orb', 10),
    item('DeliriumOrb', 'Spectral Delirium Orb', 10)
  ]
  const family = familyById('delirium')
  const method = family.methods[0]
  const lifeforce: Exchanges = new Map()
  const rows = (weights?: WeightOverrides) => {
    const items = [...orbs(), item('Currency', 'Primal Crystallised Lifeforce', 0.01)]
    const flip = priceFlip(family, method, items, lifeforce, opts, 30, weights)
    if (flip?.kind !== 'pool') throw new Error('expected a pool')
    return flip.model
  }

  it('gives an unmeasured orb the average of the others, and marks it', () => {
    const m = rows()
    expect(m.unrated).toEqual([])
    const row = m.rows.find(r => r.name === 'Spectral Delirium Orb')!
    expect(row.weightSource).toBe('estimate')
    // Your own numbers don't move what an estimate is worth.
    const fine = rows({ delirium: { 'Fine Delirium Orb': 9 } }).rows
    const spectral = fine.find(r => r.name === 'Spectral Delirium Orb')!
    const singular = fine.find(r => r.name === 'Singular Delirium Orb')!
    expect(spectral.share / singular.share).toBeCloseTo(row.share / m.rows.find(r => r.name === 'Singular Delirium Orb')!.share, 8)
    expect(row.share).toBeCloseTo(1 / 3, 8)
  })

  it('leaves catalysts with no weight out, since they do not estimate', () => {
    expect(familyById('catalysts').estimateMissing).toBeFalsy()
  })

  it('marks Doubt as an estimate', () => {
    const recipe = flipRecipe(familyById('essences'), familyById('essences').methods[0], 0)
    expect(recipe.weightOf('Deafening Essence of Doubt')?.source).toBe('estimate')
    expect(recipe.weightOf('Deafening Essence of Woe')?.source).toBe('sample')
  })

  it('lets your weight win, and ignores a broken one', () => {
    const m = rows({ delirium: { 'Fine Delirium Orb': 0.5 } })
    const fine = m.rows.find(r => r.name === 'Fine Delirium Orb')!
    expect(fine.weightSource).toBe('yours')
    const broken = rows({ delirium: { 'Fine Delirium Orb': Number.NaN } })
    expect(broken.rows.find(r => r.name === 'Fine Delirium Orb')!.weightSource).toBe('sample')
  })

  it('keeps a 0 weight item as an input, but never as a result or a rare', () => {
    const m = rows({ delirium: { 'Fine Delirium Orb': 0 } })
    const fine = m.rows.find(r => r.name === 'Fine Delirium Orb')!
    expect(fine.share).toBe(0)
    expect(fine.rare).toBe(false)
    const items = [...orbs(), item('Currency', 'Primal Crystallised Lifeforce', 0.01)]
    const reroll = priceFlip(family, method, items, lifeforce, { sellDiscount: 0, reroll: true }, 30, { delirium: { 'Fine Delirium Orb': 0 } })
    expect(reroll?.kind === 'pool' && Number.isFinite(reroll.model.recipeValue)).toBe(true)
    const none = rows({ delirium: { 'Fine Delirium Orb': 0, 'Singular Delirium Orb': 0, 'Spectral Delirium Orb': 0 } })
    expect(none.rows.every(r => r.share === 0)).toBe(true)
  })

  it('reaches the typed share, and keeps the others in proportion', () => {
    const names = ['Fine Delirium Orb', 'Singular Delirium Orb', 'Spectral Delirium Orb', 'Not An Orb']
    const before = weightRows(family, names)
    expect(before.map(r => r.name)).not.toContain('Not An Orb')
    expect(before.reduce((n, r) => n + r.percent!, 0)).toBeCloseTo(100, 8)
    const weight = weightForPercent(family, names, undefined, 'Singular Delirium Orb', 25)
    const after = weightRows(family, names, { 'Singular Delirium Orb': weight })
    expect(after.find(r => r.name === 'Singular Delirium Orb')).toMatchObject({ source: 'yours' })
    expect(after.find(r => r.name === 'Singular Delirium Orb')!.percent).toBeCloseTo(25, 8)
    const share = (rs: typeof after, n: string) => rs.find(r => r.name === n)!.percent!
    expect(share(after, 'Fine Delirium Orb') / share(after, 'Spectral Delirium Orb'))
      .toBeCloseTo(share(before, 'Fine Delirium Orb') / share(before, 'Spectral Delirium Orb'), 8)
  })
})

describe('families poe.ninja prices', () => {
  const item = (type: string, name: string): PriceItem => ({ type, name, variant: '', chaos: 1 })

  it('drops the scarab tab when the league has no scarab prices (3.30)', () => {
    const items = [item('DeliriumOrb', 'Fine Delirium Orb'), item('Oil', 'Golden Oil')]
    const ids = pricedFamilies(items).map(f => f.id)
    expect(ids).not.toContain('scarabs')
    expect(ids).toContain('delirium')
    expect(shownFamily('scarabs', pricedFamilies(items)).id).toBe(ids[0])
  })

  it('keeps every family before any prices arrive, or when none match', () => {
    expect(pricedFamilies(null)).toBe(FAMILIES)
    expect(pricedFamilies([item('Currency', 'Chaos Orb')])).toBe(FAMILIES)
  })

  it('keeps the picked family when it is priced', () => {
    const items = [item('Thread', 'Legion Thread'), item('Oil', 'Golden Oil')]
    expect(shownFamily('oils', pricedFamilies(items)).id).toBe('oils')
  })
})

describe('3.30 families', () => {
  const threads = familyById('threads')
  const items = [
    item('Thread', 'Legion Thread', 4), item('Thread', 'Abyss Thread', 3.6), item('Thread', 'Expedition Thread', 0.2),
    item('Thread', 'Frayed Thread', 1), item('Currency', 'Chaos Orb', 1)
  ]

  it('shows Threads as a range, not an average, while the odds are unmeasured', () => {
    expect(threads.methods.map(m => [m.id, m.inputs, m.excludeInput])).toEqual([['vendor', 3, true]])
    expect(rangeOnly(threads)).toBe(true)
    const flip = priceFlip(threads, threads.methods[0], items, new Map(), PLAIN, 30)
    if (flip?.kind !== 'range') throw new Error('expected a range')
    // Frayed Thread isn't a Thread. Cheapest input first.
    expect(flip.rows.map(r => r.name)).toEqual(['Expedition Thread', 'Abyss Thread', 'Legion Thread'])
    const expedition = flip.rows[0]
    expect(expedition.cost).toBeCloseTo(0.6, 8)
    // A Thread can't give itself back.
    expect(expedition.low).toEqual({ name: 'Abyss Thread', chaos: 3.6 })
    expect(expedition.high).toEqual({ name: 'Legion Thread', chaos: 4 })
    const legion = flip.rows[2]
    expect(legion.low.name).toBe('Expedition Thread')
    expect(legion.high.name).toBe('Abyss Thread')
  })

  it('takes the sell discount off the results and lists only traded inputs, though any can come back', () => {
    const quotes = new Map([
      ['A Thread', { chaos: 1, tradedChaos: 50 }],
      ['B Thread', { chaos: 10, tradedChaos: 50 }],
      ['C Thread', { chaos: 500, tradedChaos: 0 }]
    ])
    const rows = flipRange(quotes, { inputs: 3, cost: 0, excludeInput: true }, 0.1, true)
    expect(rows.map(r => r.name)).toEqual(['A Thread', 'B Thread'])
    expect(rows[0].high).toEqual({ name: 'C Thread', chaos: 450 })
    expect(rows[1].low).toEqual({ name: 'A Thread', chaos: 0.9 })
    expect(flipRange(quotes, { inputs: 3, cost: 0, excludeInput: true }, 0, false).map(r => r.name)).toEqual(['A Thread', 'B Thread', 'C Thread'])
  })

  it('averages Threads with every untouched one at 1 once you set your own weights', () => {
    const own = { threads: { 'Legion Thread': 1 } }
    expect(rangeOnly(threads, own.threads)).toBe(false)
    const flip = priceFlip(threads, threads.methods[0], items, new Map(), PLAIN, 30, own)
    if (flip?.kind !== 'pool') throw new Error('expected a pool')
    // Frayed Thread isn't a Thread.
    expect(flip.model.rows.map(r => r.name).sort()).toEqual(['Abyss Thread', 'Expedition Thread', 'Legion Thread'])
    expect(flip.model.rows.every(r => Math.abs(r.share - 1 / 3) < 1e-9)).toBe(true)
    const expedition = flip.model.rows.find(r => r.name === 'Expedition Thread')!
    expect(expedition.profitEach).toBeCloseTo(((4 + 3.6) / 2 - 3 * 0.2) / 3, 8)
  })

  it('keeps low-confidence Threads out of the best flip', () => {
    expect(threads.lowConfidence).toBeTruthy()
    const best = bestFlip(items, new Map(), PLAIN, 30)
    expect(best?.family.id).not.toBe('threads')
  })

  it('names Frayed Thread as what opens to a random Thread', () => {
    expect(threads.opener).toBe('Frayed Thread')
  })

  it('has no scarab tab', () => {
    expect(FAMILIES.map(f => f.id)).not.toContain('scarabs')
  })

  it('weighs only the Delirium Orbs that drop in 3.30', () => {
    expect(delirium.match('Threaded Delirium Orb')).toBe(true)
    for (const gone of ['Skittering', 'Fragmented', 'Abyssal', 'Imperial', 'Timeless', 'Obscured', 'Fossilised']) {
      expect(delirium.match(`${gone} Delirium Orb`)).toBe(false)
    }
    expect(Object.keys(delirium.weights!)).toHaveLength(11)
    expect(delirium.weights!['Threaded Delirium Orb']).toBe(0.035405)
  })

  it('leaves catalysts out that a recipe or reroll can never give', () => {
    for (const name of ['Tainted Catalyst', 'Sinistral Catalyst', 'Dextral Catalyst']) expect(catalysts.match(name)).toBe(false)
    expect(catalysts.match('Imbued Catalyst')).toBe(true)
  })
})
