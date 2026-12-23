// Items nobody finds on the ground (crafted2.ts, WOKEPOET-1005): PoE 2's Legacy
// runes and uniques on Runeforged or Runemastered bases get sections of their
// own on the Loot tab, and their price moves never wait on the Prices tab.
// PoE 1 is run alongside: its items still wait as before.
import { describe, it, expect, afterAll } from 'vitest'
import fs from 'fs'
import path from 'path'
import { ALL_CATEGORIES, kindOf } from '@/web/woke/loot-filter/loot-sections'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { scaled } from '@/web/woke/loot-filter/loot-strictness'
import { stacksFor, stepStarts } from '@/web/woke/loot-filter/loot-steps'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import type { CurrencySettings } from '@/web/woke/loot-filter/currency-settings'
import { HOLD_JUMP, HOLD_MS, holdSteps } from '@/web/woke/loot-filter/step-hold'
import { category2 } from '@/web/woke/loot-filter/own-lists2'
import { CRAFTED_CATS, craftedOnly2 } from '@/web/woke/loot-filter/crafted2'
import { lootGame } from '@/web/woke/loot-filter/loot-game'

afterAll(() => { lootGame.value = 'poe1' })

const T0 = Date.UTC(2026, 11, 15, 10)
const ITEMS = fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/en/items.ndjson'), 'utf8')
  .split('\n').filter(Boolean).map(l => JSON.parse(l) as { name: string, namespace: string, craftable?: { category?: string }, unique?: { base?: string } })

describe('crafted-only PoE 2 items: which they are', () => {
  it('every Legacy rune in the game data goes to its own section, and other augments stay put', () => {
    const legacy = ITEMS.filter(i => i.namespace === 'ITEM' && i.craftable?.category === 'SoulCore' && /^Legacy of /.test(i.name))
    expect(legacy.length).toBeGreaterThan(60)
    for (const it of legacy) expect(category2('SoulCore', it.name)).toBe('legacy2')
    expect(category2('SoulCore', 'Ire of Aldur')).toBe('augments2')
    expect(category2('SoulCore', "Uhtred's Sidereus")).toBe('augments2')
    expect(category2('SoulCore', 'Greater Rune of Leadership')).toBe('runes2')
    expect(category2('SoulCore', 'Soul Core of Tacati')).toBe('cores2')
  })

  it('knows Runeforged and Runemastered bases, and leaves plain ones alone', () => {
    const crafted = ITEMS.filter(i => i.namespace === 'UNIQUE' && /^Rune(forged|mastered) /.test(i.unique?.base ?? ''))
    expect(crafted.length).toBeGreaterThan(200)
    expect(craftedOnly2('Runeforged Fur Plate')).toBe(true)
    expect(craftedOnly2('Runemastered Grand Cuisses')).toBe(true)
    expect(craftedOnly2('Fur Plate')).toBe(false)
    expect(craftedOnly2('Runefather\'s Grasping Mail')).toBe(false)
    expect(craftedOnly2('Ire of Aldur')).toBe(false)
  })

  it('their sections are real Loot sections, on the currency and uniques pages', () => {
    const at = (id: string) => ALL_CATEGORIES.find(c => c.id === id)
    expect(at('legacy2')?.name).toMatch(/crafted/)
    expect(at('uniqcraft2')?.name).toMatch(/crafted/)
    expect(kindOf('legacy2')).toBe('currency')
    expect(kindOf('uniqcraft2')).toBe('uniques')
  })
})

// A price that would move an item to another step: plain items wait on the
// Prices tab (review on) or hold a day (review off); crafted ones never do.
describe('crafted-only PoE 2 items never wait on the Prices tab', () => {
  const ITEM: Record<string, (chaos: number) => CurrencyItem> = {
    poe1Card: chaos => ({ name: 'The Apothecary', cls: 'Divination Cards', type: 'divination', tier: null, cat: 'cards', chaos, est: false, full: 1 }),
    poe2Rune: chaos => ({ name: 'Greater Rune of Leadership', cls: 'Augment', type: 'p2->runes2', tier: null, cat: 'runes2', chaos, est: false, full: 1 }),
    poe2Legacy: chaos => ({ name: 'Legacy of Ashrend', cls: 'Augment', type: 'p2->legacy2', tier: null, cat: 'legacy2', chaos, est: false, full: 1 }),
    poe2Runeforged: chaos => ({ name: 'Runeforged Fur Plate', cls: 'Unique', type: 'uniques', tier: 't2', cat: 'uniqcraft2', chaos, est: false, full: 1 })
  }
  const run = (game: 'poe1' | 'poe2', make: (chaos: number) => CurrencyItem, review: boolean | 'drops') => {
    lootGame.value = game
    const cfg: CurrencySettings = scaled({ ...defaultCurrency(), on: true }, null)
    const line = stepStarts(cfg, make(1).cat)[2]
    const first = holdSteps([make(line * 1.2)], cfg, stacksFor, null, 'League', T0, review)
    // Halves to under the line an hour later: not a day, not 3x.
    const later = holdSteps([make(line * 0.6)], cfg, stacksFor, first.next, 'League', T0 + 3_600_000, review)
    // And a 6x rise two days on.
    const jump = holdSteps([make(line * 1.2 * HOLD_JUMP * 2)], cfg, stacksFor, first.next, 'League', T0 + 2 * HOLD_MS, review)
    return { line, later, jump }
  }

  for (const review of [true, 'drops', false] as const) {
    it(`review ${String(review)}: the PoE 1 card and the PoE 2 rune wait, the Legacy rune and Runeforged base don't`, () => {
      for (const [game, key] of [['poe1', 'poe1Card'], ['poe2', 'poe2Rune']] as const) {
        const { later } = run(game, ITEM[key], review)
        expect(later.items[0].held, key).toBeTruthy()
      }
      for (const key of ['poe2Legacy', 'poe2Runeforged'] as const) {
        const { line, later, jump } = run('poe2', ITEM[key], review)
        expect(later.items[0].held, key).toBeUndefined()
        expect(later.items[0].chaos, key).toBeCloseTo(line * 0.6)
        expect(later.review, key).toEqual([])
        expect(jump.review, key).toEqual([])
        expect(Object.keys(later.next.p), key).toEqual([])
      }
    })
  }

  it('the crafted sections are PoE 2 ids only', () => {
    for (const id of CRAFTED_CATS) expect(id).toMatch(/2$/)
  })
})
