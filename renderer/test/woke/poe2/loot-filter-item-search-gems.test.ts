// The loot filter's item search in PoE 2: support gems by the gem data's
// kind, not by a " Support" name ending (PoE 2's support gems have none).
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { buildCatalog } from '@/web/woke/loot-filter/item-search'
import type { BaseType } from '@/assets/data'

const rows = (file: string, names: string[]) => fs.readFileSync(path.join(__dirname, '../../../public/data', file), 'utf8').trim().split('\n')
  .map(l => JSON.parse(l) as BaseType).filter(b => b.namespace === 'GEM' && names.includes(b.refName))
const classOf = (list: ReturnType<typeof buildCatalog>, name: string) => list.find(i => i.name === name)?.itemClass

describe('item search gem classes', () => {
  it('PoE 2: real support gems (a lineage one too) are Support Gems, skill gems stay Skill Gems', () => {
    const list = buildCatalog(rows('poe2/en/items.ndjson', ['Abiding Hex', "Ailith's Chimes", 'Ancestral Cry']))
    expect(list).toHaveLength(3)
    expect(classOf(list, 'Abiding Hex')).toBe('Support Gems')
    expect(classOf(list, "Ailith's Chimes")).toBe('Support Gems')
    expect(classOf(list, 'Ancestral Cry')).toBe('Skill Gems')
  })

  it('PoE 1: still by the name, as its gem data has no kind', () => {
    const list = buildCatalog(rows('en/items.ndjson', ['Added Fire Damage Support', 'Fireball']))
    expect(classOf(list, 'Added Fire Damage Support')).toBe('Support Gems')
    expect(classOf(list, 'Fireball')).toBe('Skill Gems')
  })
})
