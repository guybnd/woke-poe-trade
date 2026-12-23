// The Changes tab's History in words, and repeats folded into one row.
import { describe, it, expect } from 'vitest'
import { changeText, historyRows, rowSummary, stepChanges } from '@/web/woke/loot-filter/history-words'
import { TIMELINE_MERGE_MS, emptyTimeline, observe } from '@/web/woke/loot-filter/timeline'
import type { Settings, TimelineStep } from '@/web/woke/loot-filter/timeline'
import { defaultPresets } from '@/web/woke/loot-filter/presets'
import type { Presets } from '@/web/woke/loot-filter/presets'

function settings (edit: (p: Presets) => void = () => {}): Settings {
  const presets = defaultPresets()
  edit(presets)
  return { edits: [], rules: [], presets, moves: [], locks: [] }
}
const texts = (b: Settings, a: Settings) => stepChanges(b, a).map(changeText)

describe('stepChanges', () => {
  it('names a section ruler step and both prices', () => {
    const b = settings(p => { p.currency.rulers = { essences: [0.2, 2.8, 10, 60, 200] } })
    const a = settings(p => { p.currency.rulers = { essences: [0.2, 3.5, 10, 60, 200] } })
    expect(texts(b, a)).toEqual(['Essences ruler · Normal 2.8c → 3.5c'])
  })

  it('a switch with no word of its own goes from on to off, not from none', () => {
    const b = settings()
    const a = settings(p => { p.currency.goldSound = false })
    expect(texts(b, a)).toEqual(['Loot tab · gold sound on → off'])
    expect(texts(a, b)).toEqual(['Loot tab · gold sound off → on'])
  })

  it('names an item and its price bias', () => {
    const b = settings()
    const a = settings(p => { p.currency.items = { 'Divine Orb': { mult: 1.25 } } })
    const cs = stepChanges(b, a)
    expect(cs.map(changeText)).toEqual(['Divine Orb · price bias 100% → 125%'])
    expect(cs[0].item).toBe('Divine Orb')
  })

  it('says each main ruler value, a section mode and a step turned off', () => {
    const b = settings()
    const a = settings(p => {
      p.currency.line = 0.5
      p.currency.catMode = { cards: 'always' }
      p.currency.offBy = { all: [1] }
    })
    expect(texts(b, a)).toEqual(expect.arrayContaining(['Main ruler · Small starts 0.2c → 0.5c', 'Every page steps · Small turned off']))
    expect(texts(b, a).some(t => /· shows By price estimate → Always show$/.test(t))).toBe(true)
  })

  it('says rare weight values', () => {
    const b = settings(p => { p.weights.need = 4 })
    const a = settings(p => { p.weights.need = 6; p.weights.mult.l6 = 80 })
    const t = texts(b, a)
    expect(t).toContain('Rare gear · Gear line (at Strict) +20 pts → +26 pts')
    expect(t.some(x => /^Rare gear · .* weight [+-]?\d+ pts → \+63 pts$/.test(x))).toBe(true)
  })

  it('says another preset by its name', () => {
    const b = settings()
    const a = settings(p => { p.cheapCurrency.on = !p.cheapCurrency.on })
    expect(texts(b, a)[0]).toMatch(/^Hide cheap currency · turned (on|off)$/)
  })

  it('names recipes and the Levelling page, never their saved keys', () => {
    const mode = (m: Record<string, unknown>) => settings(p => { p.currency.catMode = m as Presets['currency']['catMode'] })
    const t = texts(mode({ rcsix: 0, lvdef: 1 }), mode({ rcrgb: 1, lvgate: 0, lvon: 0, lvess: 0, 'lv:Orb of Chance': 0, rcmig: 2 }))
    expect(t).toEqual([
      'Orb of Chance · while levelling default → off',
      'Levelling · armour kept Armour → follows your build',
      'Levelling · low essences on → off',
      'Levelling · Loot looks apply Everywhere → Maps only',
      'Levelling · rules on → off',
      'R-G-B linked recipe · step By price → Small',
      '6 sockets recipe · step Off → By price'
    ])
    expect(t.join()).not.toMatch(/rc[a-z]|lv[a-z:]/)
  })

  it('reads a saved step that holds only the presets', () => {
    const b = settings()
    const a = settings(p => { p.currency.line = 1 })
    expect(stepChanges({ presets: b.presets }, { presets: a.presets }).map(changeText)).toEqual(['Main ruler · Small starts 0.2c → 1c'])
  })
})

describe('historyRows', () => {
  const at = (line: number) => settings(p => { p.currency.line = line })
  const step = (b: Settings, a: Settings, ts: number): TimelineStep => ({ ts, label: 'x', before: { presets: b.presets }, after: { presets: a.presets } })
  const changesOf = (s: TimelineStep) => stepChanges(s.before, s.after)

  it('folds steps in a row on the same control, first value to last', () => {
    const steps = [step(at(0.2), at(0.3), 1000), step(at(0.3), at(0.4), 60_000), step(at(0.4), at(0.5), 120_000)]
    const rows = historyRows(steps, changesOf)
    expect(rows).toHaveLength(1)
    expect(rows[0].count).toBe(3)
    expect(rows[0].n).toBe(2)
    expect(rowSummary(rows[0])).toBe('Main ruler · Small starts 0.2c → 0.5c')
    expect([...rows[0].trails.values()][0]).toEqual(['0.2c', '0.3c', '0.4c', '0.5c'])
  })

  it('keeps different controls, and the same one far apart, as their own rows, newest first', () => {
    const other = settings(p => { p.currency.line = 0.3; p.currency.mapFrom = 5 })
    const steps = [step(at(0.2), at(0.3), 1000), step(at(0.3), other, 2000), step(other, settings(p => { p.currency.line = 0.4; p.currency.mapFrom = 5 }), 3000 + 3_600_000)]
    const rows = historyRows(steps, changesOf)
    expect(rows.map(r => r.n)).toEqual([2, 1, 0])
    expect(rows.every(r => r.count === 1)).toBe(true)
  })
})

describe('historyRows keeps apart what folding would hide', () => {
  const step = (b: Settings, a: Settings, ts: number): TimelineStep => ({ ts, label: 'x', before: { presets: b.presets }, after: { presets: a.presets } })
  const changesOf = (s: TimelineStep) => stepChanges(s.before, s.after)
  const off = (xs: number[]) => settings(p => { p.currency.offBy = { all: xs } })
  const at = (line: number) => settings(p => { p.currency.line = line })

  it('never folds lines without a from and to', () => {
    const rows = historyRows([step(off([]), off([1]), 1000), step(off([1]), off([1, 2]), 2000)], changesOf)
    expect(rows).toHaveLength(2)
  })

  it('never folds across the undo point', () => {
    const steps = [step(at(0.2), at(0.3), 1000), step(at(0.3), at(0.4), 2000), step(at(0.4), at(0.5), 3000)]
    const rows = historyRows(steps, changesOf, 2)
    expect(rows.map(r => [r.first, r.n])).toEqual([[2, 2], [0, 1]])
  })
})

describe('observe merges a quick burst on one control', () => {
  it('never merges two clicks on a list of steps turned off', () => {
    const off = (xs: number[]) => settings(p => { p.currency.offBy = { all: xs } })
    let t = observe(emptyTimeline(), off([1, 3]), off([3]), 'a', 1000)
    t = observe(t, off([3]), off([2, 3]), 'b', 1100)
    expect(t.steps).toHaveLength(2)
  })

  const at = (line: number) => settings(p => { p.currency.line = line })

  it('grows the last step within the burst time', () => {
    let t = observe(emptyTimeline(), at(0.2), at(0.3), 'a', 1000)
    t = observe(t, at(0.3), at(0.4), 'b', 1000 + TIMELINE_MERGE_MS - 1)
    expect(t.steps).toHaveLength(1)
    expect(t.steps[0].before.presets!.currency.line).toBe(0.2)
    expect(t.steps[0].after.presets!.currency.line).toBe(0.4)
  })

  it('starts a new step after the burst time or on another control', () => {
    let t = observe(emptyTimeline(), at(0.2), at(0.3), 'a', 1000)
    t = observe(t, at(0.3), at(0.4), 'b', 1000 + TIMELINE_MERGE_MS)
    expect(t.steps).toHaveLength(2)
    const other = settings(p => { p.currency.line = 0.4; p.currency.mapFrom = 3 })
    t = observe(t, at(0.4), other, 'c', 1000 + TIMELINE_MERGE_MS + 10)
    expect(t.steps).toHaveLength(3)
  })

  it('still treats going back as an undo', () => {
    let t = observe(emptyTimeline(), at(0.2), at(0.3), 'a', 1000)
    t = observe(t, at(0.3), at(0.2), 'b', 1100)
    expect(t.steps).toHaveLength(1)
    expect(t.at).toBe(0)
  })
})
