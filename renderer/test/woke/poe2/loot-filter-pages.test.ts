// PoE 2 loot filter: own rules, History, share codes and strictness by
// waystone tier (Guy's lf-pages and lf-autostrict picks, 2026-12-01), on
// NeverSink's PoE 2 filter and real PoE 2 item text. PoE 1's rules and codes
// are checked beside them, so neither game breaks the other.
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem2, itemFacts2 } from '@/web/woke/loot-filter/poe2/match'
import { applyEdits2, defaultPoe2Loot, editCount, editsSig, isRule2, normalizePoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { CONDITION_KINDS, POE2_CONDITION_KINDS, RULE_TYPE, newRule, ruleBlocks, ruleProblem, ruleSummary } from '@/web/woke/loot-filter/rules'
import type { OwnRule } from '@/web/woke/loot-filter/rules'
import { applyShared2, decode2, describeShared2, encode2, partsOf } from '@/web/woke/loot-filter/poe2/share2'
import { decodeChanges, encodeChanges } from '@/web/woke/loot-filter/share'
import { normalizePresets } from '@/web/woke/loot-filter/presets'
import { changes2, emptyHistory2, normalizeHistory2, record2, snap2, snapAt, HISTORY2_MERGE_MS } from '@/web/woke/loot-filter/poe2/history2'
import { DEFAULT_LADDER2, normalizeAuto2, tierBand } from '@/web/woke/loot-filter/poe2/ladder2'
import { ladderTarget, levelForArea, DEFAULT_LADDER } from '@/web/woke/loot-filter/strictness'

const FIX = path.join(__dirname, '../../../../testing/fixtures')
const doc = parseFilter(fs.readFileSync(path.join(FIX, 'filters/neversink2-regular-trimmed.filter'), 'utf8'))
const poe2Item = (file: string) => itemFacts2(fs.readFileSync(path.join(FIX, 'poe2', file), 'utf8'), null)

const currency = (name: string) => itemFacts2([
  'Item Class: Stackable Currency', 'Rarity: Currency', name, '--------', 'Stack Size: 1/20'
].join('\n'), null)

function rule (over: Partial<OwnRule> = {}): OwnRule {
  return { ...newRule(1, 1), conditions: [{ key: 'BaseType', op: '==', count: null, values: ['Divine Orb'] }], visibility: 'Hide', ...over }
}

describe('PoE 2 own rules', () => {
  it('goes above NeverSink and wins for what it catches', () => {
    const before = matchItem2(doc, currency('Divine Orb'))
    expect(before.final?.block.type).toBe('currency')
    const out = applyEdits2(doc, { vis: {}, moves: [], rules: [rule()] })
    const m = matchItem2(out, currency('Divine Orb'))
    expect(m.final?.block.type).toBe(RULE_TYPE)
    expect(m.visibility).toBe('Hide')
    // Everything else still goes to NeverSink.
    expect(matchItem2(out, currency('Exalted Orb')).final?.block.type).toBe('currency')
    const text = serializeFilter(out)
    expect(text.indexOf('$type->woke->rule')).toBeLessThan(text.indexOf('$type->currency'))
    expect(text).toMatch(/Hide # \$type->woke->rule \$tier->r1[^\n]*\n\tBaseType == "Divine Orb"/)
  })

  it('takes a real PoE 2 item by waystone tier and rarity', () => {
    const r = rule({ conditions: [{ key: 'Class', op: '==', count: null, values: ['Waystones'] }, { key: 'WaystoneTier', op: '>=', count: null, values: ['14'] }, { key: 'Rarity', op: '==', count: null, values: ['Rare'] }], visibility: 'Show', patch: { fontSize: 45 } })
    expect(ruleProblem(r, undefined, POE2_CONDITION_KINDS)).toBeNull()
    const out = applyEdits2(doc, { vis: {}, moves: [], rules: [r] })
    const map = poe2Item('RareMap.txt')
    const hit = matchItem2(out, map)
    // RareMap.txt: a rare tier 14 waystone, its tier only in the base line.
    expect(map.waystoneTier).toBe(14)
    expect(hit.final?.block.type).toBe(RULE_TYPE)
    expect(hit.uncertain).toEqual([])
    // A tier 13 isn't caught.
    const t13 = itemFacts2(fs.readFileSync(path.join(FIX, 'poe2', 'RareMap.txt'), 'utf8').replace('Waystone (Tier 14)', 'Waystone (Tier 13)'), null)
    expect(matchItem2(out, t13).final?.block.type).toBe('waystones')
    expect(serializeFilter(out)).toContain('SetFontSize 45')
  })

  it('a switched-off or broken rule stays out of the file', () => {
    const off = applyEdits2(doc, { vis: {}, moves: [], rules: [rule({ on: false })] })
    expect(serializeFilter(off)).toBe(serializeFilter(doc))
    // PoE 1's influence condition isn't a PoE 2 one.
    const p1 = rule({ conditions: [{ key: 'HasInfluence', op: '', count: null, values: ['Shaper'] }] })
    expect(ruleProblem(p1, undefined, POE2_CONDITION_KINDS)).toMatch(/can't read/)
    expect(serializeFilter(applyEdits2(doc, { vis: {}, moves: [], rules: [p1] }))).toBe(serializeFilter(doc))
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

  it('keeps rules from the config only when they are safe to write', () => {
    expect(isRule2(rule())).toBe(true)
    expect(isRule2(rule({ name: 'a"b' }))).toBe(false)
    expect(isRule2(rule({ conditions: [{ key: 'BaseType', op: '==', count: null, values: ['Divine"\nShow'] }] }))).toBe(false)
    expect(isRule2(rule({ conditions: [{ key: 'BaseType', op: 'xx', count: null, values: ['Divine Orb'] }] }))).toBe(false)
    const s = normalizePoe2Loot({ rules: [rule(), { junk: 1 }, rule({ conditions: [{ key: 'LinkedSockets', op: '>=', count: null, values: ['6'] }] })] })
    expect(s.rules).toHaveLength(1)
    expect(editCount(s)).toBe(1)
    // Rules count as unsaved changes.
    expect(editsSig(s)).not.toBe(editsSig(defaultPoe2Loot()))
  })
})

describe('PoE 2 share codes', () => {
  it('round-trips the ticked parts and keeps the rest of yours', async () => {
    const s = defaultPoe2Loot()
    s.vis = { 'currency|a': 'Hide' }
    s.moves = [{ type: 'currency', base: 'Divine Orb', to: 'b' }]
    s.rules = [rule()]
    s.auto.ladder[0].level = 1
    const code = await encode2(partsOf(s, new Set(['vis', 'rules', 'ladder'])))
    expect(code.startsWith('WOKE2F1.')).toBe(true)
    const back = await decode2(code)
    expect(back.vis).toEqual({ 'currency|a': 'Hide' })
    expect(back.moves).toBeUndefined()
    expect(back.rules).toHaveLength(1)
    expect(describeShared2(back)).toBe('1 step change, 1 own rule, a waystone tier ladder')
    const mine = defaultPoe2Loot()
    mine.moves = [{ type: 'uniques', base: 'Heavy Belt', to: 't1' }]
    applyShared2(mine, back, new Set(['vis', 'rules', 'moves', 'ladder']))
    expect(mine.vis).toEqual(s.vis)
    expect(mine.rules[0].conditions).toEqual(s.rules[0].conditions)
    // Not in the code: yours stay.
    expect(mine.moves).toEqual([{ type: 'uniques', base: 'Heavy Belt', to: 't1' }])
    expect(mine.auto.ladder[0].level).toBe(1)
  })

  it('drops unsafe parts of a code', async () => {
    const plain = (o: object) => 'WOKE2F0.' + Buffer.from(JSON.stringify(o)).toString('base64url')
    const back = await decode2(plain({ v: 1, rules: [rule(), rule({ name: 'x"y' })], moves: [{ type: 'currency', base: 'A"B', to: 'a' }], vis: { 'currency|a': 'Purple' } }))
    expect(back.rules).toHaveLength(1)
    expect(back.moves).toEqual([])
    expect(back.vis).toEqual({})
    await expect(decode2(plain({ v: 9 }))).rejects.toThrow(/newer version/)
    await expect(decode2('hello')).rejects.toThrow(/isn't a PoE 2 loot filter code/)
    await expect(decode2('WOKE2F1.@@@')).rejects.toThrow(/isn't a PoE 2 loot filter code/)
  })

  it('each game refuses the other game\'s code', async () => {
    const p1 = await encodeChanges({ edits: [], rules: [], presets: normalizePresets({}), locks: [] })
    await expect(decode2(p1)).rejects.toThrow(/PoE 1 loot filter code/)
    const p2 = await encode2({ rules: [rule()] })
    await expect(decodeChanges(p2)).rejects.toThrow(/PoE 2 loot filter code/)
    // PoE 1's own codes still read.
    expect((await decodeChanges(p1)).rules).toEqual([])
    await expect(decodeChanges('WOKEF1.@@@')).rejects.toThrow(/isn't a loot filter changes code/)
  })
})

describe('PoE 2 History', () => {
  const name = (k: string) => k.replace('|', ' › ')
  it('records each change, merges typing in one rule, and steps back', () => {
    const a = snap2(defaultPoe2Loot())
    const b = { ...a, vis: { 'currency|a': 'Hide' as const } }
    let h = record2(emptyHistory2(), a, b, 1000)
    expect(h.steps).toHaveLength(1)
    expect(changes2(h.steps[0].before, h.steps[0].after, name)).toEqual([{ where: 'currency › a', what: 'hidden' }])
    const c = { ...b, rules: [rule({ name: 'M' })] }
    h = record2(h, b, c, 2000)
    const d = { ...c, rules: [rule({ name: 'My' })] }
    h = record2(h, c, d, 3000)
    const e = { ...d, rules: [rule({ name: 'My rule' })] }
    h = record2(h, d, e, 3000 + HISTORY2_MERGE_MS - 1)
    // Added, then one rename step (the typing merged).
    expect(h.steps).toHaveLength(3)
    expect(changes2(h.steps[2].before, h.steps[2].after, name)[0]).toEqual({ where: 'Rule “My rule”', what: 'renamed from “M”' })
    expect(snapAt(h, 1)?.rules).toEqual([])
    expect(snapAt(h, 0)?.vis).toEqual({})
    // A new change after Undo drops what could be redone.
    h = { ...h, at: 1 }
    const f = { ...b, moves: [{ type: 'currency', base: 'Divine Orb', to: 'b' }] }
    h = record2(h, b, f, 10_000)
    expect(h.steps).toHaveLength(2)
    expect(h.at).toBe(2)
    expect(changes2(h.steps[1].before, h.steps[1].after, name)).toEqual([{ where: 'Divine Orb', item: 'Divine Orb', what: 'moved to currency › b' }])
  })

  it('starts over from a damaged file', () => {
    expect(normalizeHistory2({ steps: [{ ts: 1, key: 'x', before: {}, after: {} }], at: 1 }).steps).toEqual([])
    expect(normalizeHistory2(null)).toEqual(emptyHistory2())
  })
})

describe('PoE 2 strictness by waystone tier', () => {
  it('T1-T10 Semi-strict, T11-T15 Strict, T16+ Very strict', () => {
    expect([65, 74, 75, 79, 80, 82].map(l => levelForArea(DEFAULT_LADDER2, l))).toEqual([2, 2, 3, 3, 4, 4])
    expect([0, 1, 2].map(i => tierBand(DEFAULT_LADDER2, i))).toEqual(['T1-T10', 'T11-T15', 'T16+'])
  })

  it('follows the highest of the last maps, and a manual press pauses it', () => {
    const auto = normalizeAuto2(undefined)
    expect(auto.on).toBe(true)
    expect(ladderTarget(auto, [])).toBeNull()
    expect(ladderTarget(auto, [70, 76, 68])).toBe(3)
    expect(ladderTarget({ ...auto, paused: true }, [80])).toBeNull()
    expect(ladderTarget({ ...auto, on: false }, [80])).toBeNull()
  })

  it('a broken ladder goes back to the default; PoE 1 keeps its own', () => {
    expect(normalizeAuto2({ on: false, ladder: [{ from: 3, level: 9 }] })).toEqual({ on: false, paused: false, ladder: DEFAULT_LADDER2 })
    expect(normalizeAuto2({ ladder: [{ from: 65, level: 9 }, { from: 70, level: 3 }, { from: 80, level: 5 }] }).ladder[0].level).toBe(6)
    // PoE 1's ladder: acts, then T1 at area 68.
    expect(DEFAULT_LADDER[1].from).toBe(68)
    expect(levelForArea(DEFAULT_LADDER, 83)).toBe(4)
  })
})
