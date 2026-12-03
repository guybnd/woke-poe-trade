import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { readSections, sectionsOf, stepName } from '@/web/woke/loot-filter/poe2/sections'
import { matchItem2, itemFacts2 } from '@/web/woke/loot-filter/poe2/match'
import { applyEdits2, defaultPoe2Loot, editsSig, normalizePoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { homeStep, stepItems } from '@/web/woke/loot-filter/poe2/store'
import { priceLayout, priceText } from '@/web/woke/loot-filter/poe2/price-ruler'
import { loot2Fix, loot2Verdict } from '@/web/woke/loot-filter/poe2/verdict'
import type { Loot2Fix } from '@/web/woke/loot-filter/poe2/verdict'

const TEXT = fs.readFileSync(path.join(__dirname, '../../../testing/fixtures/filters/neversink2-regular-trimmed.filter'), 'utf8')
const doc = parseFilter(TEXT)

const currency = (name: string) => itemFacts2([
  'Item Class: Stackable Currency', 'Rarity: Currency', name, '--------', 'Stack Size: 1/20'
].join('\n'), null)

const waystone = (tier: number, extra: string[] = []) => itemFacts2([
  'Item Class: Waystones', 'Rarity: Normal', `Waystone (Tier ${tier})`, '--------', `Waystone Tier: ${tier}`, '--------', 'Item Level: 80', ...extra
].join('\n'), null)

describe('PoE 2 loot filter', () => {
  it('reads NeverSink\'s PoE 2 header and groups', () => {
    expect(doc.isNeverSink).toBe(true)
    expect(doc.strictness).toBe('1-REGULAR')
    const secs = readSections(doc)
    const cur = secs.find(s => s.type === 'currency')!
    expect(cur.cls).toBe('currency')
    expect(cur.steps.map(s => s.name).slice(0, 6)).toEqual(['S', 'A', 'B', 'C', 'D', 'E'])
    expect(sectionsOf(secs, 'waystones').length).toBeGreaterThan(0)
    expect(sectionsOf(secs, 'socketables')[0].type).toBe('sockets->general')
    expect(sectionsOf(secs, 'gold')[0].steps.length).toBeGreaterThan(3)
  })

  it('names waystone and gold steps', () => {
    expect(stepName('waystone_t15')).toBe('Tier 15')
    expect(stepName('stack2lvl')).toBe('Pile 2, levelling')
    expect(stepName('exhide')).toBe('Hidden')
  })

  it('writes the file back unchanged with no edits', () => {
    expect(serializeFilter(applyEdits2(doc, defaultPoe2Loot()))).toBe(serializeFilter(doc))
  })

  it('finds the rule for currency and waystones (Alt+F)', () => {
    const m = matchItem2(doc, currency('Divine Orb'))
    expect(m.final?.block.type).toBe('currency')
    expect(m.final?.block.tier).toBe('s')
    expect(m.visibility).toBe('Show')
    const w = matchItem2(doc, waystone(9))
    expect(w.final?.block.type).toBe('waystones')
    expect(w.final?.block.tier).toBe('waystone_t9')
  })

  it('rune sockets count, with no PoE 1 colours', () => {
    const f = itemFacts2(['Item Class: Body Armours', 'Rarity: Rare', 'Doom Shell', 'Expert Plate', '--------', 'Sockets: S S '].join('\n'), null)
    expect(f.socketCount).toBe(2)
    expect(f.socketGroups).toBeUndefined()
  })

  it('hides a step and moves an item between steps', () => {
    const state = defaultPoe2Loot()
    state.vis['currency|c'] = 'Hide'
    state.moves.push({ type: 'currency', base: 'Exalted Orb', to: 'a' })
    const out = applyEdits2(doc, state)
    expect(matchItem2(out, currency('Orb of Alchemy')).visibility).toBe('Hide')
    const ex = matchItem2(out, currency('Exalted Orb'))
    expect(ex.final?.block.tier).toBe('a')
    expect(ex.visibility).toBe('Show')
    const secs = readSections(out)
    expect(homeStep(secs, 'currency', 'Exalted Orb')?.tier).toBe('a')
    // The hidden catch-all still lists it, but doesn't show it as its own.
    const cur = secs.find(s => s.type === 'currency')!
    expect(stepItems(cur, cur.steps.find(s => s.tier === 'exhide')!)).not.toContain('Exalted Orb')
    // The source doc is untouched.
    expect(matchItem2(doc, currency('Exalted Orb')).final?.block.tier).toBe('c')
    // And the file says so.
    const text = serializeFilter(out)
    expect(parseFilter(text).blocks.find(b => b.type === 'currency' && b.tier === 'c')?.visibility).toBe('Hide')
  })

  it('moving down takes the item out of the steps above only', () => {
    const state = defaultPoe2Loot()
    state.moves.push({ type: 'currency', base: 'Chaos Orb', to: 'd' })
    const out = applyEdits2(doc, state)
    expect(matchItem2(out, currency('Chaos Orb')).final?.block.tier).toBe('d')
  })

  it('keeps edits sane from a broken config', () => {
    const s = normalizePoe2Loot({ ns: { level: 99, style: 3 }, vis: { a: 'Show', b: 'nope' }, moves: [{ type: 'x' }], output: 'evil.exe' })
    expect(s.ns.level).toBe(1)
    expect(s.ns.style).toBe('')
    expect(s.vis).toEqual({ a: 'Show' })
    expect(s.moves).toEqual([])
    expect(s.output).toBe('NeverSink 2 (woke).filter')
    expect(editsSig(s)).toBe(editsSig(normalizePoe2Loot(JSON.parse(JSON.stringify(s)))))
  })
})

describe('PoE 2 filter chip Fix (pick A)', () => {
  type State = ReturnType<typeof defaultPoe2Loot>
  const withFix = (state: State, fix: Loot2Fix): State => {
    const next = { ...state, vis: { ...state.vis }, moves: [...state.moves] }
    if (fix.kind === 'move') next.moves = [...next.moves.filter(m => !(m.type === fix.type && m.base === fix.base)), { type: fix.type, base: fix.base, to: fix.to }]
    else next.vis[fix.step.key] = fix.vis
    return next
  }
  const run = (state: State, name: string, keep = false, every?: string) => {
    const out = applyEdits2(doc, state)
    const m = matchItem2(out, currency(name))
    const fix = loot2Fix(m, readSections(out), {
      base: name,
      keep,
      every,
      visibilityWith: f => matchItem2(applyEdits2(doc, withFix(state, f)), currency(name)).visibility
    })
    return { v: loot2Verdict(m, readSections(out), false), fix }
  }

  it('Show it moves only the hidden item to the nearest shown step above', () => {
    const state = defaultPoe2Loot()
    state.vis['currency|c'] = 'Hide'
    const { v, fix } = run(state, 'Exalted Orb')
    expect(v?.label).toBe('Your filter hides this')
    expect(fix).toMatchObject({ kind: 'move', label: 'Show it', type: 'currency', base: 'Exalted Orb', to: 'b' })
    const after = applyEdits2(doc, withFix(state, fix!))
    expect(matchItem2(after, currency('Exalted Orb')).visibility).toBe('Show')
    // The rest of the hidden step stays hidden.
    expect(matchItem2(after, currency('Orb of Alchemy')).visibility).toBe('Hide')
  })

  it('Hide it moves a shown item to a hidden step; gear names the whole base', () => {
    const state = defaultPoe2Loot()
    const { v, fix } = run(state, 'Exalted Orb')
    expect(v?.tone).toBe('quiet')
    expect(fix).toMatchObject({ kind: 'move', label: 'Hide it', base: 'Exalted Orb' })
    const after = applyEdits2(doc, withFix(state, fix!))
    expect(matchItem2(after, currency('Exalted Orb')).visibility).toBe('Hide')
    expect(matchItem2(after, currency('Divine Orb')).visibility).toBe('Show')
    expect(run(state, 'Exalted Orb', false, 'unique').fix?.label).toBe('Hide every unique Exalted Orb')
  })

  it('never offers to hide an item worth keeping', () => {
    expect(run(defaultPoe2Loot(), 'Divine Orb', true).fix).toBeNull()
  })

  it('offers only a change that really turns the item', () => {
    const state = defaultPoe2Loot()
    state.vis['currency|c'] = 'Hide'
    const m = matchItem2(applyEdits2(doc, state), currency('Exalted Orb'))
    const secs = readSections(applyEdits2(doc, state))
    // Nothing would flip it: no fix at all.
    expect(loot2Fix(m, secs, { base: 'Exalted Orb', keep: false, visibilityWith: () => 'Hide' })).toBeNull()
    // The nearest step doesn't take it (its other conditions): the next one is tried.
    const tried: string[] = []
    const fix = loot2Fix(m, secs, {
      base: 'Exalted Orb',
      keep: false,
      visibilityWith: f => { tried.push(f.kind === 'move' ? f.to : 'vis'); return tried.length > 1 ? 'Show' : 'Hide' }
    })
    expect(tried.slice(0, 2)).toEqual(['b', 'a'])
    expect(fix).toMatchObject({ kind: 'move', to: 'a' })
  })

  it('an item its own step did not decide is never moved', () => {
    const state = defaultPoe2Loot()
    // Exalted Orb moved to "a": the "c" step no longer decides it.
    state.moves.push({ type: 'currency', base: 'Exalted Orb', to: 'a' })
    state.vis['currency|a'] = 'Hide'
    const out = applyEdits2(doc, state)
    const m = matchItem2(out, currency('Exalted Orb'))
    expect(m.final?.block.tier).toBe('a')
    const fix = loot2Fix(m, readSections(out), { base: 'Orb of Alchemy', keep: false, visibilityWith: () => 'Show' })
    expect(fix?.kind).toBe('vis')
  })
})

describe('PoE 2 rulers by price (pick B)', () => {
  it('gives middle steps room when prices climb evenly', () => {
    const l = priceLayout([1, 2, 4, 8, 16, 32])!
    const w = l.spans.map(s => s.b - s.a)
    expect(Math.max(...w) / Math.min(...w)).toBeLessThan(1.5)
  })

  it('stretches steps by price, worst first, with joins only between priced steps', () => {
    const l = priceLayout([1, 10, null, 1000])!
    expect(l.spans[0].a).toBe(0)
    expect(l.spans[3].b).toBe(100)
    for (let i = 1; i < 4; i++) expect(l.spans[i].a).toBeCloseTo(l.spans[i - 1].b)
    // Pricier steps take more room on a log line than an even split would give the cheap one.
    expect(l.spans.every(s => s.b > s.a)).toBe(true)
    expect(l.joins.length).toBe(1)
    expect(l.joins[0].chaos).toBeCloseTo(Math.sqrt(10))
    // A needle stays inside its own step, whatever its price says.
    for (const [chaos, step] of [[5, 1], [1.2, 1], [900, 0], [0.01, 3]] as const) {
      const x = l.xOf(chaos, step)
      expect(x).toBeGreaterThan(l.spans[step].a)
      expect(x).toBeLessThan(l.spans[step].b)
    }
  })

  it('keeps even stretches with fewer than two priced steps', () => {
    expect(priceLayout([null, 5, null])).toBeNull()
    expect(priceLayout([null, null])).toBeNull()
    // Prices this close say nothing an even split doesn't.
    expect(priceLayout([10, 10, 12, 15])).toBeNull()
  })

  it('never lets a step to the right read cheaper', () => {
    const l = priceLayout([50, 10, 100])!
    expect(l.spans.every(s => s.b >= s.a)).toBe(true)
    // Joins still name the steps' own prices.
    expect(l.joins[0].chaos).toBeCloseTo(Math.sqrt(50 * 10))
  })

  it('writes join prices in divines from a divine, else the small unit', () => {
    expect(priceText(300, 150, c => c / 10, 'ex')).toBe('2 div')
    expect(priceText(25, 150, c => c / 10, 'ex')).toBe('2.5 ex')
    expect(priceText(0.3, 150, c => c / 10, 'ex')).toBe('0.03 ex')
  })
})
