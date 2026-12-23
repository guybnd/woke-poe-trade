// A special map never looks quieter than a plain map of its tier (Guy's pick
// A, 2026-12-01, WOKEPOET-859): a corrupted-implicit T16 at a 1c guess sat at
// Normal under a plain T16's Big. PoE 1 only: the PoE 2 filter has its own
// waystone rules and never compiles these.
import { describe, it, expect } from 'vitest'
import { PLAIN_MAP_STEPS, withPlainMapFloor } from '@/web/woke/loot-filter/currency-weights'
import type { CurrencyCompiled } from '@/web/woke/loot-filter/loot-rules'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { FilterBlock, FilterDoc } from '@/web/woke/loot-filter/parse'
import { facts } from '../helpers/filter-guard'

const cond = (key: string, op: string, values: string[]) => ({ key, op, count: null, values })
const rule = (tier: string, visibility: 'Show' | 'Hide' = 'Show'): FilterBlock => ({
  kind: 'block', index: 0, line: 1, visibility, disabled: false, comment: '', type: 'woke->currency', tier,
  conditions: [cond('Class', '==', ['Maps']), cond('CorruptedMods', '>=', ['1'])], actions: [], continue: false, section: '', subsection: '', raw: [], dirty: true, added: true
} as unknown as FilterBlock)
const item: CurrencyItem = { name: 'Corrupted implicit', cls: 'Maps', type: 'maps', tier: null, cat: 'mapcorr', chaos: 1, est: true, full: 1 }
const compiled = (...blocks: FilterBlock[]): CurrencyCompiled => ({ blocks, items: [item], chars: 0 })
const doc = (blocks: FilterBlock[]) => ({ blocks: blocks.map((b, i) => ({ ...b, index: i })), chunks: [] }) as unknown as FilterDoc
const tierOf = (blocks: FilterBlock[], mapTier: number) =>
  matchItem(doc(blocks), facts({ itemClass: 'Maps', baseType: `Map (Tier ${mapTier})`, rarity: 'Rare', mapTier, corruptedMods: 1 })).final?.block.tier

describe('special maps under their tier\'s plain look', () => {
  it('lifts a Normal special to Big from T11 and Decent at T6-10, and leaves lower tiers', () => {
    const out = withPlainMapFloor(compiled(rule('s2')), item, defaultCurrency())
    expect(tierOf(out.blocks, 16)).toBe('s4')
    expect(tierOf(out.blocks, 11)).toBe('s4')
    expect(tierOf(out.blocks, 8)).toBe('s3')
    expect(tierOf(out.blocks, 3)).toBe('s2')
    expect(out.chars).toBeGreaterThan(0)
  })

  it('leaves a special already at or over the plain look, hidden rules and your own step alone', () => {
    const big = compiled(rule('s4'))
    expect(withPlainMapFloor(big, item, defaultCurrency())).toBe(big)
    const hidden = compiled(rule('s0', 'Hide'))
    expect(withPlainMapFloor(hidden, item, defaultCurrency())).toBe(hidden)
    const c = defaultCurrency()
    c.items[item.name] = { step: 2 }
    const own = compiled(rule('s2'))
    expect(withPlainMapFloor(own, item, c)).toBe(own)
  })

  it('drops a quieter twin with the same conditions (it never matched), so the filter stays as small', () => {
    const out = withPlainMapFloor(compiled(rule('s2'), rule('s1')), item, defaultCurrency())
    expect(out.blocks.map(b => b.tier)).toEqual(['s4', 's3', 's2'])
  })

  it('never shows tiers the map slider hides', () => {
    const c = defaultCurrency()
    c.mapFrom = 14
    const out = withPlainMapFloor(compiled(rule('s1')), item, c)
    expect(out.blocks.filter(b => b.tier === 's3')).toEqual([])
    expect(out.blocks.find(b => b.tier === 's4')!.conditions.find(x => x.key === 'MapTier')!.values).toEqual(['14'])
    expect(PLAIN_MAP_STEPS.map(f => f.step)).toEqual([4, 3])
  })
})
