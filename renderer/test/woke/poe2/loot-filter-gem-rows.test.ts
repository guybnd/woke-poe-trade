// Alt+F's Loot card and the price check chip find a copied PoE 2 gem's own
// rule and Loot row: uncut gems have a base per level ("Uncut Skill Gem
// (Level 19)"), lineage supports a row by name.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { ownTables2 } from '@/web/woke/loot-filter/own-lists2'
import * as ownRules from '@/web/woke/loot-filter/own-rules'
import type { GemText2 } from '@/web/woke/loot-filter/own-lists2'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { matchItem } from '@/web/woke/loot-filter/match'
import { gemItemFor } from '@/web/woke/loot-filter/loot-focus'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { RULE_TYPE, ruleBlocks } from '@/web/woke/loot-filter/rules'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { fixture } from '../../helpers/game-data'
import { poe2, poe2Composed, setupPoe2Filter, teardownPoe2Filter } from '../../helpers/poe2/poe2-filter'

// The gem tooltips, which tell a lineage support, as the app loads them.
const TEXT = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/item-text.json'), 'utf8')) as { gems: Record<string, GemText2> }
const factsOf = (file: string) => ({ ...itemFacts(fixture(`poe2/${file}.txt`), null), areaLevel: 80 })

describe('a copied PoE 2 gem', () => {
  beforeAll(async () => {
    await setupPoe2Filter()
    poe2.own = ownTables2(poe2.items, [], ownRules, 27.56, n => Object.prototype.hasOwnProperty.call(TEXT.gems, n) ? TEXT.gems[n] : undefined)
  }, 60000)
  afterAll(teardownPoe2Filter)

  function find (file: string) {
    // Level 19 at a price of your own, so its rule is one no other level shares.
    const c = poe2Composed('3-STRICT', p => { p.currency.items = { 'Uncut Skill Gem (Level 19)': { price: 5000 } } })
    const facts = factsOf(file)
    const block = matchItem(c.doc, facts).final?.block
    return { facts, block, row: gemItemFor(c.currencyItems, facts.baseType!, { level: facts.gemLevel ?? 1, quality: 0, corrupted: !!facts.corrupted }, block?.conditions) }
  }

  it('keeps its level in the name, and as its gem level', () => {
    expect(factsOf('UncutSkillGem')).toMatchObject({ name: 'Uncut Skill Gem (Level 19)', baseType: 'Uncut Skill Gem (Level 19)', gemLevel: 19 })
    expect(factsOf('UncutSpiritGem')).toMatchObject({ baseType: 'Uncut Spirit Gem (Level 16)', gemLevel: 16 })
    expect(factsOf('UncutSupportGem')).toMatchObject({ baseType: 'Uncut Support Gem (Level 5)', gemLevel: 5 })
  })

  it('an uncut gem meets its own level\'s rule and row', () => {
    const { block, row } = find('UncutSkillGem')
    expect(`${block?.type}/${block?.tier}`).toBe('woke->currency/s5')
    expect(block?.conditions.find(c => c.key === 'BaseType')?.values).toContain('Uncut Skill Gem (Level 19)')
    expect(row?.name).toBe('Uncut Skill Gem (Level 19)')
  })

  it('a rule of yours on the plain name and a gem level still takes it', () => {
    const [mine] = ruleBlocks([{
      id: 1,
      name: 'Mine',
      on: true,
      visibility: 'Show',
      patch: {},
      conditions: [{ key: 'BaseType', op: '', count: null, values: ['Uncut Skill Gem'] }, { key: 'GemLevel', op: '>=', count: null, values: ['19'] }]
    }])
    const doc = parseFilter('')
    doc.blocks.push(mine)
    expect(matchItem(doc, factsOf('UncutSkillGem')).final?.block.type).toBe(RULE_TYPE)
    expect(matchItem(doc, factsOf('UncutSpiritGem')).final).toBeNull()
  })

  it('a lineage support finds its Loot row', () => {
    const { facts, row } = find('LineageSupportGem-1.0')
    expect(row?.name).toBe(facts.baseType)
  })
})

describe('a copied PoE 1 gem', () => {
  it('still finds its band, and no row when it falls in none', () => {
    lootGame.value = 'poe1'
    const rows = [{ name: 'Arc 20/20', bt: 'Arc', chaos: 5 }, { name: 'Arc', chaos: 1 }]
    expect(gemItemFor(rows, 'Arc', { level: 20, quality: 20, corrupted: false })?.name).toBe('Arc 20/20')
    expect(gemItemFor(rows, 'Arc', { level: 1, quality: 0, corrupted: false })).toBeNull()
  })
})
