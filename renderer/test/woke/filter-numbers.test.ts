// The numbers a rule checks (cluster passives, item level...), read and set.
import { describe, it, expect } from 'vitest'
import { boundOf, setNumber } from '@/web/woke/loot-filter/numbers'
import { addEdit, applyEdits, describeEdit, isValidEdit, blocksOf } from '@/web/woke/loot-filter/edits'
import type { FilterEdit } from '@/web/woke/loot-filter/edits'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import type { FilterCondition } from '@/web/woke/loot-filter/parse'
import { neverSink } from '../helpers/neversink'

const words = (conds: FilterCondition[]) => conds.map(c => `${c.key} ${c.op} ${c.values.join(' ')}`)
const block = (lines: string[]) => parseFilter(['Show', ...lines.map(l => `\t${l}`)].join('\n')).blocks[0]

describe('reading numbers', () => {
  it('reads bounds, folding > and < in', () => {
    const b = block(['ItemLevel > 83', 'EnchantmentPassiveNum <= 8', 'MapTier 12', 'Rarity Rare'])
    expect(b.conditions.map(boundOf)).toEqual(['min', 'max', 'exact', null])
  })

  it('skips lists, != and keys it does not edit', () => {
    expect(boundOf(block(['MapTier == 1 16']).conditions[0])).toBeNull()
    expect(boundOf(block(['ItemLevel != 84']).conditions[0])).toBeNull()
    expect(boundOf(block(['StackSize >= 5']).conditions[0])).toBeNull()
  })
})

describe('setting numbers', () => {
  it('replaces a bound in place', () => {
    const b = block(['ItemLevel >= 84', 'Rarity Rare'])
    const out = setNumber(b.conditions, 'ItemLevel', 'min', 75)
    expect(words(out)).toEqual(['ItemLevel >= 75', 'Rarity  Rare'])
  })

  it('adds a bound the rule did not have, and takes one off', () => {
    const b = block(['Rarity Rare'])
    expect(words(setNumber(b.conditions, 'ItemLevel', 'min', 84))).toEqual(['Rarity  Rare', 'ItemLevel >= 84'])
    expect(words(setNumber(block(['ItemLevel >= 84']).conditions, 'ItemLevel', 'min', null))).toEqual([])
  })

  it('drops a range when an exact value goes in, and the other way round', () => {
    const range = block(['ItemLevel >= 75', 'ItemLevel <= 83']).conditions
    expect(words(setNumber(range, 'ItemLevel', 'exact', 80))).toEqual(['ItemLevel == 80'])
    const exact = block(['EnchantmentPassiveNum 12']).conditions
    expect(words(setNumber(exact, 'EnchantmentPassiveNum', 'max', 8))).toEqual(['EnchantmentPassiveNum <= 8'])
  })
})

describe('the number edit', () => {
  const edit = (over: Partial<FilterEdit> = {}) => ({ id: 1, kind: 'number', type: 'jewels->cluster', tier: 'highlarge', key: 'EnchantmentPassiveNum', bound: 'max', value: 6, ...over }) as FilterEdit

  it('checks saved edits', () => {
    expect(isValidEdit(edit())).toBe(true)
    expect(isValidEdit(edit({ value: null } as Partial<FilterEdit>))).toBe(true)
    expect(isValidEdit(edit({ value: 40 } as Partial<FilterEdit>))).toBe(false)
    expect(isValidEdit(edit({ key: 'StackSize' } as Partial<FilterEdit>))).toBe(false)
    expect(isValidEdit(edit({ key: 'constructor', value: null } as Partial<FilterEdit>))).toBe(false)
    expect(isValidEdit(edit({ bound: 'less' } as unknown as Partial<FilterEdit>))).toBe(false)
  })

  it('folds two edits of one bound into one', () => {
    const list = addEdit(addEdit([], edit()), edit({ id: 2, value: 5 } as Partial<FilterEdit>))
    expect(list).toHaveLength(1)
    expect((list[0] as { value: number }).value).toBe(5)
    expect(addEdit(list, edit({ id: 3, bound: 'min', value: 2 } as Partial<FilterEdit>))).toHaveLength(2)
  })

  it('changes the cluster rule NeverSink ships', () => {
    const doc = parseFilter(neverSink('1-REGULAR'))
    const [r] = applyEdits(doc, [edit(), edit({ id: 2, tier: 'optimalhighlarge', key: 'ItemLevel', bound: 'min', value: 82 } as Partial<FilterEdit>)])
    expect(r.ok).toBe(true)
    expect(words(blocksOf(doc, 'jewels->cluster', 'highlarge')[0].conditions)).toContain('EnchantmentPassiveNum <= 6')
    expect(words(blocksOf(doc, 'jewels->cluster', 'optimalhighlarge')[0].conditions)).toContain('ItemLevel >= 82')
    expect(serializeFilter(doc)).toMatch(/EnchantmentPassiveNum <= 6\r?\n\tBaseType == "Large Cluster Jewel"/)
    expect(describeEdit(edit())).toMatch(/passives up to 6/)
  })
})

describe('turning a rule on', () => {
  it('a later Show or Hide keeps it on', () => {
    const on = { id: 1, kind: 'visibility' as const, type: 'maphiders', tier: 'corruptedmaphider', visibility: 'Hide' as const, on: true }
    const list = addEdit(addEdit([], on), { id: 2, kind: 'visibility', type: 'maphiders', tier: 'corruptedmaphider', visibility: 'Show' })
    expect(list).toEqual([{ id: 2, kind: 'visibility', type: 'maphiders', tier: 'corruptedmaphider', visibility: 'Show', on: true }])
  })
})
