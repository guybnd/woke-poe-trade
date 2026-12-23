// The Loot settings' writers (currency-edit.ts), one by one, with each game's
// own sections and items: what's stored, and what leaves no entry.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { patchSectionLook, setBias, setItemEdit, setItemField, setItemsMode, setItemStep, setMapNormal, setRuler, setSectionMode, setStepLook, setStepsOff, toggleCollect, withKey } from '@/web/woke/loot-filter/currency-edit'
import { ALL_CATEGORIES, sectionMode } from '@/web/woke/loot-filter/loot-sections'
import { defaultCurrency, normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import type { CurrencySettings } from '@/web/woke/loot-filter/currency-settings'
import { lootGame } from '@/web/woke/loot-filter/loot-game'

describe('withKey', () => {
  it('gives a new map with the key set, or without it; the old one stays as it was', () => {
    const map = { a: 1, b: 2 }
    expect(withKey(map, 'a', 3)).toEqual({ a: 3, b: 2 })
    expect(withKey(map, 'a', null)).toEqual({ b: 2 })
    expect(withKey(map, 'c', null)).toEqual(map)
    expect(withKey(map, 'c', null)).not.toBe(map)
    expect(withKey(undefined, 'a', 0)).toEqual({ a: 0 })
    expect(map).toEqual({ a: 1, b: 2 })
  })
})

describe.each([
  { game: 'poe1' as const, auto: 'fossils', always: 'gemawk', a: 'Faceted Fossil', b: 'Jagged Fossil' },
  { game: 'poe2' as const, auto: 'runes2', always: 'tablets2', a: 'Greater Iron Rune', b: 'Iron Rune' }
])('the Loot settings\' writers, $game', ({ game, auto, always, a, b }) => {
  beforeAll(() => { lootGame.value = game })
  afterAll(() => { lootGame.value = 'poe1' })
  // Each writer puts a new map in place, so what reads the settings sees it.
  function writes (c: CurrencySettings, field: 'catMode' | 'bias' | 'offBy' | 'rulers' | 'steps' | 'cats' | 'items', run: () => void) {
    const was = c[field]
    const copy = JSON.stringify(was)
    run()
    expect(c[field]).not.toBe(was)
    expect(JSON.stringify(was)).toBe(copy)
    return c[field]
  }

  it('uses real sections: one By price by default, one Always', () => {
    for (const id of [auto, always]) expect(ALL_CATEGORIES.some(x => x.id === id), id).toBe(true)
    expect([auto, always].map(id => sectionMode({ catMode: {} }, id))).toEqual(['auto', 'always'])
  })

  it('setSectionMode', () => {
    const c = defaultCurrency()
    expect(writes(c, 'catMode', () => { setSectionMode(c, always, 'auto') })).toEqual({ [always]: 'auto' })
    expect(writes(c, 'catMode', () => { setSectionMode(c, auto, 'off') })).toEqual({ [always]: 'auto', [auto]: 'off' })
    expect(writes(c, 'catMode', () => { setSectionMode(c, always, 'always') })).toEqual({ [auto]: 'off' })
    expect(writes(c, 'catMode', () => { setSectionMode(c, auto, 'auto') })).toEqual({})
  })

  it('setBias', () => {
    const c = defaultCurrency()
    expect(writes(c, 'bias', () => { setBias(c, auto, 60) })).toEqual({ [auto]: 60 })
    expect(writes(c, 'bias', () => { setBias(c, auto, 100) })).toEqual({})
  })

  it('setStepsOff keeps an empty list, setRuler', () => {
    const c = defaultCurrency()
    expect(writes(c, 'offBy', () => { setStepsOff(c, auto, []) })).toEqual({ all: [], [auto]: [] })
    expect(writes(c, 'offBy', () => { setStepsOff(c, auto, null) })).toEqual({ all: [] })
    const own = { ...c.rulers }
    expect(writes(c, 'rulers', () => { setRuler(c, auto, [1, 2, 3, 4, 5]) })).toEqual({ ...own, [auto]: [1, 2, 3, 4, 5] })
    expect(writes(c, 'rulers', () => { setRuler(c, auto, null) })).toEqual(own)
  })

  it('setStepLook replaces, patchSectionLook adds', () => {
    const c = defaultCurrency()
    setStepLook(c, 2, { fontSize: 40 })
    expect(writes(c, 'steps', () => { setStepLook(c, 2, { sound: null }) })).toEqual({ 2: { sound: null } })
    expect(writes(c, 'steps', () => { setStepLook(c, 2, {}) })).toEqual({})
    patchSectionLook(c, auto, { fontSize: 40 })
    expect(writes(c, 'cats', () => { patchSectionLook(c, auto, { sound: null }) })).toEqual({ [auto]: { fontSize: 40, sound: null } })
    expect(writes(c, 'cats', () => { patchSectionLook(c, auto, null) })).toEqual({})
  })

  it('setItemEdit, setItemField and setItemStep leave no empty edit', () => {
    const c = defaultCurrency()
    expect(writes(c, 'items', () => { setItemEdit(c, a, { price: 5, step: 0 }) })).toEqual({ [a]: { price: 5, step: 0 } })
    expect(writes(c, 'items', () => { setItemStep(c, a, null) })).toEqual({ [a]: { price: 5 } })
    expect(writes(c, 'items', () => { setItemStep(c, b, 0) })).toEqual({ [a]: { price: 5 }, [b]: { step: 0 } })
    expect(writes(c, 'items', () => { setItemField(c, a, 'price', null) })).toEqual({ [b]: { step: 0 } })
    expect(writes(c, 'items', () => { setItemEdit(c, b, {}) })).toEqual({})
    setItemEdit(c, a, { min: 2 })
    expect(writes(c, 'items', () => { setItemEdit(c, a, null) })).toEqual({})
  })

  it('toggleCollect', () => {
    const c = defaultCurrency()
    c.items = { [a]: { mult: 1.5 } }
    expect(writes(c, 'items', () => { toggleCollect(c, a); toggleCollect(c, b) })).toEqual({ [a]: { mult: 1.5, min: 2 }, [b]: { min: 2 } })
    expect(writes(c, 'items', () => { toggleCollect(c, a); toggleCollect(c, b) })).toEqual({ [a]: { mult: 1.5 } })
  })

  it('setItemsMode keeps the others\' edits and a stack floor above 1', () => {
    const c = defaultCurrency()
    c.items = { 'Chaos Orb': { step: 2 }, [a]: { supply: 1 }, [b]: { supply: 5 } }
    expect(writes(c, 'items', () => { setItemsMode(c, [a, b], 'off') })).toEqual({ 'Chaos Orb': { step: 2 }, [a]: { step: 0 }, [b]: { supply: 5, step: 0 } })
    expect(writes(c, 'items', () => { setItemsMode(c, [a, b], 'auto') })).toEqual({ 'Chaos Orb': { step: 2 }, [b]: { supply: 5 } })
    expect(writes(c, 'items', () => { setItemsMode(c, [a], 'always') })).toEqual({ 'Chaos Orb': { step: 2 }, [a]: { supply: 1 }, [b]: { supply: 5 } })
  })

  it('setItemsMode: Always show and Always hide replace By price estimate, By price estimate leaves it', () => {
    const c = defaultCurrency()
    c.items = { [a]: { priced: true, mult: 1.5 }, [b]: { priced: true } }
    setItemsMode(c, [a], 'auto')
    expect(c.items[a]).toEqual({ priced: true, mult: 1.5 })
    setItemsMode(c, [a], 'always')
    expect(c.items[a]).toEqual({ mult: 1.5, supply: 1 })
    setItemsMode(c, [b], 'off')
    expect(c.items[b]).toEqual({ step: 0 })
  })

  it('By price estimate on an item is still there after a restart', () => {
    const c = defaultCurrency()
    c.items = { [a]: { priced: true }, [b]: { priced: true, min: 2 } }
    const back = normalizeCurrency(JSON.parse(JSON.stringify(c)))
    expect(back.items).toEqual(c.items)
    expect(normalizeCurrency({ ...c, items: { [a]: { priced: 'yes' } } } as never).items).toEqual({})
    // An old save with Always show on top of it: still Always show alone.
    expect(normalizeCurrency({ ...c, items: { [a]: { priced: true, supply: 1 } } }).items).toEqual({ [a]: { supply: 1 } })
  })

  it('setMapNormal: From tier, or a word it doesn\'t know, leaves nothing', () => {
    const c = defaultCurrency()
    setMapNormal(c, 'off')
    expect(c.mapNormal).toBe('off')
    setMapNormal(c, 'tier')
    expect('mapNormal' in c).toBe(false)
  })
})
