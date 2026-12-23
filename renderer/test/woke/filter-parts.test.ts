// Putting rules into a filter and taking them out (filter-parts.ts): the
// chunks, the rule list, its numbering and the line a rule reports.
import { describe, expect, it } from 'vitest'
import { act, cond, firstBlockAt, insertBefore, insertBlocks, removeBlock } from '@/web/woke/loot-filter/filter-parts'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import type { FilterBlock, FilterDoc } from '@/web/woke/loot-filter/parse'
import { addedBlock } from '@/web/woke/loot-filter/rules'

const TEXT = '# top\n\nShow # $type->a $tier->1\n\tBaseType == "Chaos Orb"\n\nHide # $type->a $tier->2\n\tClass "Maps"\n'
const mine = (tier: string): FilterBlock => ({ ...addedBlock('woke->test', tier, 'x', [cond('MapTier', '>=', [11])], 'Show', ''), actions: [act('SetFontSize', 40)] })
const order = (d: FilterDoc) => d.blocks.map(b => `${b.index}:${b.tier}@${b.line}`)
const agrees = (d: FilterDoc) => { expect(d.chunks.filter(c => c.kind === 'block')).toEqual(d.blocks) }

describe('rules put into a filter', () => {
  it('go above the rule at that spot and take its line', () => {
    const d = parseFilter(TEXT)
    const [one, two] = d.blocks
    insertBlocks(d, firstBlockAt(d), [mine('m1'), mine('m2')])
    insertBefore(d, two, mine('m3'))
    expect(order(d)).toEqual([`0:m1@${one.line}`, `1:m2@${one.line}`, `2:1@${one.line}`, `3:m3@${two.line}`, `4:2@${two.line}`])
    agrees(d)
    expect(serializeFilter(d, [])).toContain('MapTier >= 11')
  })
  it('at the end, or in a file with no rules, go last', () => {
    const d = parseFilter(TEXT)
    insertBlocks(d, d.chunks.length, [mine('m1')])
    expect(d.blocks.map(b => b.tier)).toEqual(['1', '2', 'm1'])
    agrees(d)
    const none = parseFilter('# nothing\n')
    insertBlocks(none, firstBlockAt(none), [mine('m1')])
    expect(order(none)).toEqual(['0:m1@1'])
    agrees(none)
  })
  it('a rule that is not in the file is no place to put one', () => {
    const d = parseFilter(TEXT)
    insertBefore(d, mine('gone'), mine('m1'))
    expect(d.blocks).toHaveLength(2)
  })
  it('taken out, the rest is numbered again', () => {
    const d = parseFilter(TEXT)
    removeBlock(d, d.blocks[0])
    expect(d.blocks.map(b => [b.index, b.tier])).toEqual([[0, '2']])
    agrees(d)
  })
})
