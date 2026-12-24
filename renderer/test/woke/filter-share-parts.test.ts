import { describe, it, expect } from 'vitest'
import { defaultPresets } from '@/web/woke/loot-filter/presets'
import type { Presets } from '@/web/woke/loot-filter/presets'
import { ALL_PARTS, mergeParts, partOfKey } from '@/web/woke/loot-filter/share-parts'
import { decodeChanges, encodeChanges } from '@/web/woke/loot-filter/share'

const CATS: Record<string, string> = { 'Divine Orb': 'orbs', 'The Doctor': 'carduniq' }
const catOf = (n: string) => CATS[n]

function mine (): Presets {
  const p = defaultPresets()
  p.currency.on = true
  p.currency.line = 0.5
  p.currency.bias = { orbs: 120, carduniq: 80 }
  p.currency.rulers = { orbs: [1, 2, 3, 4, 5] }
  p.currency.offBy = { all: [1], cards: [2] }
  p.currency.items = { 'Divine Orb': { step: 4 }, 'The Doctor': { min: 2 }, 'Odd Thing': { price: 3 } }
  p.currency.mapFrom = 11
  p.currency.catMode = { rclink6: 'off' }
  p.currency.sizeCut = 'on'
  p.volume = { on: true, percent: 40 }
  p.gear = { ...p.gear }
  return p
}

describe('share parts', () => {
  it('sorts keys onto their pages', () => {
    expect(partOfKey('orbs')).toBe('currency')
    expect(partOfKey('carduniq')).toBe('cards')
    expect(partOfKey('cards')).toBe('cards')
    expect(partOfKey('gold')).toBe('currency')
    expect(partOfKey('all')).toBe('loot')
    expect(partOfKey('rclink6')).toBe('gear')
    expect(partOfKey('rcmig')).toBe('gear')
    expect(partOfKey('somethingnew')).toBe('loot')
  })

  it('takes only the Cards page', () => {
    const got = mergeParts(defaultPresets(), mine(), ['cards'], catOf)
    expect(got.currency.bias).toEqual({ carduniq: 80 })
    expect(got.currency.items).toEqual({ 'The Doctor': { min: 2 } })
    expect(got.currency.offBy).toEqual({ all: [], cards: [2] })
    expect(got.currency.rulers).toEqual({})
    expect(got.currency.line).toBe(defaultPresets().currency.line)
    expect(got.currency.on).toBe(false)
    expect(got.volume.on).toBe(false)
    expect(got.currency.catMode).toEqual({})
  })

  it('Uniques takes its Size cut, Jewels its cluster prices, Gear the recipes', () => {
    const p = mine()
    p.clusterPrices = { ...p.clusterPrices, on: !p.clusterPrices.on }
    expect(mergeParts(defaultPresets(), p, ['uniques'], catOf).currency.sizeCut).toBe('on')
    expect(mergeParts(defaultPresets(), p, ['loot'], catOf).currency.sizeCut).toBeUndefined()
    expect(mergeParts(defaultPresets(), p, ['jewels'], catOf).clusterPrices.on).toBe(p.clusterPrices.on)
    expect(mergeParts(defaultPresets(), p, ['gear'], catOf).currency.catMode).toEqual({ rclink6: 'off' })
  })

  it('All loot carries the main ruler and items it cannot place', () => {
    const got = mergeParts(defaultPresets(), mine(), ['loot'], catOf)
    expect(got.currency.on).toBe(true)
    expect(got.currency.line).toBe(0.5)
    expect(got.currency.offBy.all).toEqual([1])
    expect(got.currency.items).toEqual({ 'Odd Thing': { price: 3 } })
    expect(got.currency.mapFrom).toBe(1)
  })

  it('importing a page replaces it and keeps the rest of mine', () => {
    const theirs = defaultPresets()
    theirs.currency.items = { 'Divine Orb': { step: 1 } }
    theirs.currency.bias = { essences: 150 }
    const got = mergeParts(mine(), theirs, ['currency'], catOf)
    expect(got.currency.items).toEqual({ 'Divine Orb': { step: 1 }, 'The Doctor': { min: 2 }, 'Odd Thing': { price: 3 } })
    expect(got.currency.bias).toEqual({ essences: 150, carduniq: 80 })
    expect(got.currency.rulers).toEqual({})
    expect(got.currency.line).toBe(0.5)
    expect(got.volume.on).toBe(true)
  })

  it("how prices update stays yours: it saves by itself, so Discard couldn't take a code's back", () => {
    const theirs = mine()
    theirs.currency.review = 'drops'
    const ask = mine()
    ask.currency.review = true
    expect(mergeParts(mine(), theirs, ALL_PARTS, catOf).currency.review).toBeUndefined()
    expect(mergeParts(ask, theirs, ALL_PARTS, catOf).currency.review).toBe(true)
    expect(mergeParts(ask, mine(), ['loot'], catOf).currency.review).toBe(true)
  })

  it('switches nobody could turn off here stay out, from an old code or from before', () => {
    const old = () => ({ ...mine(), quiet: { on: true, keepTiers: 3 }, sixSockets: { on: true }, dust: { on: true, fromPrices: true, line: 5000 }, weapons: { on: true, archetype: 'bow' as const, classes: [] } })
    for (const got of [mergeParts(old(), mine(), ['cards'], catOf), mergeParts(mine(), old(), ALL_PARTS, catOf)]) {
      const d = defaultPresets()
      expect([got.quiet, got.sixSockets, got.dust]).toEqual([d.quiet, d.sixSockets, d.dust])
      expect(got.weapons.on).toBe(false)
      expect(got.volume).toEqual({ on: true, percent: 40 })
    }
    expect(mergeParts(mine(), old(), ALL_PARTS, catOf).weapons.archetype).toBe('bow')
  })

  it('all parts is the whole thing', () => {
    expect(mergeParts(defaultPresets(), mine(), ALL_PARTS, catOf)).toEqual(mergeParts(mine(), mine(), [], catOf))
  })

  it('a code of the whole filter puts all of it in another profile, and nothing of the old one stays', async () => {
    // As ShareBox.vue sends it.
    const code = await encodeChanges({ edits: [], rules: [], presets: mergeParts(defaultPresets(), mine(), ALL_PARTS, () => undefined), name: 'Mine' })
    const s = await decodeChanges(code)
    expect(s.parts).toBeUndefined()
    const theirs = defaultPresets()
    theirs.currency.items = { 'Mirror of Kalandra': { step: 1 } }
    theirs.currency.bias = { essences: 150 }
    expect(mergeParts(theirs, s.presets, ALL_PARTS, () => undefined)).toEqual(mergeParts(defaultPresets(), mine(), ALL_PARTS, catOf))
  })

  it('an older code keeps its parts and name, and a code without parts is all of it', async () => {
    const code = await encodeChanges({ edits: [], rules: [], presets: defaultPresets(), parts: ['cards', 'bogus' as never], name: 'Juicer\n"x' })
    const back = await decodeChanges(code)
    expect(back.parts).toEqual(['cards'])
    expect(back.name).toBe('Juicer x')
    const old = await decodeChanges(`WOKEF0.${btoa(JSON.stringify({ v: 1, edits: [], rules: [], locks: [] }))}`)
    expect(old.parts).toBeUndefined()
    const p = defaultPresets()
    p.currency.items = { 'The Doctor': { min: 2 } }
    const withCats = await decodeChanges(await encodeChanges({ edits: [], rules: [], presets: p, itemCats: { 'The Doctor': 'carduniq', 'Not There': 'orbs', 'Bad': 'X"' } }))
    expect(withCats.itemCats).toEqual({ 'The Doctor': 'carduniq' })
  })
})
