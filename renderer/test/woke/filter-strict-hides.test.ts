// What hides at the high strictness levels (Guy 2026-11-30): unpriced items
// count as 1c, small gold from Very strict, plain flasks from Very strict,
// plain and rare jewels from Uber strict, and the Drops preview's drops have
// the quality the game gives them.
import { describe, it, expect } from 'vitest'
import { setTuning } from '@/web/woke/loot-filter/tuning'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { EST_MIN, stacksFor, stepDown, stepStarts, stepsOffIn } from '@/web/woke/loot-filter/loot-steps'
import { scaled } from '@/web/woke/loot-filter/loot-strictness'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { everyDrop } from '@/web/woke/loot-filter/drops'
import { JEWEL_ROWS } from '@/web/woke/loot-filter/jewel-classes'

const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const at = (n: number) => scaled(defaultCurrency(), LEVELS[n])
const card = (o: Partial<CurrencyItem>): CurrencyItem => ({ name: 'Boundless Realms', cls: 'Divination Cards', type: 'cards', tier: null, cat: 'cardmap', chaos: 0.3, est: true, full: 4, ...o })
const shows = (it: CurrencyItem, n: number) => stacksFor(it, at(n)).some(s => s != null)
const flask = (f: Partial<ItemFacts>): ItemFacts => ({ name: 'Divine Life Flask', baseType: 'Divine Life Flask', itemClass: 'Life Flasks', rarity: 'Normal', quality: 0, identified: false, areaLevel: 83, influences: [], explicitModNames: [], corrupted: false, ...f } as ItemFacts)

// These are Woke tuned's numbers (tuning.ts); Standard has its own.
setTuning('woke')

describe('high strictness hides', () => {
  it('counts a guessed price as 1c: shows while 1c clears the line, hides past it', () => {
    const it = card({})
    // At Very strict a slot needs 0.9c: a single card shows Small.
    expect(stacksFor(it, at(4))[0]).toBe(1)
    // At Uber plus a slot needs 4c: a 0.3c guess no longer shows one card
    // (it used to, held to the Semi-strict line).
    expect(stepStarts(at(6), 'cardmap')[0]).toBeGreaterThan(EST_MIN)
    expect(stacksFor(it, at(6))[0]).toBe(4)
    expect(shows({ ...it, full: 1 }, 6)).toBe(false)
    // A guess under the Semi-strict line means "hide" (white flask rows,
    // NeverSink's hide tiers): not raised to 1c.
    expect(stacksFor({ ...it, chaos: 0.1, full: 1 }, at(2))[0]).toBe(null)
  })

  it('an item with no price at all counts as 1c, not "always shows"', () => {
    const it = card({ name: 'Frayed Thread', cls: 'Stackable Currency', type: 'currency', cat: 'atlas', free: true, full: 10 })
    expect(stacksFor(it, at(2))[0]).toBe(1)
    expect(shows({ ...it, chaos: 0.002, est: false }, 6)).toBe(false)
  })

  it('small gold piles hide from Very strict', () => {
    const gold = card({ name: 'Gold', cls: '', type: 'gold', cat: 'gold', chaos: 0, full: 1e7 })
    const s2 = stacksFor(gold, at(2))
    expect(s2[0]).toBeLessThan(s2[1]!)
    expect(stacksFor(gold, at(3))[0]).toBeLessThan(stacksFor(gold, at(3))[1]!)
    for (const n of [4, 5, 6]) {
      const s = stacksFor(gold, at(n))
      expect(s[0]).toBe(s[1])
    }
  })

  it('plain life, mana and hybrid flasks under 20% quality hide in maps from Very strict, identified magic ones too', () => {
    const doc = (n: number) => parseFilter(ownBaseText(LEVELS[n]))
    const idMagic = flask({ rarity: 'Magic', identified: true })
    expect(matchItem(doc(3), idMagic).visibility).toBe('Show')
    expect(matchItem(doc(4), idMagic).visibility).toBe('Hide')
    expect(matchItem(doc(4), flask({ baseType: 'Eternal Mana Flask', itemClass: 'Mana Flasks' })).visibility).toBe('Hide')
    // Levelling flasks are the levelling rules' business.
    expect(matchItem(doc(4), flask({ areaLevel: 40 })).visibility).toBe('Show')
  })

  it('rare jewels no Loot row took hide from Uber strict', () => {
    const rare = { name: 'Cobalt Jewel', baseType: 'Cobalt Jewel', itemClass: 'Jewels', rarity: 'Rare', areaLevel: 83, influences: [], explicitModNames: [], corrupted: false } as unknown as ItemFacts
    expect(matchItem(parseFilter(ownBaseText(LEVELS[4])), rare).visibility).toBe('Show')
    expect(matchItem(parseFilter(ownBaseText(LEVELS[5])), rare).visibility).toBe('Hide')
  })

  it("the Jewels section's Small rows hide from Uber strict, the louder ones still show", () => {
    const row = (name: string) => {
      const r = JEWEL_ROWS.find(j => j.name === name)!
      return card({ name: r.name, cls: r.cls, type: 'jewels', cat: r.cat, chaos: r.guess, full: 1, fixed: r.fixed, offFrom: r.offFrom })
    }
    for (const name of ['Rare jewel', 'Magic or white jewel', 'Rare abyss jewel, item level 82-85']) {
      expect(shows(row(name), 4)).toBe(true)
      expect(shows(row(name), 5)).toBe(false)
    }
    expect(shows(row('Rare jewel with a corrupted implicit'), 6)).toBe(true)
  })

  it("gives the preview's drops the game's quality, so quality rules match", () => {
    expect(everyDrop(83, true).every(d => d.facts.quality != null)).toBe(true)
  })
})

describe('a step turned off on All loot or a page', () => {
  it('reaches every section that sets its own steps (Guy 2026-11-30: tattoos stayed on Normal)', () => {
    const offBy = { all: [1], currency: [1], tattoos: [1], orbs: [1, 3], uniques: [1, 2] }
    const next = stepDown(offBy, 'all', 2, true)
    expect(stepsOffIn({ offBy: next }, 'tattoos')).toEqual([1, 2])
    expect(stepsOffIn({ offBy: next }, 'orbs')).toEqual([1, 2, 3])
    // Lists now the same as the one above follow again.
    expect(next).toEqual({ all: [1, 2], orbs: [1, 2, 3] })
    // And back on.
    expect(stepDown(next, 'all', 2, false)).toEqual({ all: [1], orbs: [1, 3] })
  })

  it("a page's toggle reaches only its own sections", () => {
    const offBy = { all: [1], tattoos: [1], cardmap: [1] }
    const next = stepDown(offBy, 'currency', 2, true)
    expect(stepsOffIn({ offBy: next }, 'tattoos')).toEqual([1, 2])
    expect(stepsOffIn({ offBy: next }, 'cardmap')).toEqual([1])
    expect(next.all).toEqual([1])
  })
})
