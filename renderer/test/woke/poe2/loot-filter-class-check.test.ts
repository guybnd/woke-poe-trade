// PoE 2 own rules: an item class the game doesn't have holds the rule back,
// as an unknown base does (the game refuses the whole filter over either).
// The known set must never hold back a real class: every class NeverSink's
// PoE 2 filters name and every real item copy's "Item Class:" passes.
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import * as Data from '@/assets/data'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { poe2NameCheck, KNOWN_CLASSES2 } from '@/web/woke/loot-filter/poe2/names2'
import { applyEdits2, defaultPoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { POE2_CONDITION_KINDS, nameCheck, ruleBlocks, ruleProblem } from '@/web/woke/loot-filter/rules'
import type { OwnRule } from '@/web/woke/loot-filter/rules'
import { fixture, fixtureFiles } from '../../helpers/game-data'

const FILTERS = path.join(__dirname, '../../../../testing/fixtures/filters')
// 0.10.4a and 1.0.0 (the file the app downloads from 1.0's launch).
const ns2Texts = ['neversink2', 'neversink2-1.0'].flatMap(dir => fs.readdirSync(path.join(FILTERS, dir))
  .filter(f => f.endsWith('.filter.gz'))
  .map(f => zlib.gunzipSync(fs.readFileSync(path.join(FILTERS, dir, f))).toString('utf8')))
const NS2 = parseFilter(fs.readFileSync(path.join(FILTERS, 'neversink2-regular-trimmed.filter'), 'utf8'))

const rule = (cls: string): OwnRule => ({
  id: 1,
  name: 'r',
  on: true,
  visibility: 'Show',
  patch: {},
  conditions: [{ key: 'Class', op: '==', count: null, values: [cls] }]
})

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
})

describe('PoE 2 item classes', () => {
  afterEach(() => { vi.useRealTimers() })

  it("passes every class NeverSink's PoE 2 filters name, at every strictness", () => {
    expect(ns2Texts.length).toBeGreaterThanOrEqual(14)
    // 1.0's shield classes pass from its launch.
    vi.useFakeTimers({ toFake: ['Date'] })
    vi.setSystemTime(Date.UTC(2026, 11, 11, 19))
    const classes = new Set<string>()
    for (const text of ns2Texts) {
      for (const line of text.split(/\r?\n/)) {
        const m = /^\s*Class\b(.*)$/.exec(line)
        if (m) for (const v of m[1].matchAll(/"([^"]+)"/g)) classes.add(v[1])
      }
    }
    expect(classes.size).toBeGreaterThan(30)
    // With no filter to vouch for them: the known set alone.
    const check = poe2NameCheck(null)
    expect([...classes].filter(c => !check('Class', c))).toEqual([])
  })

  it("passes every real PoE 2 item copy's Item Class", () => {
    // From 1.0's launch: NormalShield.txt carries its 1.0 class, Targes.
    vi.useFakeTimers({ toFake: ['Date'] })
    vi.setSystemTime(Date.UTC(2026, 11, 11, 19))
    const check = poe2NameCheck(null)
    const classes = fixtureFiles('poe2', '.txt')
      .map(f => /^Item Class: (.+)$/m.exec(fixture(`poe2/${f}`))?.[1])
      .filter((c): c is string => Boolean(c))
    expect(classes.length).toBeGreaterThan(40)
    expect(classes.filter(c => !check('Class', c))).toEqual([])
    vi.useRealTimers()
    for (const c of ['Flails', 'Uncut Skill Gems', 'Expedition Logbooks', 'Charms', 'Waystones', 'Tablet']) {
      expect(KNOWN_CLASSES2.has(c)).toBe(true)
    }
  })

  it("holds back 1.0's shield classes until it launches", () => {
    vi.useFakeTimers({ toFake: ['Date'] })
    const check = poe2NameCheck(NS2)
    const shields = ['Tower Shields', 'Crest Shields', 'Targes']
    vi.setSystemTime(Date.UTC(2026, 11, 11, 18, 59))
    expect(shields.filter(v => check('Class', v))).toEqual([])
    vi.setSystemTime(Date.UTC(2026, 11, 11, 19))
    expect(shields.filter(v => check('Class', v))).toEqual(shields)
  })

  it('holds back a rule with a class PoE 2 does not have, with the base warning', () => {
    const check = poe2NameCheck(NS2)
    expect(ruleProblem(rule('Flails'), check, POE2_CONDITION_KINDS)).toBeNull()
    expect(ruleProblem(rule('Flail'), check, POE2_CONDITION_KINDS)).toBe("The game doesn't know Flail: check the item class")
    // PoE 1 only classes are unknown in PoE 2.
    expect(check('Class', 'Divination Cards')).toBe(false)
    expect(ruleBlocks([rule('Flail')], check, POE2_CONDITION_KINDS)).toEqual([])
  })

  it('keeps a substring class and the weapon classes not dropping yet', () => {
    const check = poe2NameCheck(NS2)
    const loose: OwnRule = { ...rule('Flasks'), conditions: [{ key: 'Class', op: '', count: null, values: ['Flasks'] }] }
    expect(ruleProblem(loose, check, POE2_CONDITION_KINDS)).toBeNull()
    for (const cls of ['Daggers', 'Claws', 'One Hand Swords', 'Two Hand Axes']) expect(ruleProblem(rule(cls), check, POE2_CONDITION_KINDS)).toBeNull()
  })

  it('leaves the rule out of the written filter, keeps a real one', () => {
    const s = defaultPoe2Loot()
    s.rules = [{ ...rule('Flail'), id: 1, name: 'bad' }, { ...rule('Uncut Skill Gems'), id: 2, name: 'good' }]
    const text = serializeFilter(applyEdits2(NS2, s), [])
    expect(text).not.toContain('"Flail"')
    expect(text).toContain('"Uncut Skill Gems"')
  })

  it("doesn't let an own rule's misspelt class vouch for itself", () => {
    const s = defaultPoe2Loot()
    s.rules = [{ ...rule('Flail'), id: 1, name: 'bad' }]
    const doc = applyEdits2(NS2, s)
    const withBlock = { ...doc, blocks: [...doc.blocks, { ...ruleBlocks([rule('Flail')])[0] }] }
    expect(poe2NameCheck(withBlock)('Class', 'Flail')).toBe(false)
  })

  it("leaves PoE 1's class check as it was: classes only warned about", () => {
    const check = nameCheck(null)
    expect(check.classes).toBeUndefined()
    expect(ruleProblem(rule('Made Up Class'), check)).toBeNull()
  })
})
