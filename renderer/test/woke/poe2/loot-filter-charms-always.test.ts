// PoE 2 loot filter: the Flasks and charms page and the Always on page
// (WOKEPOET-864), on NeverSink's real PoE 2 filter at Soft, Regular and Uber
// plus, with PoE 2 flask and charm drops. These rules only go into PoE 2's
// filter; PoE 1's files are untouched.
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem2, itemFacts2 } from '@/web/woke/loot-filter/poe2/match'
import { applyEdits2, defaultPoe2Loot, editsSig, editCount, normalizePoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { CHARMS_TYPE, charmBlocks, normalizeCharms2 } from '@/web/woke/loot-filter/poe2/charms2'
import { alwaysRows2 } from '@/web/woke/loot-filter/poe2/always2'
import { changes2, snap2 } from '@/web/woke/loot-filter/poe2/history2'
import { decode2, encode2, partsOf } from '@/web/woke/loot-filter/poe2/share2'
import { facts2 } from '@/web/woke/loot-filter/poe2/shadow/sweep'
import { newRule, RULE_TYPE } from '@/web/woke/loot-filter/rules'

const FIX = path.join(__dirname, '../../../../testing/fixtures')
const ns = (f: string) => parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(FIX, `filters/neversink2/${f}.filter.gz`))).toString('utf8'))
const regular = ns('1-REGULAR')
const soft = ns('0-SOFT')
const uber = ns('6-UBER-PLUS-STRICT')

const charm = (base: string, rarity: 'Normal' | 'Magic' | 'Unique' = 'Normal', quality = 0) =>
  facts2({ name: base, baseType: base, itemClass: 'Charms', rarity, itemLevel: 83, quality, identified: true, corrupted: false, mirrored: false, areaLevel: 80 })

const divine = () => itemFacts2('Item Class: Stackable Currency\nRarity: Currency\nDivine Orb\n--------\nStack Size: 1/20', null)

describe('PoE 2 Flasks and charms page', () => {
  it('Show and Hide win over NeverSink for white and magic, never uniques', () => {
    const s = { ...defaultPoe2Loot(), charms: { bases: { 'Ruby Charm': 'Hide' as const, 'Silver Charm': 'Show' as const }, quality: null } }
    const out = applyEdits2(uber, s)
    expect(matchItem2(out, charm('Ruby Charm', 'Magic')).visibility).toBe('Hide')
    expect(matchItem2(out, charm('Ruby Charm', 'Magic')).final?.block.type).toBe(CHARMS_TYPE)
    expect(matchItem2(out, charm('Silver Charm')).visibility).toBe('Show')
    expect(matchItem2(out, charm('Ruby Charm', 'Unique')).final?.block.type).not.toBe(CHARMS_TYPE)
    const text = serializeFilter(out)
    expect(text).toMatch(/Hide # \$type->woke->charms \$tier->hide/)
    expect(text).toContain('BaseType == "Silver Charm"')
  })

  it('a quality rule shows any flask or charm from that quality, your rules still win', () => {
    const s = { ...defaultPoe2Loot(), charms: { bases: {}, quality: 18 } }
    const flask = facts2({ name: 'Ultimate Life Flask', baseType: 'Ultimate Life Flask', itemClass: 'Life Flasks', rarity: 'Normal', itemLevel: 70, quality: 19, identified: true, corrupted: false, areaLevel: 80 })
    expect(matchItem2(applyEdits2(uber, s), flask).final?.block.tier).toBe('quality')
    const rule = { ...newRule(1, 1), conditions: [{ key: 'BaseType', op: '==', count: null, values: ['Ultimate Life Flask'] }], visibility: 'Hide' as const }
    const both = applyEdits2(uber, { ...s, rules: [rule] })
    expect(matchItem2(both, flask).final?.block.type).toBe(RULE_TYPE)
  })

  it('unknown bases stay out of the file, bad configs are cleaned, old saves read the same', () => {
    expect(charmBlocks({ bases: { 'Made Up Charm': 'Show' }, quality: null }, null, n => n !== 'Made Up Charm')).toEqual([])
    expect(normalizeCharms2({ bases: { 'Ruby Charm': 'Maybe', 'x"y': 'Show', 'Stone Charm': 'Hide' }, quality: 99 })).toEqual({ bases: { 'Stone Charm': 'Hide' }, quality: null })
    const plain = normalizePoe2Loot({ vis: {}, moves: [], rules: [] })
    expect(editsSig(plain)).toBe(JSON.stringify([[], [], []]))
    expect(editCount({ ...plain, charms: { bases: { 'Ruby Charm': 'Hide' }, quality: 20 } })).toBe(2)
  })

  it('goes in History words and share codes', async () => {
    const a = snap2(defaultPoe2Loot())
    const b = snap2({ ...defaultPoe2Loot(), charms: { bases: { 'Ruby Charm': 'Hide' }, quality: 20 } })
    expect(changes2(a, b, k => k)).toEqual([{ where: 'Ruby Charm', item: 'Ruby Charm', what: 'always hidden' }, { where: 'Flasks and charms', what: 'shown from 20% quality' }])
    const back = await decode2(await encode2(partsOf({ ...defaultPoe2Loot(), charms: b.charms! }, new Set(['charms']))))
    expect(back.charms).toEqual(b.charms)
  })
})

describe('PoE 2 Always on page', () => {
  it('lists what NeverSink shows at Uber plus and hides at Soft', () => {
    const rows = alwaysRows2(uber, soft, defaultPoe2Loot())
    const shown = rows.filter(r => r.tab === 'shown')
    const hidden = rows.filter(r => r.tab === 'hidden')
    expect(shown.length).toBeGreaterThan(5)
    expect(rows.every(r => !r.mine)).toBe(true)
    // Divine Orbs show at every strictness.
    const b = matchItem2(uber, divine()).final!.block
    expect(shown.some(r => r.at?.type === b.type && r.at?.tier === b.tier)).toBe(true)
    expect(hidden.every(r => r.kind === 'step')).toBe(true)
  })

  it('marks yours: a step you hide everywhere, your rules, charm picks', () => {
    const b = matchItem2(regular, divine()).final!.block
    const key = `${b.type!}|${b.tier!}`
    const s = { ...defaultPoe2Loot(), vis: { [key]: 'Hide' as const }, rules: [{ ...newRule(3, 1), name: 'Mine', visibility: 'Show' as const }], charms: { bases: { 'Ruby Charm': 'Show' as const }, quality: 15 } }
    const rows = alwaysRows2(applyEdits2(uber, s), applyEdits2(soft, s), s)
    expect(rows.find(r => r.at && `${r.at.type}|${r.at.tier}` === key)).toMatchObject({ tab: 'hidden', mine: true })
    expect(rows.find(r => r.kind === 'rule')).toMatchObject({ tab: 'shown', name: 'Mine', ruleId: 3 })
    expect(rows.find(r => r.kind === 'charm')).toMatchObject({ item: 'Ruby Charm', tab: 'shown' })
    expect(rows.find(r => r.kind === 'charmQuality')?.name).toBe('Flasks and charms from 15% quality')
  })
})
