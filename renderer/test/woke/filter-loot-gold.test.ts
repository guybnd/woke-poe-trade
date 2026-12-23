// Gold on the Loot tab (Guy 2026-11-28): its own page, one row, its piles
// stepped by size on its own ruler; its rules only ever name Gold.
import { describe, it, expect } from 'vitest'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { CURRENCY_TYPE, defaultCurrency, normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import { GOLD_SOUND, currencyFullLook } from '@/web/woke/loot-filter/loot-looks'
import { applyCurrency } from '@/web/woke/loot-filter/currency-weights'
import { currencyItems } from '@/web/woke/loot-filter/priced-rows'
import { kindOf } from '@/web/woke/loot-filter/loot-sections'
import type { PriceLookup } from '@/web/woke/loot-filter/economy'
import { neverSink } from '../helpers/neversink'

const SEMI = neverSink('2-SEMI-STRICT')
const lookup: PriceLookup = (_g, base) => base === 'Divine Orb' ? { chaos: 160, thin: false } : base === 'Chaos Orb' ? { chaos: 1, thin: false } : null
const gold = (n: number): ItemFacts => ({ name: 'Gold', baseType: 'Gold', stackSize: n, areaLevel: 83, influences: [], explicitModNames: [] } as ItemFacts)

describe('gold on the Loot tab', () => {
  it('has one row on its own page', () => {
    const items = currencyItems(parseFilter(SEMI), lookup).filter(i => i.cat === 'gold')
    expect(items.map(i => i.name)).toEqual(['Gold'])
    expect(kindOf('gold')).toBe('gold')
  })

  it('steps a pile by its size on the gold ruler', () => {
    const cfg = { ...defaultCurrency(), on: true, gold: [200, 500, 3000, 10000, 50000] }
    const doc = parseFilter(SEMI)
    applyCurrency(doc, cfg, lookup)
    const hit = (n: number) => matchItem(doc, gold(n))
    const step = (n: number) => Number(hit(n).final?.block.tier?.slice(1))
    expect(hit(5000).final?.block.type).toBe(CURRENCY_TYPE)
    expect([step(300), step(600), step(5000), step(20000), step(60000)]).toEqual([1, 2, 3, 4, 5])
    expect(hit(50).visibility).toBe('Hide')
    expect(validateFilter(parseFilter(serializeFilter(doc))).map(p => p.message)).toEqual([])
    // Its rules never name anything but Gold.
    for (const b of doc.blocks.filter(x => x.type === CURRENCY_TYPE && x.conditions.some(k => k.key === 'BaseType' && k.values.includes('Gold')))) {
      expect(b.conditions.find(k => k.key === 'BaseType')?.values).toEqual(['Gold'])
    }
  })

  it('shows every pile by default, and hides it all when set Off', () => {
    const cfg = { ...defaultCurrency(), on: true }
    const doc = parseFilter(SEMI)
    applyCurrency(doc, cfg, lookup)
    expect(matchItem(doc, gold(20)).visibility).toBe('Show')
    const off = parseFilter(SEMI)
    applyCurrency(off, { ...cfg, items: { Gold: { step: 0 } } }, lookup)
    expect(matchItem(off, gold(4000)).visibility).toBe('Hide')
  })

  it('hides the piles of a gold step turned off (Guy 2026-11-30)', () => {
    const cfg = { ...defaultCurrency(), on: true, gold: [200, 500, 3000, 10000, 50000] }
    const doc = parseFilter(SEMI)
    applyCurrency(doc, { ...cfg, offBy: { all: [], gold: [1] } }, lookup)
    expect(matchItem(doc, gold(300)).visibility).toBe('Hide')
    expect(matchItem(doc, gold(600)).visibility).toBe('Show')
  })

  it('keeps a saved ruler only when it climbs', () => {
    expect(normalizeCurrency({ gold: [1, 400, 300, 9000, 9001] }).gold).toEqual(defaultCurrency().gold)
    expect(normalizeCurrency({ gold: [5, 400, 3000, 9000, 9001] }).gold).toEqual([5, 400, 3000, 9000, 9001])
  })

  // Guy 2026-11-30 (picks C, 14, G1, T2): no edge, a see-through gold glass,
  // gold text; only Big and Tink sound, with a sound no drop step uses.
  it('looks like gold glass and keeps its own sound', () => {
    const cfg = { ...defaultCurrency(), on: true }
    for (const step of [1, 2, 3, 4, 5] as const) {
      const look = currencyFullLook(step, 'gold', cfg)
      expect(look.border ?? null).toBeNull()
      expect(look.background?.[3]).toBeLessThan(255)
      const [r, g, b] = look.text!
      expect(r >= g && g > b).toBe(true)
    }
    expect([1, 2, 3, 4, 5].map(s => currencyFullLook(s as 1, 'gold', cfg).sound?.id ?? null)).toEqual([null, null, null, GOLD_SOUND, GOLD_SOUND])
    expect(currencyFullLook(5, 'gold', cfg).effect?.color).toBe('Orange')
    expect(currencyFullLook(5, 'gold', cfg).icon).toMatchObject({ color: 'Orange', shape: 'Cross' })
    // A step's sound edit is a drop sound: it never reaches gold.
    expect(currencyFullLook(2, 'gold', { ...cfg, steps: { 2: { sound: { id: '2', volume: 200 } } } }).sound ?? null).toBeNull()
    // The Gold sound switch turns every pile silent.
    const quiet = normalizeCurrency({ ...cfg, goldSound: false })
    expect(quiet.goldSound).toBe(false)
    expect(normalizeCurrency(JSON.parse('{"goldSound":true}')).goldSound).toBeUndefined()
    const doc = parseFilter(SEMI)
    applyCurrency(doc, quiet, lookup)
    for (const n of [600, 20000, 60000]) {
      const acts = matchItem(doc, gold(n)).final!.block.actions.map(a => a.key)
      expect(acts).not.toContain('PlayAlertSound')
      expect(acts).toContain('DisableDropSound')
      expect(acts).not.toContain('SetBorderColor')
    }
    const loud = parseFilter(SEMI)
    applyCurrency(loud, cfg, lookup)
    expect(matchItem(loud, gold(60000)).final!.block.actions.find(a => a.key === 'PlayAlertSound')?.args).toEqual([GOLD_SOUND, '300'])
  })
})
