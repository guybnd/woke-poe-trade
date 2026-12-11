// PoE 2 loot filter: step looks (a step's Style editor), the whole filter's
// look (Style page) and the Preview page's "every step" pile, on NeverSink's
// real PoE 2 filter and the app's PoE 2 item data. PoE 1's look strip is
// checked beside it, so neither game breaks the other.
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem2, itemFacts2 } from '@/web/woke/loot-filter/poe2/match'
import { applyEdits2, clampPatch, defaultPoe2Loot, editCount, editsSig, normalizePoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { readSections } from '@/web/woke/loot-filter/poe2/sections'
import { normalizeHistory2, record2, emptyHistory2, snap2, snapAt, changes2 } from '@/web/woke/loot-filter/poe2/history2'
import { decode2, encode2, partsOf, applyShared2, describeShared2 } from '@/web/woke/loot-filter/poe2/share2'
import { everyStep, judge, samplesByName, rarityColour } from '@/web/woke/loot-filter/poe2/preview2'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import { sweepSamples } from '@/web/woke/loot-filter/poe2/shadow/sweep'
import { RULE_TYPE, newRule } from '@/web/woke/loot-filter/rules'
import { applyLook, defaultLook } from '@/web/woke/loot-filter/look'
import { readStyle } from '@/web/woke/loot-filter/edits'

const FIX = path.join(__dirname, '../../../../testing/fixtures')
const doc = parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(FIX, 'filters/neversink2/1-REGULAR.filter.gz'))).toString('utf8'))
const items = fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/en/items.ndjson'), 'utf8')
  .split('\n').filter(Boolean).map(l => JSON.parse(l) as Poe2DataItem)
const samples = sweepSamples(readLists2(items))

const currency = (name: string) => itemFacts2([
  'Item Class: Stackable Currency', 'Rarity: Currency', name, '--------', 'Stack Size: 1/20'
].join('\n'), null)

const divine = matchItem2(doc, currency('Divine Orb'))
const divineKey = `${divine.final!.block.type!}|${divine.final!.block.tier!}`
const exalted = matchItem2(doc, currency('Exalted Orb'))

describe('PoE 2 step looks', () => {
  it('a step look changes only that step, in the file and the match', () => {
    const out = applyEdits2(doc, { vis: {}, moves: [], looks: { [divineKey]: { fontSize: 20, effect: { color: 'Pink', temp: false }, sound: { id: '3', volume: 200 } } } })
    const m = matchItem2(out, currency('Divine Orb'))
    const look = readStyle(m.actions)
    expect(look.fontSize).toBe(20)
    expect(look.effect?.color).toBe('Pink')
    expect(look.sound).toEqual({ id: '3', volume: 200 })
    // Another step keeps NeverSink's look.
    expect(readStyle(matchItem2(out, currency('Exalted Orb')).actions)).toEqual(readStyle(exalted.actions))
    expect(serializeFilter(out)).toContain('PlayEffect Pink')
  })

  it('old saves read the same: no looks, same signature and count', () => {
    const old = { vis: { [divineKey]: 'Hide' as const }, moves: [], rules: [] }
    expect(editsSig(old)).toBe(JSON.stringify([Object.entries(old.vis), [], []]))
    const s = normalizePoe2Loot({ ...old })
    expect(s.looks).toEqual({})
    expect(s.look).toEqual(defaultLook())
    expect(editsSig(s)).toBe(editsSig(old))
    expect(editCount({ ...s, looks: { [divineKey]: { fontSize: 40 } } })).toBe(2)
  })

  it('a broken or unsafe look from a hand-edited config is dropped', () => {
    const s = normalizePoe2Loot({ looks: { [divineKey]: { fontSize: 40 }, 'no-bar': { fontSize: 40 }, 'a|b': { sound: { id: 'x"y', volume: 1 } }, 'c|d': { text: 'red' } } })
    expect(Object.keys(s.looks)).toEqual([divineKey])
  })

  it('the whole filter look scales every label, your rules too', () => {
    const rule = { ...newRule(1, 1), conditions: [{ key: 'BaseType', op: '==', count: null, values: ['Divine Orb'] }], visibility: 'Show' as const, patch: { fontSize: 40 } }
    const out = applyEdits2(doc, { vis: {}, moves: [], rules: [rule], look: { on: true, size: 50, background: 100, colour: 100 } })
    const m = matchItem2(out, currency('Divine Orb'))
    expect(m.final?.block.type).toBe(RULE_TYPE)
    expect(readStyle(m.actions).fontSize).toBe(20)
    const ex = readStyle(matchItem2(out, currency('Exalted Orb')).actions).fontSize!
    expect(ex).toBeLessThan(readStyle(exalted.actions).fontSize!)
    // Off: the look changes nothing (the file is NeverSink's with 1.0's
    // estimated ranks and weapon classes, launch-ranks2.ts, either way).
    expect(serializeFilter(applyEdits2(doc, { vis: {}, moves: [], look: defaultLook() }))).toBe(serializeFilter(applyEdits2(doc, { vis: {}, moves: [] })))
  })

  it('PoE 1 look strip still works on its own', () => {
    const p1 = parseFilter('Show\n\tBaseType == "Exalted Orb"\n\tSetFontSize 40\n')
    expect(applyLook(p1, { on: true, size: 50, background: 100, colour: 100 })).toBeGreaterThan(0)
    expect(serializeFilter(p1)).toContain('SetFontSize 20')
  })
})

describe('PoE 2 looks in History and share codes', () => {
  it('History keeps looks and takes them back; old steps without looks still load', () => {
    const a = snap2(defaultPoe2Loot())
    const b = snap2({ ...defaultPoe2Loot(), looks: { [divineKey]: { fontSize: 44 } } })
    const c = snap2({ ...defaultPoe2Loot(), looks: { [divineKey]: { fontSize: 30 } } })
    let h = record2(emptyHistory2(), a, b, 1000)
    // Same step's look again, soon after: one step.
    h = record2(h, b, c, 2000)
    expect(h.steps).toHaveLength(1)
    expect(snapAt(h, 0)?.looks).toEqual({})
    expect(snapAt(h, 1)?.looks).toEqual({ [divineKey]: { fontSize: 30 } })
    expect(changes2(a, c, k => k)).toEqual([{ where: divineKey, what: 'look changed' }])
    const old = { steps: [{ ts: 1, key: 'x', before: { vis: {}, moves: [], rules: [] }, after: { vis: { [divineKey]: 'Hide' }, moves: [], rules: [] } }], at: 1 }
    expect(normalizeHistory2(old).steps).toHaveLength(1)
    const strip = snap2({ ...defaultPoe2Loot(), look: { on: true, size: 120, background: 100, colour: 100 } })
    expect(changes2(a, strip, k => k)[0]).toEqual({ where: 'Style', what: 'text 120%, background 100%, colour 100%' })
  })

  it('a share code carries step looks and the Style page', async () => {
    const s = { ...defaultPoe2Loot(), looks: { [divineKey]: { fontSize: 44 } }, look: { on: true, size: 90, background: 50, colour: 100 } }
    const code = await encode2(partsOf(s, new Set(['looks'])))
    const back = await decode2(code)
    expect(describeShared2(back)).toBe('2 look changes')
    const into = defaultPoe2Loot()
    applyShared2(into, back, new Set(['looks']))
    expect(into.looks).toEqual(s.looks)
    expect(into.look).toEqual(s.look)
  })
})

describe('PoE 2 Preview pile', () => {
  const sections = readSections(doc)
  const pile = judge(doc, everyStep(sections, samplesByName(samples), 80))

  it('one drop for every live step that lists items, most taken by that step', () => {
    const live = sections.flatMap(s => s.steps.filter(st => !st.disabled && st.bases.length))
    expect(pile.length).toBeGreaterThan(50)
    expect(pile.length).toBeLessThanOrEqual(live.length)
    const own = pile.filter(d => d.rule && d.from && d.rule.type === d.from.type && d.rule.tier === d.from.tier)
    expect(own.length / pile.length).toBeGreaterThan(0.9)
    const div = pile.find(d => d.key === divineKey)
    expect(sections.flatMap(s => s.steps).find(s => s.key === divineKey)?.bases).toContain(div?.text)
    expect(div?.visibility).toBe('Show')
  })

  it('follows your edits: a hidden step hides its drop', () => {
    const out = applyEdits2(doc, { vis: { [divineKey]: 'Hide' }, moves: [] })
    const again = judge(out, everyStep(readSections(out), samplesByName(samples), 80))
    expect(again.find(d => d.key === divineKey)?.visibility).toBe('Hide')
  })

  it('gear drops keep their rarity colour', () => {
    const rare = samples.find(s => s.facts.rarity === 'Rare')!
    expect(rarityColour(rare.facts)).toEqual([255, 255, 119, 255])
    expect(rarityColour(currency('Divine Orb'))).toEqual([170, 158, 130, 255])
  })
})

describe('PoE 2 look safety', () => {
  it('numbers out of range for the game are clamped, keys in one order', () => {
    const s = normalizePoe2Loot({ looks: { [divineKey]: { text: [300, -5, 10], fontSize: 999, sound: { id: '2', volume: 9000 }, icon: { size: 7, color: 'Red', shape: 'Star' } } } })
    expect(s.looks[divineKey]).toEqual({ fontSize: 45, text: [255, 0, 10], sound: { id: '2', volume: 300 }, icon: { size: 2, color: 'Red', shape: 'Star' } })
    expect(editsSig({ vis: {}, moves: [], looks: { a: { text: [1, 2, 3, 255], fontSize: 30 } } })).toBe(editsSig({ vis: {}, moves: [], looks: { a: { fontSize: 30, text: [1, 2, 3, 255] } } }))
    expect(clampPatch({ border: null })).toEqual({ border: null })
  })

  it('a damaged Style setting in a History step reads as safe numbers', () => {
    const snap = snap2({ vis: {}, moves: [], rules: [], look: { on: true, size: 'x', background: 100, colour: 100 } as never })
    expect(Number.isFinite(snap.look!.size)).toBe(true)
    expect(serializeFilter(applyEdits2(doc, { vis: {}, moves: [], look: snap.look }))).not.toContain('NaN')
  })
})
