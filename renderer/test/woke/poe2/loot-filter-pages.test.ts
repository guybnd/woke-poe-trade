// Own rules, share codes and strictness by waystone tier in PoE 2 (Guy's
// lf-pages and lf-autostrict picks, 2026-12-01), on our PoE 2 filter and real
// PoE 2 item text. PoE 1's rules and codes are checked beside them, so neither
// game breaks the other.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem } from '@/web/woke/loot-filter/match'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { CONDITION_KINDS, POE2_CONDITION_KINDS, RULE_TYPE, nameCheck, newRule, ruleBlocks, ruleProblem, ruleSummary } from '@/web/woke/loot-filter/rules'
import type { OwnRule } from '@/web/woke/loot-filter/rules'
import { insertBuildBlocks } from '@/web/woke/loot-filter/build-rules'
import { decodeChanges, encodeChanges } from '@/web/woke/loot-filter/share'
import { normalizePresets } from '@/web/woke/loot-filter/presets'
import { DEFAULT_LADDER, DEFAULT_LADDER_POE2, levelForArea } from '@/web/woke/loot-filter/strictness'
import { fixture } from '../../helpers/game-data'
import { poe2Composed, poe2Filter, setupPoe2Filter, teardownPoe2Filter } from '../../helpers/poe2/poe2-filter'

beforeAll(setupPoe2Filter, 60_000)
afterAll(teardownPoe2Filter)

const at = (text: string) => ({ ...itemFacts(text, null), areaLevel: 80 })
const currency = (name: string) => at(['Item Class: Stackable Currency', 'Rarity: Currency', name, '--------', 'Stack Size: 1/20'].join('\n'))
const withRules = (rules: OwnRule[]) => poe2Composed('3-STRICT', undefined, null, null, { rules }).doc

function rule (over: Partial<OwnRule> = {}): OwnRule {
  return { ...newRule(1, 1), conditions: [{ key: 'BaseType', op: '==', count: null, values: ['Divine Orb'] }], visibility: 'Hide', ...over }
}

describe('PoE 2 own rules', () => {
  it('goes above the filter and wins for what it catches', () => {
    expect(matchItem(poe2Filter(), currency('Divine Orb')).visibility).toBe('Show')
    const out = withRules([rule()])
    const m = matchItem(out, currency('Divine Orb'))
    expect(m.final?.block.type).toBe(RULE_TYPE)
    expect(m.visibility).toBe('Hide')
    // Everything else still goes to the filter.
    expect(matchItem(out, currency('Exalted Orb')).final?.block.type).toBe('woke->currency')
    const text = serializeFilter(out)
    expect(text.indexOf('$type->woke->rule')).toBeLessThan(text.indexOf('$type->woke->currency'))
    expect(text).toMatch(/Hide # \$type->woke->rule \$tier->r1[^\n]*\n\tBaseType == "Divine Orb"/)
  })

  it('takes a real PoE 2 item by waystone tier and rarity', () => {
    const r = rule({ conditions: [{ key: 'Class', op: '==', count: null, values: ['Waystones'] }, { key: 'WaystoneTier', op: '>=', count: null, values: ['14'] }, { key: 'Rarity', op: '==', count: null, values: ['Rare'] }], visibility: 'Show', patch: { fontSize: 45 } })
    expect(ruleProblem(r, undefined, POE2_CONDITION_KINDS)).toBeNull()
    const out = poe2Filter()
    insertBuildBlocks(out, ruleBlocks([r], undefined, POE2_CONDITION_KINDS))
    // RareMap.txt: a rare tier 14 waystone, its tier only in the base line.
    const map = at(fixture('poe2/RareMap.txt'))
    expect(map.waystoneTier).toBe(14)
    const hit = matchItem(out, map)
    expect(hit.final?.block.type).toBe(RULE_TYPE)
    expect(hit.uncertain).toEqual([])
    // A tier 13 isn't caught.
    const t13 = at(fixture('poe2/RareMap.txt').replace('Waystone (Tier 14)', 'Waystone (Tier 13)'))
    expect(matchItem(out, t13).final?.block.type).not.toBe(RULE_TYPE)
    expect(serializeFilter(out)).toContain('SetFontSize 45')
  })

  it('a switched-off or broken rule never reaches the game', () => {
    const plain = serializeFilter(poe2Filter())
    expect(serializeFilter(withRules([rule({ on: false })]))).toBe(plain)
    // PoE 1's influence condition isn't a PoE 2 one.
    const p1 = rule({ conditions: [{ key: 'HasInfluence', op: '', count: null, values: ['Shaper'] }] })
    expect(ruleProblem(p1, undefined, POE2_CONDITION_KINDS)).toMatch(/can't read/)
    // Written commented out, so the game doesn't read it.
    expect(withRules([p1]).blocks.filter(b => b.type === RULE_TYPE).map(b => b.disabled)).toEqual([true])
  })

  it("PoE 1's class check only warns: an unknown class is no problem", () => {
    const check = nameCheck(null)
    expect(check.classes).toBeUndefined()
    expect(ruleProblem(rule({ conditions: [{ key: 'Class', op: '==', count: null, values: ['Made Up Class'] }] }), check)).toBeNull()
  })

  it('PoE 1 keeps its own conditions (influence yes, waystone tier no)', () => {
    const p1 = rule({ conditions: [{ key: 'HasInfluence', op: '', count: null, values: ['Shaper'] }] })
    expect(ruleProblem(p1)).toBeNull()
    expect(ruleBlocks([p1])).toHaveLength(1)
    expect(ruleSummary(p1)).toBe('Influence: Shaper')
    const p2 = rule({ conditions: [{ key: 'WaystoneTier', op: '>=', count: null, values: ['3'] }] })
    expect(ruleProblem(p2)).toMatch(/can't read/)
    expect(ruleSummary(p2, POE2_CONDITION_KINDS)).toBe('Waystone tier >= 3')
    expect(CONDITION_KINDS.some(k => k.key === 'WaystoneTier')).toBe(false)
  })
})

describe('share codes', () => {
  it("the retired PoE 2 editor's codes are refused, PoE 1's still read", async () => {
    const p1 = await encodeChanges({ edits: [], rules: [], presets: normalizePresets({}), locks: [] })
    expect((await decodeChanges(p1)).rules).toEqual([])
    await expect(decodeChanges('WOKE2F1.abc')).rejects.toThrow(/PoE 2 loot filter code/)
    await expect(decodeChanges('WOKEF1.@@@')).rejects.toThrow(/isn't a loot filter changes code/)
  })
})

describe('strictness by waystone tier', () => {
  it('PoE 2: T1-T10 Semi-strict, T11-T15 Strict, T16+ Very strict', () => {
    expect([64, 65, 74, 75, 79, 80, 82].map(l => levelForArea(DEFAULT_LADDER_POE2, l))).toEqual([1, 2, 2, 3, 3, 4, 4])
  })

  it('PoE 1 keeps its own: acts, then T1 at area 68', () => {
    expect(DEFAULT_LADDER[1].from).toBe(68)
    expect(levelForArea(DEFAULT_LADDER, 83)).toBe(4)
  })
})
