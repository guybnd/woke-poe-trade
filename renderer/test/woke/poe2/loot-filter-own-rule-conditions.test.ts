// PoE 2 own rules: the conditions NeverSink's PoE 2 filter itself uses (gem
// level for uncut gems, the unidentified item tier, twice corrupted,
// enchanted, explicit mods) can go in a rule of yours, and the rule builder
// counts how many of the item data's samples a rule catches.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { describe, expect, it } from 'vitest'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { applyEdits2, normalizePoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { itemFacts2, matchItem2 } from '@/web/woke/loot-filter/poe2/match'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import { sweepSamples } from '@/web/woke/loot-filter/poe2/shadow/sweep'
import { ruleCatches2 } from '@/web/woke/loot-filter/poe2/rule-catch2'
import { CONDITION_KINDS, POE2_CONDITION_KINDS, RULE_TYPE, newCondition, ruleProblem, ruleTier } from '@/web/woke/loot-filter/rules'
import type { OwnRule } from '@/web/woke/loot-filter/rules'

const FIX = path.join(__dirname, '../../../../testing/fixtures')
const doc = parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(FIX, 'filters/neversink2/3-STRICT.filter.gz'))).toString('utf8'))
const copy = (file: string) => ({ ...itemFacts2(fs.readFileSync(path.join(FIX, 'poe2', file), 'utf8'), null), areaLevel: 80 })
const items = fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/en/items.ndjson'), 'utf8').trim().split('\n').map(l => JSON.parse(l) as Poe2DataItem)
const samples = sweepSamples(readLists2(items))

const rule = (id: number, conditions: OwnRule['conditions']): OwnRule =>
  ({ id, name: `rule ${id}`, on: true, conditions, visibility: 'Show', patch: { fontSize: 45 } })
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
    const state = normalizePoe2Loot({ rules: [r] })
    expect(state.rules).toHaveLength(1)
    const out = applyEdits2(doc, state)
    expect(serializeFilter(out, [])).toContain('GemLevel >= 19')
    const m = matchItem2(out, copy('UncutSkillGem.txt'))
    expect(m.final?.block.type).toBe(RULE_TYPE)
  })

  it('an item tier rule takes a real "Unidentified (Tier 4)" ring', () => {
    const r = rule(2, [cond('Class', '==', ['Rings']), cond('UnidentifiedItemTier', '>=', ['4'])])
    const out = applyEdits2(doc, normalizePoe2Loot({ rules: [r] }))
    expect(matchItem2(out, copy('UnidentifiedTier.txt')).final?.block.type).toBe(RULE_TYPE)
    const r5 = rule(3, [cond('Class', '==', ['Rings']), cond('UnidentifiedItemTier', '>=', ['5'])])
    expect(matchItem2(applyEdits2(doc, normalizePoe2Loot({ rules: [r5] })), copy('UnidentifiedTier.txt')).final?.block.type).not.toBe(RULE_TYPE)
  })

  it('counts the item data samples a rule catches', () => {
    const r = rule(4, [cond('Class', '==', ['Rings']), cond('Rarity', '==', ['Rare'])])
    const out = applyEdits2(doc, normalizePoe2Loot({ rules: [r] }))
    const got = ruleCatches2(out, ruleTier(r), samples)
    expect(got.total).toBe(samples.length)
    // Two rare samples (item level 72 and 82) of every ring base.
    const rings = readLists2(items).gear.get('Rings')!
    expect(got.count).toBe(rings.length * 2)
    expect(got.examples.every(e => e.startsWith('rare '))).toBe(true)
    expect(rings).toContain(got.examples[0].slice('rare '.length))
  })
})
