// The list of changes you can step back and forward through.
import { describe, it, expect } from 'vitest'
import { TIMELINE_MAX_CHARS, TIMELINE_MERGE_MS, TIMELINE_SIZE, changedParts, describePatch, describeStep, emptyTimeline, normalizeTimeline, observe, settingsAt } from '@/web/woke/loot-filter/timeline'
import type { Settings, Timeline } from '@/web/woke/loot-filter/timeline'
import type { FilterEdit } from '@/web/woke/loot-filter/edits'
import { defaultPresets } from '@/web/woke/loot-filter/presets'
import type { Presets } from '@/web/woke/loot-filter/presets'
import { newRule } from '@/web/woke/loot-filter/rules'

function settings (over: Partial<Settings> = {}): Settings {
  return { edits: [], rules: [], presets: defaultPresets(), ...over }
}

function withPresets (edit: (p: Presets) => void): Settings {
  const presets = defaultPresets()
  edit(presets)
  return settings({ presets })
}

const hide = (id: number, tier = 't1'): FilterEdit => ({ id, kind: 'visibility', type: 'currency', tier, visibility: 'Hide' })

// Walks a timeline through a list of settings.
function walk (list: Settings[]): Timeline {
  let t = emptyTimeline()
  for (let i = 1; i < list.length; i++) t = observe(t, list[i - 1], list[i], `step ${i}`, i)
  return t
}

describe('steps', () => {
  const a = settings()
  const b = settings({ edits: [hide(1)] })
  const c = settings({ edits: [hide(1), hide(2, 't2')] })

  it('adds a step for each change, keeping only what changed', () => {
    const t = walk([a, b, c])
    expect(t.at).toBe(2)
    expect(Object.keys(t.steps[0].before)).toEqual(['edits'])
    expect(t.steps[1].after.edits).toHaveLength(2)
  })

  it('adds nothing when nothing changed', () => {
    expect(observe(emptyTimeline(), a, settings(), 'x')).toEqual(emptyTimeline())
  })

  it('an Undo note taking the last change back moves the pointer, not the list', () => {
    const t = observe(walk([a, b, c]), c, b, 'undo')
    expect(t.steps).toHaveLength(2)
    expect(t.at).toBe(1)
  })

  it('doing the undone change again counts as a redo', () => {
    const undone = observe(walk([a, b, c]), c, b, 'undo')
    const t = observe(undone, b, c, 'again')
    expect(t.steps).toHaveLength(2)
    expect(t.at).toBe(2)
  })

  it('a new change after an undo drops what was undone', () => {
    const undone = observe(walk([a, b, c]), c, b, 'undo')
    const d = settings({ edits: [hide(1), hide(3, 't3')] })
    const t = observe(undone, b, d, 'new')
    expect(t.steps.map(s => s.label)).toEqual(['step 1', 'new'])
    expect(t.at).toBe(2)
  })

  it('keeps the newest steps only', () => {
    let t = emptyTimeline()
    let prev = settings()
    for (let i = 1; i <= TIMELINE_SIZE + 5; i++) {
      const next = settings({ edits: [hide(i)] })
      t = observe(t, prev, next, `s${i}`)
      prev = next
    }
    expect(t.steps).toHaveLength(TIMELINE_SIZE)
    expect(t.at).toBe(TIMELINE_SIZE)
    expect(t.steps[TIMELINE_SIZE - 1].label).toBe(`s${TIMELINE_SIZE + 5}`)
  })

  it('a step does not change when the settings are edited later', () => {
    const edits = [hide(1)]
    const t = observe(emptyTimeline(), settings(), settings({ edits }), 'x')
    edits[0].type = 'changed'
    expect((t.steps[0].after.edits as FilterEdit[])[0].type).toBe('currency')
  })
})

describe('going to a point', () => {
  const a = settings()
  const b = settings({ edits: [hide(1)] })
  const mine = newRule(1, 1)
  const c = settings({ edits: [hide(1)], rules: [mine] })
  const d = settings({ edits: [hide(1), hide(2)], rules: [mine] })
  const t = walk([a, b, c, d])

  it('back one step restores that step only', () => {
    expect(settingsAt(t, 2)).toEqual({ edits: c.edits })
  })

  it('back several restores every part they touched', () => {
    expect(settingsAt(t, 1)).toEqual({ edits: b.edits, rules: [] })
    expect(settingsAt(t, 0)).toEqual({ edits: [], rules: [] })
  })

  it('forward again ends where it was', () => {
    const back = { ...t, at: 0 }
    expect(settingsAt(back, 3)).toEqual({ edits: d.edits, rules: d.rules })
    expect(settingsAt(back, 1)).toEqual({ edits: b.edits })
  })

  it('here is no change', () => {
    expect(settingsAt(t, t.at)).toEqual({})
  })

  it('walking every step back and forward gives the same settings', () => {
    const apply = (s: Settings, part: Partial<Settings>) => ({ ...s, ...part })
    let now = d
    let at = t.at
    for (const target of [0, 2, 1, 3, 0, 3]) {
      now = apply(now, settingsAt({ ...t, at }, target))
      at = target
      expect(now.edits).toEqual([a, b, c, d][target].edits)
      expect(now.rules).toEqual([a, b, c, d][target].rules)
    }
  })
})

describe('in words', () => {
  it('says the values before and after', () => {
    expect(describePatch({ fontSize: 45 }, { fontSize: 40 })).toBe('font size 40 → 45')
    expect(describePatch({ text: [1, 2, 3, 255], border: null }, { text: [4, 5, 6, 255], border: [1, 1, 1, 255] })).toBe('text colour 4 5 6 → 1 2 3, border 1 1 1 → none')
    expect(describePatch({ effect: { color: 'Red', temp: false } }, {})).toBe('beam none → Red')
    expect(describePatch({ fontSize: 40 }, { fontSize: 40 })).toBe('')
  })

  it('a restyle says what it was, from the filter or your last change', () => {
    const edit = (patch: object, id = 1): FilterEdit => ({ id, kind: 'style', type: 'currency', tier: 't1exalted', patch })
    const look = () => ({ fontSize: 40 })
    expect(describeStep(settings(), settings({ edits: [edit({ fontSize: 45 })] }), look)).toBe('General currency › Tier 1: font size 40 → 45')
    expect(describeStep(settings({ edits: [edit({ fontSize: 45 })] }), settings({ edits: [edit({ fontSize: 42 })] }), look)).toBe('General currency › Tier 1: font size 45 → 42')
  })

  it('says what each kind of change was', () => {
    expect(describeStep(settings(), settings({ edits: [{ id: 1, kind: 'move', type: 'currency', base: 'Divine Orb', from: 't2divine', to: 't1exalted' }] }))).toContain('Divine Orb')
    expect(describeStep(settings({ edits: [hide(1)] }), settings())).toMatch(/^Took back/)
    expect(describeStep(settings({ edits: [hide(1), hide(2)] }), settings())).toBe('Took back Hide General currency › Tier 1 and Hide General currency › Tier 1')
    const rule = newRule(1, 1)
    expect(describeStep(settings(), settings({ rules: [rule] }))).toBe('New rule: My rule 1')
    expect(describeStep(settings({ rules: [rule] }), settings())).toBe('Deleted rule: My rule 1')
    expect(describeStep(settings({ rules: [rule] }), settings({ rules: [{ ...rule, on: false }] }))).toBe('Changed rule: My rule 1')
    const on = defaultPresets()
    on.quiet.on = true
    expect(describeStep(settings(), settings({ presets: on }))).toBe('Preset: quiet mode on')
  })

  it('names one currency item and its own Show it, not just currency weights', () => {
    const cur = (items: Record<string, object>) => {
      const p = defaultPresets()
      p.currency.on = true
      p.currency.items = items as typeof p.currency.items
      return settings({ presets: p })
    }
    expect(describeStep(cur({}), cur({ 'Omen of Amelioration': { supply: 1 } }))).toBe('Omen of Amelioration: Always show')
    expect(describeStep(cur({}), cur({ 'Omen of Amelioration': { step: 0 } }))).toBe('Omen of Amelioration: Always hide')
    expect(describeStep(cur({ 'Omen of Amelioration': { step: 0 } }), cur({}))).toBe('Omen of Amelioration: Show it back to its default')
    expect(describeStep(cur({}), cur({ 'Omen of Amelioration': { price: 5 } }))).toBe('Omen of Amelioration: changed its own settings')
    expect(describeStep(cur({}), cur({ A: { step: 0 }, B: { step: 0 } }))).toBe('Changed currency weights')
    const line = cur({})
    line.presets.currency.line = 3
    expect(describeStep(cur({}), line)).toBe('Changed currency weights')
  })

  it('names a move on Base ranks', () => {
    const step = (change: (p: ReturnType<typeof defaultPresets>) => void) => { const p = defaultPresets(); change(p); return describeStep(settings(), settings({ presets: p })) }
    expect(step(p => { p.gear.moves = { 'Vaal Regalia': 'none' }; p.weights.ranks = { 'Vaal Regalia': 'r0' } })).toBe('Changed base ranks')
    expect(step(p => { p.weights.bases = { 'Vaal Regalia': 'never' } })).toBe('Changed base ranks')
    expect(step(p => { p.weights.on = !p.weights.on })).toMatch(/^Rare weights (on|off)$/)
    expect(step(p => { p.weights.on = defaultPresets().weights.on; p.weights.need++; p.weights.ranks = { 'Vaal Regalia': 'r0' } })).not.toBe('Changed base ranks')
  })

  it('a change that touches several parts names each', () => {
    const s = settings({ edits: [hide(1)], rules: [newRule(1, 1)] })
    expect(changedParts(settings(), s)).toEqual(['edits', 'rules'])
    expect(describeStep(settings(), s)).toBe('Hide General currency › Tier 1; New rule: My rule 1')
  })
})

describe('what a step records', () => {
  it('an undo that came with another change is a new step, so nothing is lost', () => {
    const a = settings()
    const b = settings({ edits: [hide(1)] })
    const t = walk([a, b])
    const also = settings({ rules: [newRule(1, 1)] })
    const next = observe(t, b, also, 'both')
    expect(next.steps).toHaveLength(2)
    expect(next.at).toBe(2)
  })

  it('drops the oldest steps when they get too big to save', () => {
    const moves = (n: number) => Array.from({ length: 1500 }, (_, i): FilterEdit => ({ id: i + 1, kind: 'move', type: 'currency', base: `Item number ${i}`, from: 't1', to: `t${n}` }))
    let t = emptyTimeline()
    let prev = settings()
    for (let i = 0; i < 20; i++) {
      const next = settings({ edits: moves(i) })
      t = observe(t, prev, next, 's', i + 1)
      prev = next
    }
    expect(JSON.stringify(t.steps).length).toBeLessThanOrEqual(TIMELINE_MAX_CHARS)
    // As many of the newest as fit: one more would go over.
    const older = JSON.stringify(observe({ steps: [], at: 0 }, settings({ edits: moves(98) }), settings({ edits: moves(99) }), 's', 0).steps[0]).length
    expect(JSON.stringify(t.steps).length + older + 1).toBeGreaterThan(TIMELINE_MAX_CHARS)
    expect(t.at).toBe(t.steps.length)
    expect(t.steps.length).toBeGreaterThan(0)
  })

  it('reads the game default for what a rule leaves unset', () => {
    const e: FilterEdit = { id: 1, kind: 'style', type: 'c', tier: 't1', patch: { fontSize: 45 } }
    expect(describeStep(settings(), settings({ edits: [e] }))).toContain('font size 32 → 45')
  })
})

describe('a saved timeline', () => {
  it.each([
    ['edits that are not a list', { edits: 'x' }],
    ['a broken edit', { edits: [{ id: 1, kind: 'style', type: 'c', tier: 't' }] }],
    ['a rule with a broken look', { rules: [{ id: 1, conditions: [], patch: { text: 'red' } }] }]
  ])('starts over on %s, so going back can\'t break the filter', (_name, before) => {
    expect(normalizeTimeline({ steps: [{ ts: 1, label: 'x', before, after: {} }], at: 1 })).toEqual(emptyTimeline())
  })

  it('reads back, and a damaged one starts over', () => {
    const good = walk([settings(), settings({ edits: [hide(1)] })])
    expect(normalizeTimeline(JSON.parse(JSON.stringify(good)))).toEqual(good)
    expect(normalizeTimeline(undefined)).toEqual(emptyTimeline())
    expect(normalizeTimeline({ steps: 'x' })).toEqual(emptyTimeline())
    expect(normalizeTimeline({ steps: [{ ts: 1 }, ...good.steps], at: 99 }).at).toBe(1)
  })

  // From when the editor still moved items between tiers by price.
  it('drops steps that only moved items by price, and Undo keeps its place', () => {
    const [mine] = walk([settings(), settings({ edits: [hide(1)] })]).steps
    const priced = { ts: 2, label: 'Prices moved X', before: { moves: [], locks: [] }, after: { moves: [{ type: 'c', base: 'X', from: 'a', to: 'b', chaos: 1 }], locks: ['c|X'] } }
    expect(normalizeTimeline({ steps: [mine, priced], at: 2 })).toEqual({ steps: [mine], at: 1 })
    expect(normalizeTimeline({ steps: [mine, priced], at: 1 })).toEqual({ steps: [mine], at: 1 })
    // One that changed a setting too keeps that part, and still undoes it.
    const both = { ...mine, before: { ...mine.before, moves: [] }, after: { ...mine.after, moves: priced.after.moves } }
    const t = normalizeTimeline({ steps: [both], at: 1 })
    expect(settingsAt(t, 0)).toMatchObject({ edits: [] })
  })

  // The app marks the old presets as carried over when the Loot tab first
  // opens: History listed it as "rcmig · shows By price estimate → 2".
  describe('the Loot tab\'s own mark', () => {
    const marked = (on: boolean, line = 0.2): Settings => {
      const s = settings()
      s.presets.currency.on = true
      s.presets.currency.line = line
      if (on) (s.presets.currency.catMode as Record<string, unknown>).rcmig = 2
      return s
    }
    const step = (ts: number, before: Settings, after: Settings) => ({ ts, label: 'Changed currency weights', before: { presets: before.presets }, after: { presets: after.presets } })

    it('is not a step', () => {
      const t = walk([marked(false, 1), marked(false), marked(true)])
      expect(t.steps).toHaveLength(1)
      // A value put back by hand under the mark isn't the unmarked settings:
      // it gets its own step, never read as an undo.
      expect(observe(t, marked(true), marked(true, 1), 'x')).toMatchObject({ at: 2 })
    })

    it('with a real change it is one', () => {
      expect(walk([marked(false), marked(true, 2)]).steps).toHaveLength(1)
    })

    it('goes from a history saved with it, and Undo keeps its place', () => {
      const saved = { steps: [step(1, marked(false, 1), marked(false)), step(2, marked(false), marked(true)), step(3, marked(true), marked(true, 5))], at: 3 }
      const t = normalizeTimeline(JSON.parse(JSON.stringify(saved)))
      expect(t.steps.map(s => s.ts)).toEqual([1, 3])
      expect(t.at).toBe(2)
      expect(settingsAt(t, 1).presets?.currency.line).toBe(0.2)
      expect(settingsAt(t, 0).presets?.currency.line).toBe(1)
      expect(normalizeTimeline({ ...saved, at: 2 }).at).toBe(1)
      expect(normalizeTimeline({ ...saved, at: 1 }).at).toBe(1)
    })
  })
})

describe('observe merges a quick burst on one control', () => {
  it('never merges two clicks on a list of steps turned off', () => {
    const off = (xs: number[]) => withPresets(p => { p.currency.offBy = { all: xs } })
    let t = observe(emptyTimeline(), off([1, 3]), off([3]), 'a', 1000)
    t = observe(t, off([3]), off([2, 3]), 'b', 1100)
    expect(t.steps).toHaveLength(2)
  })

  const at = (line: number) => withPresets(p => { p.currency.line = line })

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
    const other = withPresets(p => { p.currency.line = 0.4; p.currency.mapFrom = 3 })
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
