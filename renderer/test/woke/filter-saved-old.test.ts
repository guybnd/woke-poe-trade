// Loot settings saved by older versions come back exactly as they did, in both
// games: what they normalise to at startup, and what the store's one-time
// moves (slotFollows, divReset) make of them.
import { afterEach, describe, expect, it } from 'vitest'
import { defaultCurrency, normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import type { CurrencySettings } from '@/web/woke/loot-filter/currency-settings'
import { divReset, slotFollows } from '@/web/woke/loot-filter/currency-migrate'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import type { LootGame } from '@/web/woke/loot-filter/loot-game'
import { defaultPresets, normalizePresets } from '@/web/woke/loot-filter/presets'

afterEach(() => { lootGame.value = 'poe1' })
const load = (old: unknown): CurrencySettings => normalizeCurrency(JSON.parse(JSON.stringify(old)) as Partial<CurrencySettings>)

// Before sections had a Price bias (`nudge`), steps off a page each (`off`)
// and prices a slot (`slotV`).
const FIRST = { on: true, line: 0.5, from: [1.2, 3.3, 12, 70], nudge: { orbs: 1, essences: -2, oils: 9 }, off: [2, 7], items: { 'Chaos Orb': { price: 3 }, 'Divine Orb': { step: 4, price: 180 } } }
const FIRST_NOW = { on: true, line: 0.5, from: [1.2, 3.3, 12, 70], bias: { orbs: 80, essences: 156 }, offBy: { all: [2] }, items: FIRST.items, slotV: 0, rulers: {} }
// `off` had moved to the Currency page, sections had rulers, still no slots.
const PAGES = { on: true, line: 0.2, from: [1, 3, 10, 60], offBy: { currency: [1], orbs2: [2, 3] }, rulers: { currency: [0.3, 1, 4, 20, 90], orbs2: [1, 2, 3, 4, 5], bad: [5, 4, 3, 2, 1] }, mult: 1.6, sizeCut: 'on', slotV: 0 }

describe.each(['poe1', 'poe2'] as LootGame[])('%s: Loot settings from older versions', game => {
  const def = (): CurrencySettings => { lootGame.value = game; return defaultCurrency() }

  it('nothing saved is the defaults', () => {
    const d = def()
    // Rulers are only ever the saved ones: PoE 2's built-in currency ruler comes
    // with the defaults, not with an empty save.
    expect(normalizeCurrency(undefined)).toEqual({ ...d, rulers: {} })
    expect(load({})).toEqual({ ...d, rulers: {} })
    expect(load(d)).toEqual(d)
  })

  it('an item set to By price estimate stays so over a restart', () => {
    const d = def()
    const items = { 'Chaos Orb': { priced: true as const }, 'Regal Orb': { priced: true as const, price: 3 } }
    expect(load({ ...d, items }).items).toEqual(items)
    expect(load({ ...d, items: { 'Chaos Orb': { priced: 'yes' } } }).items).toEqual({})
  })

  it('notches become a bias, the one Off list is every page\'s', () => {
    const d = def()
    expect(load(FIRST)).toEqual({ ...d, ...FIRST_NOW })
  })

  it('a page\'s own Off list from before All goes to every page; rulers must rise', () => {
    const d = def()
    expect(load(PAGES)).toEqual({ ...d, on: true, line: 0.2, from: [1, 3, 10, 60], offBy: { all: [1], orbs2: [2, 3] }, rulers: { currency: PAGES.rulers.currency, orbs2: [1, 2, 3, 4, 5] }, mult: 1.6, sizeCut: 'on', slotV: 0 })
  })

  it('built-in prices saved before slots count as on them', () => {
    const d = def()
    expect(load({ on: true, line: d.line, from: d.from }).slotV).toBe(1)
    expect(load({ on: true, line: d.line * 2, from: d.from }).slotV).toBe(0)
  })

  it('values out of range or of the wrong kind fall back one by one', () => {
    const d = def()
    expect(load({ line: 'x', from: [5, 'x', 2, 900], bias: { orbs: 100, oils: 1e9, 'Not an id': 120 }, items: { 'A"b': { step: 1 }, 'Chaos Orb': { step: 9, supply: 0, mult: -1 }, Gold: null }, steps: { 1: { fontSize: 30 }, 9: { fontSize: 30 } }, cats: { orbs: { text: [1, 2, 3, 255] }, orbs2: { fontSize: 33 } }, gold: [5, 4, 3, 2, 1], mapFrom: 40, mult: 'x', faint: { on: 1, until: 0 }, notAvg: ['Mageblood', 3, 'Mageblood'], palette: 'classic', goldSound: true, tuning: 'standard', slotV: 1 }))
      .toEqual({ ...d, rulers: {}, from: [5, 5, 5, 900], steps: { 1: { fontSize: 30 } }, cats: { orbs: { text: [1, 2, 3, 255] }, orbs2: { fontSize: 33 } }, notAvg: ['Mageblood'] })
  })

  it('everything a player can set comes back as saved, twice over', () => {
    const d = def()
    const mine: Partial<CurrencySettings> = { on: true, bias: { orbs: 150, orbs2: 60 }, items: { 'Chaos Orb': { step: 3, look: { fontSize: 40 } }, 'Orb of Alchemy': { supply: 5 }, 'Regal Orb': { min: 2, mult: 1.5 } }, catMode: { gemexc: 'off', orbs2: 'always' }, mapNormal: 'auto', bossIn: ['Astramentis'], exceptional: { q21: 9 }, chaseLook: 'B1', mapLook: 'dark', palette: 'vivid', goldSound: false, goldSmall: true, startOff: 'Mirage', tuning: 'woke', review: 'drops', divV: 2 }
    const once = load({ ...d, ...mine })
    expect(once).toEqual({ ...d, ...mine })
    expect(JSON.stringify(load(once))).toBe(JSON.stringify(once))
  })

  it('presets from before a preset existed get its default', () => {
    def()
    const d = defaultPresets()
    const { weights, ...now } = normalizePresets({ quiet: { on: true, keepTiers: 1 }, currency: FIRST } as never)
    const { weights: _w, ...rest } = d
    expect(now).toEqual({ ...rest, quiet: { on: true, keepTiers: 2 }, currency: { ...d.currency, ...FIRST_NOW } })
    expect(weights).toEqual(normalizePresets(undefined).weights)
  })
})

describe('the store\'s one-time moves', () => {
  const moved = (game: LootGame, old: unknown, strictness: string | null): Partial<CurrencySettings> => {
    lootGame.value = game
    const c = load(old)
    slotFollows(c, strictness)
    const { line, from, rulers, slotV } = c
    slotFollows(c, '6-UBER-PLUS-STRICT')
    // Once: a second move changes nothing.
    expect({ line: c.line, from: c.from, rulers: c.rulers, slotV: c.slotV }).toEqual({ line, from, rulers, slotV })
    return { line, from, rulers, slotV }
  }
  it('PoE 1: prices that moved with Strictness start where they did', () => {
    expect(moved('poe1', FIRST, '2-SEMI-STRICT')).toEqual({ line: 0.5, from: [1.2, 3.3, 12, 70], rulers: {}, slotV: 1 })
    expect(moved('poe1', FIRST, '4-VERY-STRICT')).toMatchInlineSnapshot(`
      {
        "from": [
          1.86,
          5.12,
          18.6,
          109,
        ],
        "line": 0.172,
        "rulers": {},
        "slotV": 1,
      }
    `)
    expect(moved('poe1', PAGES, '0-SOFT')).toMatchInlineSnapshot(`
      {
        "from": [
          1,
          3,
          10,
          60,
        ],
        "line": 0.2,
        "rulers": {
          "currency": [
            0.107,
            1.6,
            6.4,
            32,
            144,
          ],
          "orbs2": [
            0.356,
            3.2,
            4.8,
            6.4,
            8,
          ],
        },
        "slotV": 1,
      }
    `)
  })
  it('PoE 2: the same', () => {
    expect(moved('poe2', FIRST, '2-SEMI-STRICT')).toEqual({ line: 0.5, from: [1.2, 3.3, 12, 70], rulers: {}, slotV: 1 })
    expect(moved('poe2', FIRST, '4-VERY-STRICT')).toMatchInlineSnapshot(`
      {
        "from": [
          1.86,
          5.12,
          18.6,
          109,
        ],
        "line": 0.0775,
        "rulers": {},
        "slotV": 1,
      }
    `)
    expect(moved('poe2', PAGES, '0-SOFT')).toMatchInlineSnapshot(`
      {
        "from": [
          1.6,
          4.8,
          16,
          96,
        ],
        "line": 0.032,
        "rulers": {
          "currency": [
            0.048,
            1.6,
            6.4,
            32,
            144,
          ],
          "orbs2": [
            0.16,
            3.2,
            4.8,
            6.4,
            8,
          ],
        },
        "slotV": 1,
      }
    `)
  })
  it('PoE 2: prices saved in exalts go back to the built-in ones, once; the rest stays', () => {
    lootGame.value = 'poe2'
    const d = defaultCurrency()
    const c = load({ ...FIRST, divV: 1, palette: 'vivid' })
    divReset(c)
    const want = { ...d, on: true, bias: FIRST_NOW.bias, offBy: { all: [2] }, items: { 'Divine Orb': { step: 4 } }, palette: 'vivid', divV: 2 }
    expect(c).toEqual(want)
    c.line = 7
    divReset(c)
    expect(c.line).toBe(7)
  })
})
