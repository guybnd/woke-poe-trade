// PoE 2 own rules: the conditions NeverSink's PoE 2 filter itself uses (gem
// level for uncut gems, the unidentified item tier, twice corrupted,
// enchanted, explicit mods) can go in a rule of yours.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { insertBuildBlocks } from '@/web/woke/loot-filter/build-rules'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { matchItem } from '@/web/woke/loot-filter/match'
import { CONDITION_KINDS, POE2_CONDITION_KINDS, RULE_TYPE, newCondition, ruleBlocks, ruleProblem } from '@/web/woke/loot-filter/rules'
import type { OwnRule } from '@/web/woke/loot-filter/rules'

const FIX = path.join(__dirname, '../../../../testing/fixtures')
const doc = parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(FIX, 'filters/neversink2/3-STRICT.filter.gz'))).toString('utf8'))
beforeAll(() => { lootGame.value = 'poe2' })
afterAll(() => { lootGame.value = 'poe1' })
const copy = (file: string) => ({ ...itemFacts(fs.readFileSync(path.join(FIX, 'poe2', file), 'utf8'), null), areaLevel: 80 })

const rule = (id: number, conditions: OwnRule['conditions']): OwnRule =>
  ({ id, name: `rule ${id}`, on: true, conditions, visibility: 'Show', patch: { fontSize: 45 } })
// The filter with your rules on top.
const withRules = (rules: OwnRule[]) => {
  const out = parseFilter(serializeFilter(doc))
  insertBuildBlocks(out, ruleBlocks(rules, undefined, POE2_CONDITION_KINDS))
  return out
}
const cond = (key: string, op: string, values: string[]) => ({ key, op, count: null, values })

describe('PoE 2 own rule conditions', () => {
  it('offers the conditions NeverSink 2 uses, and PoE 1 keeps its own list', () => {
    const keys = POE2_CONDITION_KINDS.map(k => k.key)
    expect(keys).toEqual(expect.arrayContaining(['GemLevel', 'UnidentifiedItemTier', 'TwiceCorrupted', 'AnyEnchantment', 'HasExplicitMod']))
    // Every one of them is in NeverSink's real PoE 2 filter.
    const used = new Set(doc.blocks.flatMap(b => b.conditions.map(c => c.key)))
    const text = zlib.gunzipSync(fs.readFileSync(path.join(FIX, 'filters/neversink2/1-REGULAR.filter.gz'))).toString('utf8')
    for (const k of ['GemLevel', 'UnidentifiedItemTier', 'TwiceCorrupted', 'AnyEnchantment', 'HasExplicitMod']) {
      expect(used.has(k) || new RegExp(`^\\s*#?\\s*${k}\\b`, 'm').test(text), k).toBe(true)
    }
    expect(CONDITION_KINDS.map(k => k.key)).not.toContain('TwiceCorrupted')
    expect(newCondition('GemLevel', POE2_CONDITION_KINDS)).toEqual({ key: 'GemLevel', op: '>=', count: null, values: ['1'] })
  })

  it('a gem level rule is kept, written, and takes a real level 19 uncut skill gem', () => {
    const r = rule(1, [cond('BaseType', '==', ['Uncut Skill Gem']), cond('GemLevel', '>=', ['19'])])
    expect(ruleProblem(r, undefined, POE2_CONDITION_KINDS)).toBeNull()
    const out = withRules([r])
    expect(serializeFilter(out, [])).toContain('GemLevel >= 19')
    const m = matchItem(out, copy('UncutSkillGem.txt'))
    expect(m.final?.block.type).toBe(RULE_TYPE)
  })

  it('an item tier rule takes a real "Unidentified (Tier 4)" ring', () => {
    const r = rule(2, [cond('Class', '==', ['Rings']), cond('UnidentifiedItemTier', '>=', ['4'])])
    const out = withRules([r])
    expect(matchItem(out, copy('UnidentifiedTier.txt')).final?.block.type).toBe(RULE_TYPE)
    const r5 = rule(3, [cond('Class', '==', ['Rings']), cond('UnidentifiedItemTier', '>=', ['5'])])
    expect(matchItem(withRules([r5]), copy('UnidentifiedTier.txt')).final?.block.type).not.toBe(RULE_TYPE)
  })
})
