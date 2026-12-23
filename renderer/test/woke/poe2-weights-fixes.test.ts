// Bug hunt 2026-12-15, group B: PoE 2's own rare weight defaults reach saved
// configs (4), and an older copy taken back (a timeline step, a profile, a
// share code) keeps Rare weights off and Extra socket unpinned (16).
import { afterEach, describe, expect, it } from 'vitest'
import { GEAR_NEED_DEFAULT, defaultWeights, lineOf, normalizeWeights, WEIGHT_ROWS } from '@/web/woke/loot-filter/weight-settings'
import type { WeightSettings } from '@/web/woke/loot-filter/weight-settings'
import type { WeightKey } from '@/web/woke/loot-filter/weights'
import { defaultPresets, normalizePresets } from '@/web/woke/loot-filter/presets'
import { initLootFilterWidget, normalizeLootFilterWidget } from '@/web/woke/loot-filter/widget'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { addProfile, switchProfileData } from '@/web/woke/loot-filter/profiles'
import { decodeChanges, encodeChanges } from '@/web/woke/loot-filter/share'
import { lootGame } from '@/web/woke/loot-filter/loot-game'

afterEach(() => { lootGame.value = 'poe1' })

const POE1_DFLT = Object.fromEntries(WEIGHT_ROWS.map(r => [r.key, r.dflt])) as Record<WeightKey, number>
// The rows PoE 2 has its own default for, with PoE 2's.
const POE2_ROWS: Partial<Record<WeightKey, number>> = { wn: 0.5, mt2: 2, mt3: 3, mt4: 6, mt5: 8, i68: 0.5743, i75: 0.7071, i86: 2, r1: 5.278, r2: 2.828, r3: 1.2 }
const KEYS = Object.keys(POE2_ROWS) as WeightKey[]
const pick = (m: Record<WeightKey, number>) => Object.fromEntries(KEYS.map(k => [k, m[k]]))

// A config saved by 1.330.x before this fix: every row at PoE 1's default, v10.
const savedV10 = (over: Partial<Record<WeightKey, number>> = {}): Partial<WeightSettings> => ({ ...defaultWeights(), on: true, mult: { ...POE1_DFLT, ...over }, v: 10 })

describe('(4) PoE 2: a saved config takes PoE 2\'s rare weight defaults, once', () => {
  it('PoE 2: rows still at PoE 1\'s default move; a changed one stays', () => {
    lootGame.value = 'poe2'
    expect(pick(defaultWeights().mult)).toEqual(POE2_ROWS)
    const w = normalizeWeights(savedV10({ r1: 10 }))
    // Every row PoE 2 has its own for, but the one the player changed.
    expect(pick(w.mult)).toEqual({ ...POE2_ROWS, r1: 10 })
    // Rows PoE 2 has no own default for are left as saved.
    expect(w.mult.big).toBe(POE1_DFLT.big)
    expect(w.mult.t3).toBe(POE1_DFLT.t3)
    // Once: a config already on v11 keeps PoE 1's number if that's what it says.
    expect(normalizeWeights({ ...w, mult: { ...w.mult, r1: POE1_DFLT.r1 } }).mult.r1).toBe(POE1_DFLT.r1)
  })

  it('PoE 1: nothing moves', () => {
    lootGame.value = 'poe1'
    const w = normalizeWeights(savedV10())
    expect(w.mult).toEqual(POE1_DFLT)
  })
})

// What 1.330.x saved before Rare weights was on for everyone: weights off,
// nothing pinned, no Extra socket edge (v8).
const oldWeights = (): Partial<WeightSettings> => ({ ...defaultWeights(), on: false, always: [], look: { border: ['qual', 'fract'], bg: ['score'], text: ['rarity'] }, v: 8 })
const offAndUnpinned = (w: WeightSettings) => ({ on: w.on, xsockPinned: w.always.includes('xsock'), xsockEdge: w.look.border.includes('xsock') })

for (const game of ['poe1', 'poe2'] as const) {
  describe(`(16) ${game}: an older copy taken back keeps weights off and Extra socket unpinned`, () => {
    it('the saved config still gets the once-only switches', () => {
      lootGame.value = game
      expect(offAndUnpinned(normalizeWeights(oldWeights()))).toEqual({ on: true, xsockPinned: true, xsockEdge: true })
    })

    it('a timeline step or an Alt+F card\'s Undo (normalizePresets, restored)', () => {
      lootGame.value = game
      const p = normalizePresets({ ...defaultPresets(), weights: oldWeights() as WeightSettings }, { restored: true })
      expect(offAndUnpinned(p.weights)).toEqual({ on: false, xsockPinned: false, xsockEdge: false })
    })

    it('switching to a profile stored before the update', () => {
      lootGame.value = game
      const w = { wmId: 3, wmType: 'woke-loot-filter', wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [] } as unknown as LootFilterWidget
      initLootFilterWidget(w)
      normalizeLootFilterWidget(w)
      const old = addProfile(w, 'Old', 'copy')
      old.data!.presets = { ...defaultPresets(), weights: oldWeights() as WeightSettings }
      expect(switchProfileData(w, old.id)).toBe(true)
      expect(offAndUnpinned(w.presets.weights)).toEqual({ on: false, xsockPinned: false, xsockEdge: false })
    })

    it('a share code made before the update', async () => {
      lootGame.value = game
      const code = await encodeChanges({ edits: [], rules: [], presets: { ...defaultPresets(), weights: oldWeights() as WeightSettings }, locks: [] })
      const got = await decodeChanges(code)
      expect(offAndUnpinned(got.presets.weights)).toEqual({ on: false, xsockPinned: false, xsockEdge: false })
    })
  })
}

describe('(16) moved defaults still move in a copy taken back', () => {
  it('PoE 2: a step saved with PoE 1\'s numbers comes back with PoE 2\'s', () => {
    lootGame.value = 'poe2'
    const p = normalizePresets({ ...defaultPresets(), weights: savedV10() as WeightSettings }, { restored: true })
    expect(pick(p.weights.mult)).toEqual(POE2_ROWS)
    // Its own on/off is kept as it was.
    expect(p.weights.on).toBe(true)
  })
})

describe('PoE 2: Guy\'s numbers as defaults (2026-12-23) leave a saved config alone', () => {
  const v11 = (over: Partial<WeightSettings> = {}): Partial<WeightSettings> => {
    const d = defaultWeights()
    return { ...d, mult: { ...d.mult, r1: 12, r2: 4, i68: 1, i75: 1, i86: 3 }, v: 11, ...over }
  }
  const at = (w: WeightSettings, level: number) => Math.round(10 * Math.log2(lineOf(w, level)))

  it('saved weights stay as they were', () => {
    lootGame.value = 'poe2'
    const m = normalizeWeights(v11()).mult
    expect([m.r1, m.r2, m.i68, m.i75, m.i86]).toEqual([12, 4, 1, 1, 3])
  })

  it('a line one point up is the new Very strict line, once; any other drag stays', () => {
    lootGame.value = 'poe2'
    const one = normalizeWeights(v11({ need: 14.93 }))
    expect(one.need).toBe(GEAR_NEED_DEFAULT)
    expect(at(one, 4)).toBe(25)
    expect(normalizeWeights({ ...one, need: 14.93 }).need).toBe(14.93)
    expect(normalizeWeights(v11({ need: 20 })).need).toBe(20)
    lootGame.value = 'poe1'
    expect(normalizeWeights(v11({ need: 14.93 })).need).toBe(14.93)
  })
})
