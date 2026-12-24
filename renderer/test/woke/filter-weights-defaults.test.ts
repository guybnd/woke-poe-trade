// Gear weights' Defaults button. A fresh profile offered it, because Extra
// socket starts pinned and any pin counted as a change; pressing it then took
// that pin off.
import { afterEach, describe, expect, it } from 'vitest'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { defaultWeights, normalizeWeights, resetWeights, weightsChanged } from '@/web/woke/loot-filter/weights'
import type { ItemEdit } from '@/web/woke/loot-filter/currency-settings'
import type { WeightSettings } from '@/web/woke/loot-filter/weights'

afterEach(() => { lootGame.value = 'poe1' })

// As a config file holds it.
const saved = (w: WeightSettings): WeightSettings => JSON.parse(JSON.stringify(w))
const noSocket = (w: WeightSettings) => ({ ...w, always: w.always.filter(k => k !== 'xsock'), look: { ...w.look, border: w.look.border.filter(k => k !== 'xsock') } })

describe.each(['poe1', 'poe2'] as const)('gear weights Defaults, %s', (game) => {
  it('is not offered on a fresh profile, saved or not', () => {
    lootGame.value = game
    expect(defaultWeights().always).toEqual(['xsock', 'x1', 'x2'])
    for (const w of [defaultWeights(), normalizeWeights(undefined), normalizeWeights(saved(defaultWeights()))]) expect(weightsChanged(w)).toBe(false)
  })

  it('is not offered on an untouched profile saved before Extra socket was pinned', () => {
    lootGame.value = game
    expect(weightsChanged(normalizeWeights({ ...noSocket(defaultWeights()), v: 9 }))).toBe(false)
  })

  it('is offered for a change of any kind, and puts the true defaults back', () => {
    lootGame.value = game
    const changes: Array<(w: WeightSettings) => void> = [
      w => { w.need = 20 },
      w => { w.mult.r1 = 9 },
      w => { w.always = [...w.always, 'mirr'] },
      w => { w.off = ['mirr'] },
      w => { w.loud = [w.loud[0], w.loud[1], w.loud[2] + 1] },
      w => { w.look = { ...w.look, text: [] } },
      w => { w.ranks = { 'Gold Ring': 'r1' } },
      w => { w.extra = { 'Gold Ring': 5 } },
      w => { w.cases = { Imbued: 5 } },
      w => { w.caseOff = ['Imbued'] },
      w => { w.caseAlways = ['Imbued'] }
    ]
    for (const change of changes) {
      const w = defaultWeights()
      change(w)
      expect(weightsChanged(w), String(change)).toBe(true)
      resetWeights(w)
      expect(w, String(change)).toEqual(defaultWeights())
      expect(weightsChanged(w), String(change)).toBe(false)
    }
  })

  it('sees and drops the steps set by hand on special gear, and nothing else of the Loot tab', () => {
    lootGame.value = game
    const w = defaultWeights()
    const loot = { items: { Trinket: { step: 3 as const }, 'Rare or white idol': { step: 0 as const, supply: 2 }, 'Chaos Orb': { step: 5 as const } } as Record<string, ItemEdit> }
    expect(weightsChanged(w, { 'Chaos Orb': { step: 5 } })).toBe(false)
    // PoE 2 has no special gear rows, so nothing to offer.
    expect(weightsChanged(w, loot.items)).toBe(game === 'poe1')
    const was = JSON.parse(JSON.stringify(loot.items))
    resetWeights(w, loot)
    expect(loot.items).toEqual(game === 'poe1' ? { 'Rare or white idol': { supply: 2 }, 'Chaos Orb': { step: 5 } } : was)
    expect(weightsChanged(w, loot.items)).toBe(false)
  })

  it('keeps weights on', () => {
    lootGame.value = game
    const w = { ...defaultWeights(), on: true, need: 20 }
    resetWeights(w)
    expect(w).toEqual({ ...defaultWeights(), on: true })
  })
})

describe('Extra socket unpinned (by hand, or by the old Defaults)', () => {
  it('PoE 2: counts as a change, and Defaults pins it again', () => {
    lootGame.value = 'poe2'
    const w = normalizeWeights(saved({ ...defaultWeights(), always: [] }))
    expect(w.always).toEqual([])
    expect(weightsChanged(w)).toBe(true)
    resetWeights(w)
    expect(w.always).toEqual(['xsock', 'x1', 'x2'])
    expect(weightsChanged(w)).toBe(false)
  })

  it('PoE 1 has no such row, so nothing is offered', () => {
    lootGame.value = 'poe1'
    expect(weightsChanged(normalizeWeights(saved({ ...defaultWeights(), always: ['x1', 'x2'] })))).toBe(false)
    // An older copy taken back, from before the row was there.
    expect(weightsChanged(normalizeWeights({ ...noSocket(defaultWeights()), v: 9 }, { restored: true }))).toBe(false)
  })
})
