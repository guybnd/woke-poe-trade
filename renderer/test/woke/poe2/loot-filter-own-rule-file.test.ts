// PoE 2: your own rules are written with PoE 2's conditions. They were checked
// against PoE 1's list, so a rule on waystone tier, twice corrupted, enchanted
// or an explicit mod was left out of the saved filter while the builder said it
// was fine.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { serializeFilter } from '@/web/woke/loot-filter/parse'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { matchItem } from '@/web/woke/loot-filter/match'
import { poe2ConditionOk } from '@/web/woke/loot-filter/game-conditions'
import { CONDITION_KINDS, POE2_CONDITION_KINDS, RULE_TYPE, gameKinds, nameCheck, newCondition, ruleProblem } from '@/web/woke/loot-filter/rules'
import type { OwnRule } from '@/web/woke/loot-filter/rules'
import { fixture } from '../../helpers/game-data'
import { poe2Composed, setupPoe2Filter, teardownPoe2Filter } from '../../helpers/poe2/poe2-filter'

beforeAll(setupPoe2Filter, 60_000)
afterAll(teardownPoe2Filter)

const cond = (key: string, op: string, ...values: string[]) => ({ key, op, count: null, values })
const rule = (id: number, ...conditions: OwnRule['conditions']): OwnRule => ({ id, name: 'Mine', on: true, conditions, visibility: 'Show', patch: { fontSize: 45 } })
const written = (rules: OwnRule[]) => poe2Composed('3-STRICT', undefined, null, null, { rules }).doc
// The rules the game would read, by tier ("r1").
const live = (rules: OwnRule[]) => written(rules).blocks.filter(b => b.type === RULE_TYPE && !b.disabled).map(b => b.tier)
const item = (file: string) => ({ ...itemFacts(fixture(`poe2/${file}`), null), areaLevel: 80 })

describe('PoE 2 own rules in the written filter', () => {
  it.each([
    ['waystone tier', 'RareMap.txt', 'WaystoneTier >= 14', [cond('Class', '==', 'Waystones'), cond('WaystoneTier', '>=', '14')]],
    ['twice corrupted', 'CorruptedLevelGem.txt', 'TwiceCorrupted True', [cond('Class', '==', 'Skill Gems'), cond('TwiceCorrupted', '', 'True')]],
    ['enchanted', 'ItemAllTheModifierTypes.txt', 'AnyEnchantment True', [cond('Class', '==', 'Crossbows'), cond('AnyEnchantment', '', 'True')]],
    ['explicit mod', 'RareSpear.txt', 'HasExplicitMod "Merciless"', [cond('Class', '==', 'Spears'), cond('HasExplicitMod', '==', 'Merciless')]]
  ])('%s: written, and takes a real item', (_name, file, line, conditions) => {
    const doc = written([rule(1, ...conditions)])
    const mine = doc.blocks.filter(b => b.type === RULE_TYPE)
    expect(mine.map(b => b.disabled)).toEqual([false])
    expect(serializeFilter(doc)).toContain(`\t${line}\n`)
    expect(matchItem(doc, item(file)).final?.block.type).toBe(RULE_TYPE)
  })

  it('every condition the builder offers is written, and the page has no complaint', () => {
    const values: Record<string, string> = { Class: 'Waystones', BaseType: 'Divine Orb', HasExplicitMod: 'Merciless' }
    const rules = POE2_CONDITION_KINDS.map((kind, i) => {
      const c = newCondition(kind.key, POE2_CONDITION_KINDS)
      return rule(i + 1, values[kind.key] ? { ...c, values: [values[kind.key]] } : c)
    })
    for (const r of rules) {
      expect(ruleProblem(r, nameCheck(null), gameKinds()), r.conditions[0].key).toBeNull()
      expect(poe2ConditionOk(r.conditions[0]), r.conditions[0].key).toBe(true)
    }
    expect(live(rules)).toEqual(rules.map(r => `r${r.id}`))
  })

  it("PoE 1's own conditions are refused by both", () => {
    const poe1Only = CONDITION_KINDS.filter(k => !gameKinds().some(x => x.key === k.key))
    expect(poe1Only.map(k => k.key)).toEqual(expect.arrayContaining(['MapTier', 'LinkedSockets', 'HasInfluence', 'SynthesisedItem']))
    const rules = poe1Only.map((kind, i) => rule(i + 1, newCondition(kind.key)))
    for (const r of rules) expect(ruleProblem(r, nameCheck(null), gameKinds()), r.conditions[0].key).toMatch(/can't read/)
    expect(live(rules)).toEqual([])
  })

  it('a Fractured rule from an older build is still written', () => {
    expect(live([rule(1, cond('Class', '==', 'Spears'), cond('FracturedItem', '', 'True'))])).toEqual(['r1'])
  })

  it('a mod "name" that would go out bare is held back', () => {
    for (const v of ['15', '-3', 'True', 'False']) {
      const r = rule(1, cond('HasExplicitMod', '==', v))
      expect(ruleProblem(r, nameCheck(null), gameKinds()), v).toMatch(/needs its name/)
      expect(live([r]), v).toEqual([])
    }
  })

  it('a Hide rule on nothing but a starting "No" is held back; with more to it, it is written', () => {
    const hide = (...c: OwnRule['conditions']): OwnRule => ({ ...rule(1, ...c), visibility: 'Hide' })
    for (const key of ['TwiceCorrupted', 'AnyEnchantment']) {
      const no = newCondition(key, POE2_CONDITION_KINDS)
      expect(ruleProblem(hide(no), nameCheck(null), gameKinds()), key).toMatch(/nearly every drop/)
      expect(live([hide(no)]), key).toEqual([])
      expect(live([hide(no, cond('Class', '==', 'Spears'))]), key).toEqual(['r1'])
      expect(live([rule(1, no)]), key).toEqual(['r1'])
    }
  })
})
