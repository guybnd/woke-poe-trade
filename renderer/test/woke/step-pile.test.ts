// The Preview's "Every step" pile: a few drops from each step, not a pile of
// hidden scrolls.
import { describe, it, expect } from 'vitest'
import fs from 'fs'
import path from 'path'
import { FIXTURES } from '../helpers/game-data'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { runDrops } from '@/web/woke/loot-filter/shower'
import { rollDrops } from '@/web/woke/loot-filter/drops'
import { STEP_QUOTA, stepCounts, stepOf, stepPile } from '@/web/woke/loot-filter/step-pile'
import type { ShownDrop } from '@/web/woke/loot-filter/shower'
import type { CurrencyItem } from '@/web/woke/loot-filter/currency-weights'

const DOC = parseFilter(fs.readFileSync(path.join(FIXTURES, 'filters/neversink-sample.filter'), 'utf8'))

const item = (name: string, chaos: number, full = 20): CurrencyItem =>
  ({ name, cls: 'Stackable Currency', type: 'currency', tier: null, cat: 'currency', chaos, est: false, full })
const ITEMS = [item('Mirror of Kalandra', 90000, 10), item('Divine Orb', 180), item('Exalted Orb', 15), item('Chaos Orb', 1), item('Orb of Alchemy', 0.3), item('Scroll of Wisdom', 0.01, 40)]

const shown = (over: Partial<ShownDrop>): ShownDrop => ({ drop: rollDrops(83, 1, 1)[0], visibility: 'Show', look: {}, type: null, tier: null, ...over })

describe('every step pile', () => {
  it('is the same pile for the same seed, and a new one on reroll', () => {
    const a = stepPile(DOC, 83, 1, ITEMS).map(d => d.label)
    expect(stepPile(DOC, 83, 1, ITEMS).map(d => d.label)).toEqual(a)
    expect(stepPile(DOC, 83, 2, ITEMS).map(d => d.label)).not.toEqual(a)
  })

  it('takes no step past its quota and spreads over the steps', () => {
    const pile = stepPile(DOC, 83, 3, ITEMS)
    const counts = stepCounts(runDrops(DOC, pile))
    counts.forEach((n, s) => expect(n).toBeLessThanOrEqual(STEP_QUOTA[s]))
    expect(counts[0]).toBe(STEP_QUOTA[0])
    expect(counts.filter(n => n > 0).length).toBeGreaterThanOrEqual(4)
    // Far fewer hidden than the real pile at T16.
    expect(counts[0] / pile.length).toBeLessThan(0.4)
  })

  it('drops only what drops at that area level', () => {
    const t16 = stepPile(DOC, 83, 5, ITEMS).map(d => d.facts.baseType)
    expect(t16).not.toContain('Small Life Flask')
    const acts = stepPile(DOC, 45, 5, ITEMS)
    expect(acts.some(d => d.facts.mapTier != null)).toBe(false)
  })

  it('shows each label once and gives ids in order', () => {
    const pile = stepPile(DOC, 83, 4, ITEMS)
    expect(new Set(pile.map(d => d.label)).size).toBe(pile.length)
    expect(pile.map(d => d.id)).toEqual(pile.map((_, i) => i))
  })

  it('reads a woke step rule by its tier, any other rule by its look', () => {
    expect(stepOf(shown({ visibility: 'Hide' }))).toBe(0)
    expect(stepOf(shown({ type: 'woke->currency', tier: 's4' }))).toBe(4)
    expect(stepOf(shown({ type: 'currency', tier: 's4' }))).toBe(1)
    // Rare weights' Beam is the loudest gear gets; faint shows what's Off.
    expect(stepOf(shown({ type: 'woke->weights', tier: 's4' }))).toBe(5)
    expect(stepOf(shown({ type: 'woke->weights', tier: 's3' }))).toBe(4)
    expect(stepOf(shown({ type: 'woke->currency', tier: 'faint' }))).toBe(0)
    expect(stepOf(shown({ look: { effect: { color: 'Red', temp: false }, sound: { id: '1', volume: 300 }, fontSize: 45 } }))).toBe(5)
  })
})
