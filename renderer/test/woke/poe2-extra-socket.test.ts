// PoE 2's Special row on Rare weights (Guy 2026-12-15): Extra socket, an
// exceptional base one socket over its class. PoE 1 never writes one.
import { describe, it, expect, beforeAll, afterAll } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { applyWeights, defaultWeights, filterBases, lookInGame, normalizeWeights, rowInGame, termsOf } from '@/web/woke/loot-filter/weights'
import { pastedRare } from '@/web/woke/loot-filter/weight-samples'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { WEIGHT_TYPE } from '@/web/woke/loot-filter/weight-settings'
import { oversocketBlocks2 } from '@/web/woke/loot-filter/own-base2'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { poe2ConditionOk } from '@/web/woke/loot-filter/game-conditions'
import { matchItem } from '@/web/woke/loot-filter/match'
import { setupPoe2Filter, teardownPoe2Filter, poe2Filter, verdict, drop } from '../helpers/poe2/poe2-filter'
import { neverSink } from '../helpers/neversink'
import { loadGameData } from '../helpers/game-data'

// An unidentified drop as PoE 2 copies it (fixtures/poe2 ArmourHighValueRareItem,
// unidentified).
const cuirass = (sockets: number, ilvl = 80, rarity = 'Rare') => [
  'Item Class: Body Armours', `Rarity: ${rarity}`, 'Soldier Cuirass', '--------',
  ...(sockets ? [`Sockets: ${Array(sockets).fill('S').join(' ')}`, '--------'] : []),
  `Item Level: ${ilvl}`, '--------', 'Unidentified'
]
const conds = (v: ReturnType<typeof verdict>) => (v.block?.conditions ?? []).map(c => `${c.key} ${c.op} ${c.values.join(' ')}`.replace(/\s+/g, ' '))

describe('PoE 2: Extra socket on Rare weights', () => {
  beforeAll(setupPoe2Filter, 120000)
  afterAll(teardownPoe2Filter)

  it('both rows are in the game; a saved config pins Extra socket and edges it first', () => {
    expect(rowInGame('xsock')).toBe(true)
    expect(lookInGame('xsock')).toBe(true)
    expect(defaultWeights().always).toContain('xsock')
    const old = normalizeWeights({ ...defaultWeights(), always: ['l6'], look: { border: ['qual', 'fract'], bg: ['score'], text: ['rarity'] }, v: 9 })
    expect(old.always).toEqual(['l6', 'xsock'])
    expect(old.look.border).toEqual(['xsock', 'qual', 'fract'])
    // Unpinned after that, it stays unpinned.
    expect(normalizeWeights({ ...old, always: [] }).always).toEqual([])
  })

  it("an extra socket is scored by the weights, red-edged; at ×1 and unpinned it's a plain base again", () => {
    const doc = poe2Filter()
    expect(validateFilter(doc)).toEqual([])
    const three = verdict(doc, cuirass(3), 80)
    expect(three.visibility).toBe('Show')
    expect(three.type).toBe(WEIGHT_TYPE)
    expect(conds(three)).toContain('Sockets >= 3')
    // The edge comes from its look rule (Continue) on the way.
    expect(matchItem(doc, drop(cuirass(3), 80)).actions.some(a => a.key === 'SetBorderColor' && a.args.slice(0, 3).join(' ') === '240 0 0')).toBe(true)
    // Its row decides: at ×1 and unpinned, it scores as the 2-socket one does.
    const flat = poe2Filter('3-STRICT', p => { p.weights.mult.xsock = 1; p.weights.always = [] })
    const plain = verdict(flat, cuirass(2), 80)
    expect(verdict(flat, cuirass(3), 80).visibility).toBe(plain.visibility)
    expect(conds(verdict(flat, cuirass(3), 80))).not.toContain('Sockets >= 3')
  })

  it('the fixed red rule keeps campaign drops and any class when the row is off', () => {
    const doc = poe2Filter()
    // Under the weights' item level (65): the fixed rule.
    expect(verdict(doc, cuirass(3, 40, 'Normal'), 40).tier).toBe('oversocket3')
    const identified = cuirass(3).filter(l => l !== 'Unidentified')
    expect(verdict(doc, identified, 80).tier).toBe('oversocket3')
    // Row turned off: the fixed rule takes every over-socketed drop again.
    const off = poe2Filter('3-STRICT', p => { p.weights.off = ['xsock'] })
    expect(verdict(off, cuirass(3), 80).tier).toBe('oversocket3')
    // Its blocks: gear classes under item level 65, Traps at any.
    const blocks = oversocketBlocks2({ classes: ['Body Armours', 'Helmets'], from: 65 })
    const text = blocks.map(b => b.conditions.map(c => `${c.key} ${c.values.join(' ')}`).join('; '))
    expect(text.some(t => /ItemLevel 65/.test(t) && /Body Armours/.test(t) && !/Traps/.test(t))).toBe(true)
    expect(text.some(t => /Traps/.test(t) && !/ItemLevel/.test(t))).toBe(true)
    // And identified rares: PoE 2's weights score unidentified ones only.
    expect(text.some(t => /Identified True/.test(t) && /Rarity Rare/.test(t) && /Body Armours/.test(t))).toBe(true)
    expect(oversocketBlocks2().every(b => !b.conditions.some(c => c.key === 'ItemLevel'))).toBe(true)
  })

  // Bug hunt 2026-12-15 (2): a corrupted socket can't be an exceptional
  // base's extra one (Alt+F says so). The pin's Small and the red edge
  // skipped the Corrupted check, so corrupted over-socketed gear showed.
  it('a corrupted over-socketed drop is not pinned or red-edged as Extra socket', () => {
    const corrupted = (n: number) => [...cuirass(n), '--------', 'Corrupted']
    for (const level of ['3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT']) {
      const doc = poe2Filter(level)
      const three = verdict(doc, corrupted(3), 80)
      expect(three.note).not.toMatch(/extra socket/)
      // Shown or hidden as the same drop with a socket fewer is.
      expect(three.visibility).toBe(verdict(doc, corrupted(2), 80).visibility)
      expect(matchItem(doc, drop(corrupted(3), 80)).actions.some(a => a.key === 'SetBorderColor' && a.args.slice(0, 3).join(' ') === '240 0 0')).toBe(false)
      // Not corrupted, it still is one.
      expect(verdict(doc, cuirass(3), 80).visibility).toBe('Show')
    }
    // Every Extra socket pin and edge rule says Corrupted False. Uniques have
    // their own corrupted extra-socket kind (×12, Guy 2026-12-17).
    const doc = poe2Filter('5-UBER-STRICT')
    const xs = doc.blocks.filter(b => !/exceptional unique/.test(b.comment ?? '')).filter(b => /extra socket/.test(b.comment ?? '') || b.actions.some(a => a.key === 'SetBorderColor' && a.args.slice(0, 3).join(' ') === '240 0 0' && b.conditions.some(c => c.key === 'Sockets')))
    expect(xs.length).toBeGreaterThan(0)
    expect(xs.filter(b => !b.conditions.some(c => c.key === 'Corrupted' && c.values[0] === 'False')).map(b => b.comment)).toEqual([])
  })

  it('a pasted over-socketed drop counts the row on the Alt+F card', () => {
    const doc = poe2Filter()
    const bases = filterBases(doc)
    const terms = (lines: string[]) => termsOf(pastedRare(itemFacts(lines.join('\n'), null), bases)!.it)
    expect(terms(cuirass(3))).toContain('xsock')
    expect(terms(cuirass(2))).not.toContain('xsock')
  })

  it('every Extra socket rule is one PoE 2 can load', () => {
    const doc = poe2Filter()
    const xs = doc.blocks.filter(b => b.type === WEIGHT_TYPE && /extra socket/.test(b.comment ?? ''))
    expect(xs.length).toBeGreaterThan(0)
    expect(xs.every(b => !b.disabled && b.conditions.every(poe2ConditionOk))).toBe(true)
  })
})

// An unidentified fractured bow (fixtures/poe2 FracturedItem, unidentified).
const bow = (fractured: boolean) => [
  'Item Class: Bows', 'Rarity: Rare', 'Obliterator Bow', '--------',
  'Sockets: S S', '--------', 'Item Level: 81', '--------', 'Unidentified',
  ...(fractured ? ['--------', 'Fractured Item'] : [])
]

describe('PoE 2: Fractured on Rare weights (FracturedItem loads in game, Guy 2026-12-15)', () => {
  beforeAll(setupPoe2Filter, 120000)
  afterAll(teardownPoe2Filter)

  it('the row and its look are in the game, and its rules stay on', () => {
    expect(rowInGame('fract')).toBe(true)
    expect(lookInGame('fract')).toBe(true)
    const doc = poe2Filter()
    const fr = doc.blocks.filter(b => b.conditions.some(c => c.key === 'FracturedItem'))
    expect(fr.length).toBeGreaterThan(0)
    expect(fr.every(b => !b.disabled && b.conditions.every(poe2ConditionOk))).toBe(true)
    expect(validateFilter(doc)).toEqual([])
  })

  it('a fractured rare scores its row and gets the white edge; a plain one does not', () => {
    const doc = poe2Filter()
    const v = verdict(doc, bow(true), 81)
    expect(v).toMatchObject({ visibility: 'Show', type: WEIGHT_TYPE })
    expect(v.note).toMatch(/fractured/)
    expect(conds(v)).toContain('FracturedItem True')
    expect(matchItem(doc, drop(bow(true), 81)).actions.some(a => a.key === 'SetBorderColor' && a.args.slice(0, 3).join(' ') === '255 255 255')).toBe(true)
    expect(verdict(doc, bow(false), 81).note).not.toMatch(/fractured/)
  })
})

describe('PoE 1: no Extra socket', () => {
  beforeAll(loadGameData, 60000)

  it('writes no Extra socket rule, even with the pin on', () => {
    lootGame.value = 'poe1'
    expect(rowInGame('xsock')).toBe(false)
    expect(lookInGame('xsock')).toBe(false)
    expect(rowInGame('fract')).toBe(true)
    const doc = parseFilter(neverSink('2-SEMI-STRICT'))
    const w = { ...defaultWeights(), on: true }
    expect(w.always).toContain('xsock')
    const out = applyWeights(doc, w, filterBases(doc))!
    const socketRules = out.blocks.filter(b => b.conditions.some(c => c.key === 'Sockets') && b.conditions.some(c => c.key === 'Class' && c.values.includes('Bucklers')))
    expect(socketRules).toEqual([])
    expect(out.blocks.some(b => b.conditions.some(c => c.key === 'FracturedItem'))).toBe(true)
    expect(validateFilter(doc)).toEqual([])
  })
})
