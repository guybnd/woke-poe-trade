// PoE 2 loot filter bug hunt (2026-12-02): uncut gems by level, rune
// sockets by count, and flails in the filter's gear rules, on our PoE 2 filter
// with real PoE 2 items.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { matchItem } from '@/web/woke/loot-filter/match'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { fixture } from '../../helpers/game-data'
import { poe2Filter, setupPoe2Filter, teardownPoe2Filter } from '../../helpers/poe2/poe2-filter'

const item = (file: string, areaLevel = 80) => ({ ...itemFacts(fixture(`poe2/${file}.txt`), null), areaLevel })

beforeAll(setupPoe2Filter, 60_000)
afterAll(teardownPoe2Filter)

describe('uncut gems', () => {
  it('keep their level in the base name, and as a gem level', () => {
    const skill = item('UncutSkillGem')
    expect(skill.baseType).toBe('Uncut Skill Gem (Level 19)')
    expect(skill.gemLevel).toBe(19)
    expect(item('UncutSpiritGem')).toMatchObject({ baseType: 'Uncut Spirit Gem (Level 16)', gemLevel: 16 })
    expect(item('UncutSupportGem')).toMatchObject({ baseType: 'Uncut Support Gem (Level 5)', gemLevel: 5 })
  })

  it('a real level 19 uncut skill gem shows, by a currency step', () => {
    const b = matchItem(poe2Filter('3-STRICT'), item('UncutSkillGem'))
    expect(b.visibility).toBe('Show')
    expect(b.final?.block.type).toBe('woke->currency')
  })

  it("leave PoE 2's other gems and PoE 1 style names alone", () => {
    const lineage = item('LineageSupportGem')
    expect(lineage.baseType).not.toMatch(/\(Level/)
    const plain = itemFacts(['Item Class: Stackable Currency', 'Rarity: Currency', 'Divine Orb', '--------', 'Stack Size: 1/20'].join('\n'), null)
    expect(plain.baseType).toBe('Divine Orb')
    expect(plain.gemLevel).toBeUndefined()
  })
})

describe('gear', () => {
  it('rune sockets count, with no PoE 1 colours', () => {
    const f = itemFacts(['Item Class: Body Armours', 'Rarity: Rare', 'Doom Shell', 'Expert Plate', '--------', 'Sockets: S S '].join('\n'), null)
    expect(f.socketCount).toBe(2)
    expect(f.socketGroups).toBeUndefined()
  })

  it('a real rare flail is taken by the rares rule', () => {
    expect(matchItem(poe2Filter('1-REGULAR'), item('RareFlail')).final?.block).toMatchObject({ type: 'woke->rest', tier: 'rares', visibility: 'Show' })
  })
})
