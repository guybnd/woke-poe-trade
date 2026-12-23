// Changing a tier's stack size, on NeverSink's real filter at every strictness.
import { describe, it, expect, beforeAll } from 'vitest'
import { addEdit, applyEdits, blocksOf, describeEdit, isValidEdit, rehomeOptions } from '@/web/woke/loot-filter/edits'
import type { FilterEdit } from '@/web/woke/loot-filter/edits'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { matchItem } from '@/web/woke/loot-filter/match'
import { loadGameData } from '../helpers/game-data'
import { LEVELS, neverSink } from '../helpers/neversink'

beforeAll(loadGameData)

const stacksOf = (text: string, tier: string) => blocksOf(parseFilter(text), 'currency->harvest', tier).map(b => b.conditions.find(c => c.key === 'StackSize')?.values.join(' ') ?? null)
const stackEdit = (tier: string, size: number, id = 1): FilterEdit => ({ id, kind: 'stack', type: 'currency->harvest', tier, size })

describe('changing', () => {
  it.each(LEVELS)('rewrites only that tier, in the file, at %s', (level) => {
    const doc = parseFilter(neverSink(level))
    const [res] = applyEdits(doc, [stackEdit('t2lifeforce', 777)])
    if (!stacksOf(neverSink(level), 't2lifeforce').some(s => s != null)) {
      expect(res.ok).toBe(false)
      return
    }
    expect(res.ok).toBe(true)
    const out = serializeFilter(doc)
    expect(out).toContain('StackSize >= 777')
    expect(new Set(stacksOf(out, 't2lifeforce'))).toEqual(new Set(['777']))
    expect(stacksOf(out, 't3lifeforce')).toEqual(stacksOf(neverSink(level), 't3lifeforce'))
  })

  it('changes what a stack matches', () => {
    const facts = { ...itemFacts('Item Class: Stackable Currency\nRarity: Currency\nVivid Crystallised Lifeforce\n--------\nStack Size: 700/1000\n', null), areaLevel: 83 }
    const before = parseFilter(neverSink('1-REGULAR'))
    expect(matchItem(before, facts).final?.block.tier).toBe('t2lifeforce')
    const doc = parseFilter(neverSink('1-REGULAR'))
    applyEdits(doc, [stackEdit('t1lifeforce', 600)])
    expect(matchItem(doc, facts).final?.block.tier).toBe('t1lifeforce')
  })

  it('fails plainly on a tier with no stack size, or none at all', () => {
    const doc = parseFilter(neverSink('1-REGULAR'))
    expect(applyEdits(doc, [stackEdit('t6lifeforce', 5)])[0].ok).toBe(false)
    expect(applyEdits(doc, [stackEdit('nope', 5)])[0].ok).toBe(false)
  })

  it('one edit per tier, the last one standing', () => {
    let list: FilterEdit[] = []
    list = addEdit(list, stackEdit('t1lifeforce', 100, 1))
    list = addEdit(list, stackEdit('t2lifeforce', 50, 2))
    list = addEdit(list, stackEdit('t1lifeforce', 200, 3))
    expect(list.map(e => e.kind === 'stack' && [e.tier, e.size])).toEqual([['t1lifeforce', 200], ['t2lifeforce', 50]])
  })

  it('a second change to a tier is still that one edit', () => {
    const first = addEdit([], stackEdit('t1lifeforce', 100, 1))
    expect(addEdit(first, stackEdit('t1lifeforce', 200, 9))[0].id).toBe(1)
  })

  it('a failed edit is only offered tiers that have a stack size', () => {
    const doc = parseFilter(neverSink('1-REGULAR'))
    const tiers = rehomeOptions(doc, stackEdit('gone', 5)).filter(o => o.type === 'currency->harvest').map(o => o.tier)
    expect(tiers).toContain('t1lifeforce')
    expect(tiers).not.toContain('t6lifeforce')
    expect(tiers).not.toContain('exhide')
  })

  it('checks saved edits', () => {
    expect(isValidEdit({ ...stackEdit('t1', 5), size: 1e21 })).toBe(false)
    expect(isValidEdit(stackEdit('t1', 5))).toBe(true)
    expect(isValidEdit({ ...stackEdit('t1', 5), size: 0 })).toBe(false)
    expect(isValidEdit({ ...stackEdit('t1', 5), size: 1.5 })).toBe(false)
    expect(isValidEdit({ ...stackEdit('t1', 5), size: '5' })).toBe(false)
  })

  it('reads in the history', () => {
    expect(describeEdit(stackEdit('t1lifeforce', 600))).toContain('stacks of 600 or more')
  })
})
