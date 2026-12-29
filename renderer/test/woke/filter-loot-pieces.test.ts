// The Loot tab's numbers, piece by piece and in both games: which page a
// section is on, what Strictness does to the settings, the step a pile gets,
// the rules a recipe or an exceptional unique writes. (The whole filter:
// filter-drop-corpus, filter-strictness-corpus, loot-rows-*.)
import { afterEach, describe, expect, it } from 'vitest'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import type { CurrencySettings, ItemEdit } from '@/web/woke/loot-filter/currency-settings'
import { ALL_CATEGORIES, kindOf, sectionMode } from '@/web/woke/loot-filter/loot-sections'
import { exceptionalBlocks } from '@/web/woke/loot-filter/exceptional-uniques'
import { pileSteps, stacksFor, stepAtPrice, stepDown, stepOfPile, stepStarts } from '@/web/woke/loot-filter/loot-steps'
import { recipePriceStep, setRecipeStep, recipeStep } from '@/web/woke/loot-filter/loot-recipes'
import { scaled, slotMult } from '@/web/woke/loot-filter/loot-strictness'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import type { LootGame } from '@/web/woke/loot-filter/loot-game'

afterEach(() => { lootGame.value = 'poe1' })
const GAMES: LootGame[] = ['poe1', 'poe2']
const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const settings = (game: LootGame, over: Partial<CurrencySettings> = {}): CurrencySettings => {
  lootGame.value = game
  return { ...defaultCurrency(), on: true, ...over }
}
const row = (over: Partial<CurrencyItem> = {}): CurrencyItem =>
  ({ name: 'Orb of Test', cls: 'Stackable Currency', type: 'currency', tier: null, cat: 'orbs', chaos: 1, est: false, full: 20, ...over })

describe('sections', () => {
  it('every section is on one page, with its own default mode', () => {
    const pages: Record<string, string[]> = {}
    for (const c of ALL_CATEGORIES) (pages[kindOf(c.id)] ??= []).push(c.id)
    expect(Object.fromEntries(Object.entries(pages).map(([k, v]) => [k, v.length]))).toMatchInlineSnapshot(`
      {
        "cards": 6,
        "currency": 37,
        "flasks": 1,
        "fragments": 10,
        "gems": 10,
        "gold": 1,
        "jewels": 4,
        "league": 14,
        "maps": 9,
        "special": 7,
        "uniques": 12,
      }
    `)
    expect(kindOf('no such section')).toBe('currency')
    const modes = ALL_CATEGORIES.map(c => [c.id, sectionMode({ catMode: {} }, c.id)]).filter(([, m]) => m !== 'auto')
    expect(Object.fromEntries(modes)).toMatchInlineSnapshot(`
      {
        "gemawk": "always",
        "gemexc": "always",
        "gemlineage2": "always",
        "gemskill2": "always",
        "gemspirit2": "always",
        "gemsup2": "always",
        "gemtrans": "always",
        "jewabyss": "always",
        "jewels2": "always",
        "jewplain": "always",
        "lgchron": "always",
        "lgcorpse": "always",
        "lgexped": "always",
        "lgkeys": "always",
        "lgmerc": "always",
        "lgult": "always",
        "lgviscera": "always",
        "logbook2": "always",
        "mapuniq": "always",
        "relics2": "always",
        "sgclass": "always",
        "sgidol": "always",
        "sginfl": "always",
        "sgmods": "always",
        "sgshroud": "always",
        "sgvar": "always",
        "sgveil": "always",
        "tablets2": "always",
        "uniqboss": "always",
        "uniqchase": "always",
        "uniqrep": "always",
        "uniqtablet2": "always",
        "uniqvar": "always",
      }
    `)
    expect(sectionMode({ catMode: { uniqchase: 'off' } }, 'uniqchase')).toBe('off')
  })

  it('a step turned off on a page reaches the sections under it', () => {
    expect(stepDown({ all: [], gemexc: [2], orbs: [3] }, 'gems', 1, true)).toEqual({ all: [], gems: [1], gemexc: [1, 2], orbs: [3] })
    expect(stepDown({ all: [1], gems: [1, 2] }, 'gems', 2, false)).toEqual({ all: [1] })
  })
})

describe.each(GAMES)('%s: Strictness', game => {
  it('lifts Small and leaves the louder steps, level by level', () => {
    const c = settings(game, { rulers: { currency: [0.1, 0.25, 1, 2.5, 10], uniques: [1, 2, 3, 4, 5] } })
    const at = LEVELS.map(l => { const s = scaled(c, l); return [s.level, slotMult(s.level!), s.line, s.estLine, s.from, s.rulers.currency, s.rulers.uniques, s.gold[0]] })
    expect(JSON.stringify(at, (_k, v: unknown) => typeof v === 'number' ? Number(v.toPrecision(6)) : v).split('],[').join('],\n[')).toMatchSnapshot()
  })

  it('settings from before slots move as a whole', () => {
    const c = settings(game, { slotV: 0, line: 0.4, from: [1, 2, 4, 8], rulers: { gems: [1, 2, 3, 4, 5] } })
    expect(scaled(c, '2-SEMI-STRICT')).toBe(c)
    expect(scaled(c, '4-VERY-STRICT')).toMatchObject({ line: 0.4 * 1.55, from: [1.55, 3.1, 6.2, 12.4], sizeOn: true })
    expect(scaled(c, '0-SOFT').soft).toBe(true)
  })

  it('league start holds it at its cap', () => {
    const c = settings(game, { start: 1 })
    expect(scaled(c, '6-UBER-PLUS-STRICT').level).toBe(1)
    expect(scaled(c, '0-SOFT').level).toBe(0)
  })
})

describe.each(GAMES)('%s: steps', game => {
  const EDITS: Record<string, ItemEdit> = { plain: {}, step: { step: 4 }, off: { step: 0 }, supply: { supply: 5 }, collecting: { min: 3 } }
  it('a pile gets its step by what it is worth, whatever you set on it', () => {
    const items = Object.fromEntries(Object.entries(EDITS).map(([k, e]) => [k, e]))
    const c = scaled(settings(game, { items, keep: -1 }), '3-STRICT')
    const out = Object.keys(EDITS).map(name => `${name}: ${[0.004, 0.05, 1, 15, 200].map(chaos => stacksFor(row({ name, chaos }), c).map(x => x ?? '-').join('/')).join('  ')}`)
    expect(out).toMatchSnapshot()
  })

  it('big, guessed and unpriced items', () => {
    const c = scaled(settings(game), '5-UBER-STRICT')
    const at = (over: Partial<CurrencyItem>) => stacksFor(row({ type: 'uniques', cls: 'unique', cat: 'uniqplain', full: 1, ...over }), c).map(x => x ?? '-').join('/')
    expect({
      small: at({ chaos: 3, size: '1x1' }),
      big: at({ chaos: 3, size: '2x4' }),
      bigByTop: at({ chaos: 3, size: '2x4', uniques: [{ name: 'A', chaos: 90, counted: true }, { name: 'B', chaos: 900, counted: false }] as never }),
      guess: at({ chaos: 0.01, est: true }),
      none: at({ chaos: 0.01, est: true, none: true, free: true })
    }).toMatchSnapshot()
  })

  it('a section goes by its own ruler, else its page\'s, else All loot\'s with its bias', () => {
    const c = settings(game, { line: 1, from: [2, 4, 8, 16], bias: { gemexc: 200, orbs: 50 }, rulers: { currency: [3, 2, 9, 9, 9] } })
    expect(stepStarts(c)).toEqual([1, 2, 4, 8, 16])
    expect(stepStarts(c, 'gemexc')).toEqual([0.5, 1, 2, 4, 8])
    expect(stepStarts(c, 'orbs')).toEqual([3, 3, 9, 9, 9])
    expect([0.4, 0.5, 3, 100].map(v => stepAtPrice(c, 'gemexc', v))).toEqual([0, 1, 3, 5])
  })

  it('piles, loudest first; a step turned off hides', () => {
    expect(pileSteps([1, 1, 5, null, null], [3])).toEqual([[3, 5, true], [2, 1, false]])
    expect([1, 4, 5].map(n => stepOfPile([1, 1, 5, null, null], n, [3]))).toEqual([2, 2, 0])
  })
})

describe('recipes and exceptional uniques', () => {
  it('a recipe goes by the vendor\'s price up to Big, or the step you picked', () => {
    const c = settings('poe1')
    expect([0.1, 0.5, 2, 5, 20, 500].map(v => recipePriceStep(c, 'six', v))).toEqual([0, 1, 2, 3, 4, 4])
    setRecipeStep(c, 'rgb', 3)
    expect(recipeStep(c, 'rgb')).toBe(3)
    setRecipeStep(c, 'rgb', null)
    expect([recipeStep(c, 'rgb'), recipeStep(c, 'link6'), c.catMode]).toEqual([0, 4, {}])
  })
  it('PoE 2: each kind by its multiplied price', () => {
    const c = scaled(settings('poe2', { exceptional: { q21: 40 } }), '6-UBER-PLUS-STRICT')
    const u = (name: string, chaos: number) => row({ name, chaos, type: 'uniques', cls: 'unique', cat: 'uniqplain', full: 1 })
    expect(exceptionalBlocks(c, [u('Cheap Ring', 0.001), u('Dear Ring', 2), u('Dearer Ring', 2.1)]).map(b => `${b.visibility} ${b.tier} ${b.comment.replace(/^.*exceptional unique, /, '')} ${b.conditions.map(x => `${x.key}${x.op}${x.values.join(',')}`).join(' ')}`)).toMatchSnapshot()
  })
})
