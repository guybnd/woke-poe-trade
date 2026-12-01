// PoE 2 loot filter: the Gear ranks page and the Weights page
// (WOKEPOET-864), on NeverSink's real PoE 2 filter with PoE 2 rare drops.
// These rules only go into PoE 2's filter; PoE 1's files are untouched.
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem2 } from '@/web/woke/loot-filter/poe2/match'
import { applyEdits2, defaultPoe2Loot, editCount, editsSig, normalizePoe2Loot, weightsInput } from '@/web/woke/loot-filter/poe2/edits'
import { REST, nsRanks, rankOfTier } from '@/web/woke/loot-filter/poe2/gear2'
import { WEIGHTS_TYPE, defaultWeights2, normalizeWeights2, score, stepOf, weightBlocks } from '@/web/woke/loot-filter/poe2/weights2'
import { changes2, snap2 } from '@/web/woke/loot-filter/poe2/history2'
import { decode2, encode2, partsOf } from '@/web/woke/loot-filter/poe2/share2'
import { facts2 } from '@/web/woke/loot-filter/poe2/shadow/sweep'
import { newRule, RULE_TYPE } from '@/web/woke/loot-filter/rules'

const FIX = path.join(__dirname, '../../../../testing/fixtures')
const uber = parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(FIX, 'filters/neversink2/4-VERY-STRICT.filter.gz'))).toString('utf8'))

const rare = (base: string, itemLevel: number, cls = 'Gloves', unid?: number) =>
  facts2({ name: base, baseType: base, itemClass: cls, rarity: 'Rare', itemLevel, identified: false, corrupted: false, areaLevel: 79, unidentifiedItemTier: unid })

describe('PoE 2 Gear ranks', () => {
  it('reads NeverSink\'s ranks: Adherent Cuffs is T1, every item level step', () => {
    const r = nsRanks(uber)
    expect(r.get('Adherent Cuffs')).toBe(1)
    expect(rankOfTier('t3_other')).toBe(3)
    expect(rankOfTier('wands')).toBeNull()
  })

  it('a new rank moves a base into every step of that rank and out of the old', () => {
    const out = applyEdits2(uber, { ...defaultPoe2Loot(), gearRanks: { 'Adherent Cuffs': 4 } })
    expect(nsRanks(out).get('Adherent Cuffs')).toBe(4)
    const t1 = out.blocks.filter(b => b.type === 'rr' && /^t1_/.test(b.tier ?? '') && !b.disabled)
    expect(t1.every(b => !b.conditions.some(c => c.key === 'BaseType' && c.values.includes('Adherent Cuffs')))).toBe(true)
    const t4 = out.blocks.filter(b => b.type === 'rr' && /^t4_/.test(b.tier ?? '') && b.conditions.some(c => c.key === 'BaseType'))
    expect(t4.length).toBeGreaterThan(0)
    expect(t4.every(b => b.conditions.some(c => c.key === 'BaseType' && c.values.includes('Adherent Cuffs')))).toBe(true)
    // The source is never touched.
    expect(nsRanks(uber).get('Adherent Cuffs')).toBe(1)
  })

  it('T5 (the rest) takes it out of every list; jewellery stays in the jewellery groups', () => {
    const out = applyEdits2(uber, { ...defaultPoe2Loot(), gearRanks: { 'Adherent Cuffs': REST, 'Amethyst Ring': 1 } })
    expect(nsRanks(out).has('Adherent Cuffs')).toBe(false)
    const ringIn = out.blocks.filter(b => !b.disabled && b.conditions.some(c => c.key === 'BaseType' && c.values.includes('Amethyst Ring')) && /^rr/.test(b.type ?? ''))
    expect(ringIn.every(b => b.type !== 'rr')).toBe(true)
    expect(serializeFilter(out)).not.toMatch(/BaseType ==\s*\n/)
  })

  it('old saves read the same; ranks count and go in History and share codes', async () => {
    const plain = normalizePoe2Loot({ vis: {}, moves: [], rules: [] })
    expect(editsSig(plain)).toBe(JSON.stringify([[], [], []]))
    expect(normalizePoe2Loot({ gearRanks: { 'Adherent Cuffs': 9, 'Stone Charm': 0, 'x"y': 1, 'Ruby Ring': 2 } }).gearRanks).toEqual({ 'Ruby Ring': 2 })
    const s = { ...defaultPoe2Loot(), gearRanks: { 'Adherent Cuffs': 3 } }
    expect(editCount(s)).toBe(1)
    expect(changes2(snap2(defaultPoe2Loot()), snap2(s), k => k)).toEqual([{ where: 'Adherent Cuffs', item: 'Adherent Cuffs', what: 'ranked T3' }])
    const back = await decode2(await encode2(partsOf(s, new Set(['gear']))))
    expect(back.gear?.ranks).toEqual({ 'Adherent Cuffs': 3 })
  })
})

describe('PoE 2 Weights', () => {
  const w = { ...defaultWeights2(), on: true }

  it('scores rank, item level and mod tier against the line', () => {
    expect(score(w, 1, 86, 0)).toBe(10 + 5 + 0)
    expect(score(w, 5, 86, 0)).toBe(2 + 5 + 0)
    expect(stepOf(w, score(w, 5, 70, 0))).toBe(0)
    expect(stepOf(w, score(w, 1, 86, 5))).toBe(4)
    expect(normalizeWeights2({ rank: [1, 2], line: 'x', on: 'yes' })).toEqual(defaultWeights2())
  })

  it('off writes nothing; on shows good rares louder and hides the rest in maps', () => {
    expect(serializeFilter(applyEdits2(uber, { ...defaultPoe2Loot(), weights: defaultWeights2() }))).toBe(serializeFilter(applyEdits2(uber, defaultPoe2Loot())))
    const out = applyEdits2(uber, { ...defaultPoe2Loot(), weights: w })
    const good = matchItem2(out, rare('Adherent Cuffs', 86, 'Gloves', 5))
    expect(good.final?.block.type).toBe(WEIGHTS_TYPE)
    expect(good.visibility).toBe('Show')
    expect(good.final?.block.tier).toMatch(/s4$/)
    // A T5 base at a low item level and no known mod tier: under the line.
    // A base no list names is the rest (T5).
    expect(weightsInput(uber).basesByRank.get(1)).toContain('Adherent Cuffs')
    const bad = matchItem2(out, rare('Plated Vestments', 70, 'Body Armours'))
    expect(bad.visibility).toBe('Hide')
    expect(bad.final?.block.tier).toBe('hide')
    // Uniques and magic items are never taken.
    expect(matchItem2(out, { ...rare('Adherent Cuffs', 86), rarity: 'Unique' }).final?.block.type).not.toBe(WEIGHTS_TYPE)
  })

  it('your rules still win over Weights', () => {
    const rule = { ...newRule(1, 1), conditions: [{ key: 'BaseType', op: '==', count: null, values: ['Adherent Cuffs'] }], visibility: 'Hide' as const }
    const out = applyEdits2(uber, { ...defaultPoe2Loot(), weights: w, rules: [rule] })
    expect(matchItem2(out, rare('Adherent Cuffs', 86, 'Gloves', 5)).final?.block.type).toBe(RULE_TYPE)
  })

  it('blocks are well formed: one item level window each, louder first', () => {
    const blocks = weightBlocks(w, { basesByRank: new Map([[1, ['Adherent Cuffs']]]), classes: ['Gloves'], looks: [null, null, null, null, null] })
    const steps = blocks.filter(b => b.tier !== 'hide').map(b => Number(/s(\d)$/.exec(b.tier!)![1]))
    expect([...steps].sort((a, b) => b - a)).toEqual(steps)
    expect(blocks.at(-1)?.visibility).toBe('Hide')
  })
})
