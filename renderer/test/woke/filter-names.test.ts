// Plain names for tags, and moving items between tiers.
import { describe, it, expect } from 'vitest'
import { groupLabel, tierLabel } from '@/web/woke/loot-filter/names'
import { groupName } from '@/web/woke/loot-filter/groups'
import { addEdit, applyEdits, describeEdit } from '@/web/woke/loot-filter/edits'
import { matchItem } from '@/web/woke/loot-filter/match'
import { parseFilter, ruleLabel, serializeFilter } from '@/web/woke/loot-filter/parse'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { LEVELS, neverSink } from '../helpers/neversink'

describe('tier names', () => {
  it.each([
    ['t1exalted', 'Tier 1'], ['t3annul', 'Tier 3'], ['t2', 'Tier 2'], ['t1top', 'Tier 1 top'], ['t3stackedex', 'Tier 3, stacks of 3+'],
    ['t1_86', 'Tier 1, item level 86'], ['n12_i84_t1', '12 nodes, item level 84, tier 1'], ['any86', 'Any, item level 86'], ['t5r1', 'Item tier 5, rank 1'], ['any5', 'Any base, item tier 4+'],
    ['stack3', 'Stack tier 3'], ['restex', 'The rest'], ['any', 'Any'], ['hideable', 'Can be hidden'],
    ['#abc12', 'Rule'], ['weapon_phys', 'Weapons physical']
  ])('%s reads %s', (tag, name) => {
    expect(tierLabel(tag)).toBe(name)
  })

  it.each(LEVELS)('two tiers of a group never read the same at %s', (level) => {
    const doc = parseFilter(neverSink(level))
    const clashes: string[] = []
    for (const type of new Set(doc.blocks.map(b => b.type!))) {
      const tiers = [...new Set(doc.blocks.filter(b => b.type === type).map(b => b.tier!))]
      const names = tiers.map(tierLabel)
      if (new Set(names).size !== names.length) clashes.push(`${type}: ${tiers.join()}`)
    }
    expect(clashes).toEqual([])
  })

  it('no raw tag reads like one', () => {
    const doc = parseFilter(neverSink('1-REGULAR'))
    for (const b of doc.blocks) {
      expect(groupLabel(b.type!)).toMatch(/^[A-Z0-9]/)
      expect(groupLabel(b.type!)).not.toContain('->')
    }
  })
})

describe('group names', () => {
  it('reads plainly', () => {
    expect(groupLabel('rareid')).toBe('Identified rares')
    expect(groupLabel('currency')).toBe('General currency')
    expect(groupLabel('currency->deadmansulphur')).toBe('Currency › Dead man\'s sulphur')
    expect(groupLabel('leveling->normalmagic->3l')).toBe('Levelling › Normal and magic › 3l')
    expect(groupName('woke->own')).toBe('Your own rules')
    expect(ruleLabel('rareid', 'weapon_phys')).toBe('Identified rares › Weapons physical')
    expect(ruleLabel('currency', 't1exalted')).toBe('General currency › Tier 1')
  })
})

describe('adding an item to a tier', () => {
  const source = [
    'Hide # $type->scarabs $tier->t4', '\tBaseType == "Rusted Ambush Scarab" "Rusted Abyss Scarab"', '',
    'Show # $type->scarabs $tier->t2', '\tBaseType == "Polished Ambush Scarab"', '',
    '#Show # $type->scarabs $tier->t9', '#\tBaseType == "Off Scarab"', '',
    'Show # $type->other $tier->x', '\tBaseType == "Ambush Mitts"', '',
    'Show # $type->scarabs $tier->t3', '\tBaseType == "Gilded Scarab"', ''
  ].join('\n')

  it('moving one in takes it out of its old tier', () => {
    const doc = parseFilter(source)
    const [r] = applyEdits(doc, [{ id: 1, kind: 'move', type: 'scarabs', base: 'Rusted Ambush Scarab', from: 't4', to: 't2' }])
    expect(r.ok).toBe(true)
    const f: ItemFacts = { name: 'x', baseType: 'Rusted Ambush Scarab', influences: [], explicitModNames: [] }
    expect(matchItem(parseFilter(serializeFilter(doc)), f).final?.block.tier).toBe('t2')
  })

  it('an item from outside the group is added and stays in its own group', () => {
    const doc = parseFilter(source)
    const [r] = applyEdits(doc, [{ id: 1, kind: 'move', type: 'scarabs', base: 'Ambush Mitts', from: '', to: 't2' }])
    expect(r.ok).toBe(true)
    const out = parseFilter(serializeFilter(doc))
    expect(out.blocks.find(b => b.tier === 't2')!.conditions[0].values).toContain('Ambush Mitts')
    expect(out.blocks.find(b => b.tier === 'x')!.conditions[0].values).toContain('Ambush Mitts')
    expect(describeEdit({ id: 1, kind: 'move', type: 'scarabs', base: 'Ambush Mitts', from: '', to: 't2' })).toBe('Ambush Mitts: added to Scarabs › Tier 2')
  })

  it('an item in no rule at all can be added', () => {
    const doc = parseFilter(source)
    expect(applyEdits(doc, [{ id: 1, kind: 'move', type: 'scarabs', base: 'New League Scarab', from: '', to: 't2' }])[0].ok).toBe(true)
    const f: ItemFacts = { name: 'x', baseType: 'New League Scarab', influences: [], explicitModNames: [] }
    expect(matchItem(parseFilter(serializeFilter(doc)), f).final?.block.tier).toBe('t2')
  })

  it('taking an item off a tier leaves its other tiers, and an empty tier is commented out', () => {
    const doc = parseFilter(source)
    const res = applyEdits(doc, [
      { id: 1, kind: 'move', type: 'scarabs', base: 'Rusted Ambush Scarab', from: 't4', to: '' },
      { id: 2, kind: 'move', type: 'scarabs', base: 'Polished Ambush Scarab', from: 't2', to: '' }
    ])
    expect(res.every(r => r.ok)).toBe(true)
    const out = parseFilter(serializeFilter(doc))
    expect(out.blocks.find(b => b.tier === 't4')!.conditions[0].values).toEqual(['Rusted Abyss Scarab'])
    expect(out.blocks.find(b => b.tier === 't2')!.disabled).toBe(true)
    expect(describeEdit({ id: 1, kind: 'move', type: 'scarabs', base: 'X', from: 't4', to: '' })).toBe('X: taken off Scarabs › Tier 4')
  })

  it('taking off an item already gone counts as done, so it never asks for a new home', () => {
    const doc = parseFilter(source)
    expect(applyEdits(doc, [{ id: 1, kind: 'move', type: 'scarabs', base: 'Gone', from: 't4', to: '' }])[0].ok).toBe(true)
  })

  it('adding then taking off in one go undoes it', () => {
    let list = addEdit([], { id: 1, kind: 'move', type: 'c', base: 'X', from: '', to: 't1' })
    list = addEdit(list, { id: 2, kind: 'move', type: 'c', base: 'X', from: 't1', to: '' })
    expect(list).toEqual([])
  })
})
