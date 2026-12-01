// PoE 2 loot filter bug hunt (2026-12-02): uncut gems by base + level, unknown
// bases kept out of moves and build rules, the tier toast past tier 16, the
// waystone hide area level, and flails in the own filter's gear rules.
import { beforeAll, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { itemFacts2, matchItem2 } from '@/web/woke/loot-filter/poe2/match'
import { applyEdits2, defaultPoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { buildRuleBlocks2 } from '@/web/woke/loot-filter/poe2/build-rules2'
import { tierOfLevel, tierBand, defaultLadder2 } from '@/web/woke/loot-filter/poe2/ladder2'
import { liveKey } from '@/web/woke/loot-filter/poe2/shadow/keys'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import { ownFilter2Text } from '@/web/woke/loot-filter/poe2/shadow/own2'
import { fixture } from '../../helpers/game-data'

const NS2 = parseFilter(fs.readFileSync(path.join(__dirname, '../../../../testing/fixtures/filters/neversink2-regular-trimmed.filter'), 'utf8'))
const items = fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/en/items.ndjson'), 'utf8')
  .trim().split('\n').map(l => JSON.parse(l) as Poe2DataItem)
const lists = readLists2(items)
const own = (level: number) => parseFilter(ownFilter2Text({ level, lists, price: () => null, divine: 1 }))
const item = (file: string, areaLevel = 80) => ({ ...itemFacts2(fixture(`poe2/${file}.txt`), null), areaLevel })

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
})

describe('uncut gems', () => {
  it('read as the base filters name plus a gem level', () => {
    const skill = item('UncutSkillGem')
    expect(skill.baseType).toBe('Uncut Skill Gem')
    expect(skill.gemLevel).toBe(19)
    expect(item('UncutSpiritGem')).toMatchObject({ baseType: 'Uncut Spirit Gem', gemLevel: 16 })
    expect(item('UncutSupportGem')).toMatchObject({ baseType: 'Uncut Support Gem', gemLevel: 5 })
  })

  it('get the shadow sweep key and the own filter level rules', () => {
    expect(liveKey(item('UncutSkillGem')).key).toBe('uncut|Uncut Skill Gem|19')
    const m = matchItem2(own(1), item('UncutSkillGem'))
    expect(m.final?.block.type).toBe('gems->uncut')
    expect(m.final?.block.tier).toBe('level19')
  })

  it("leave PoE 2's other gems and PoE 1 style names alone", () => {
    const lineage = item('LineageSupportGem')
    expect(lineage.baseType).not.toMatch(/\(Level/)
    const plain = itemFacts2(['Item Class: Stackable Currency', 'Rarity: Currency', 'Divine Orb', '--------', 'Stack Size: 1/20'].join('\n'), null)
    expect(plain.baseType).toBe('Divine Orb')
    expect(plain.gemLevel).toBeUndefined()
  })
})

describe('unknown base names stay out of the file', () => {
  it('drops a move of a base the game does not know, keeps a real one', () => {
    const s = defaultPoe2Loot()
    const step = NS2.blocks.find(b => b.tier != null && b.conditions.some(c => c.key === 'BaseType' && c.op === '==' && c.values.includes('Divine Orb')))!
    s.moves = [{ type: step.type!, base: 'Not A Real Orb', to: step.tier! }]
    const text = serializeFilter(applyEdits2(NS2, s), [])
    expect(text).not.toContain('Not A Real Orb')
  })

  it('takes unknown bases out of PoB 2 build rules, and a rule left empty', () => {
    const input = { buildName: 'b', gems: [], linkColours: [], uniqueBases: ['Crystal Focus', 'Made Up Focus'], rareBases: ['Nothing Real'], weaponClasses: ['Wands'] }
    const under = buildRuleBlocks2(input, { uniques: true, bases: true, hideWeapons: false })
    const text = serializeFilter(applyEdits2(NS2, defaultPoe2Loot(), under), [])
    expect(text).toContain('"Crystal Focus"')
    expect(text).not.toContain('Made Up Focus')
    expect(text).not.toContain('Nothing Real')
    // The blocks handed in are left as they were.
    expect(under.some(b => b.conditions.some(c => c.values.includes('Made Up Focus')))).toBe(true)
  })
})

describe('strictness by tier', () => {
  it('names tier 16 for maps past area level 80', () => {
    expect(tierOfLevel(65)).toBe(1)
    expect(tierOfLevel(80)).toBe(16)
    expect(tierOfLevel(82)).toBe(16)
    expect(tierBand(defaultLadder2(), 2)).toBe('T16+')
  })
})

describe('own PoE 2 filter', () => {
  it('hides a waystone from exactly `gap` tiers above it (tier t is area 64 + t)', () => {
    const w = (t: number, area: number) => ({ ...itemFacts2(['Item Class: Waystones', 'Rarity: Normal', `Waystone (Tier ${t})`, '--------', `Waystone Tier: ${t}`].join('\n'), null), areaLevel: area })
    // Very strict: gap 6. Tier 2 is area 66, so it hides in tier 8 (area 72).
    expect(matchItem2(own(4), w(2, 72)).visibility).toBe('Hide')
    expect(matchItem2(own(4), w(2, 71)).visibility).toBe('Show')
  })

  it('gives flails their own gear rules, not the catch-all', () => {
    expect(lists.gear.has('Flails')).toBe(true)
    const m = matchItem2(own(1), item('RareFlail'))
    expect(m.final?.block.type).toBeTruthy()
    expect(m.final?.block.type).not.toBe('anyremaining')
  })
})
