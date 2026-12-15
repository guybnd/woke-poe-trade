// The Loot tab's tick box and Always show pin on one row (CurrencyTab, both
// games): unticking a pinned row hides it for real and takes the pin off, and
// the pin, still offered on an unticked row, shows it again.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { pinEdit, pinnable, pinnedOf, tickEdit, withoutOff } from '@/web/woke/loot-filter/row-pin'
import { stacksFor, defaultCurrency } from '@/web/woke/loot-filter/currency-weights'
import type { CurrencyItem } from '@/web/woke/loot-filter/currency-weights'
import { lootGame } from '@/web/woke/loot-filter/loot-game'

const row = { gold: false, fixed: false }

describe('Loot tab row: tick and pin', () => {
  it('unticking a pinned row drops the pin: the row is hidden, not "always"', () => {
    const pinned = pinEdit(undefined)!
    expect(pinned).toEqual({ supply: 1 })
    const off = tickEdit(pinned)
    // On master: { supply: 1, step: 0 }, the row said "· always" yet every stack hid.
    expect(off).toEqual({ step: 0 })
    expect(pinnedOf(off!)).toBe(false)
    // Ticked again it follows its section, unpinned.
    expect(tickEdit(off!)).toBeNull()
    // Other edits stay through both.
    expect(tickEdit({ supply: 1, mult: 1.5 })).toEqual({ mult: 1.5, step: 0 })
    expect(tickEdit({ step: 0, mult: 1.5 })).toEqual({ mult: 1.5 })
    // A crafting supply from the editor (from a stack of 5) isn't the pin: kept.
    expect(tickEdit({ supply: 5 })).toEqual({ supply: 5, step: 0 })
  })

  it('an unticked row still offers the pin, and pinning it shows it again', () => {
    // On master the pin needed no step at all, so it vanished once unticked.
    expect(pinnable({ step: 0 }, row)).toBe(true)
    expect(pinEdit({ step: 0, mult: 2 })).toEqual({ mult: 2, supply: 1 })
    // A step of its own or a set step still decides the row: no pin.
    expect(pinnable({ step: 3 }, row)).toBe(false)
    expect(pinnable(undefined, { gold: false, fixed: true })).toBe(false)
    expect(pinnable(undefined, { gold: true, fixed: false })).toBe(false)
    expect(withoutOff({ step: 0, mult: 2 })).toEqual({ mult: 2 })
    expect(withoutOff({ step: 2 })).toEqual({ step: 2 })
  })

  it('a row saved pinned and unticked (before this fix) reads as unticked; the pin shows it', () => {
    const old = { supply: 1, step: 0 as const }
    expect(pinnedOf(old)).toBe(false)
    expect(pinnable(old, row)).toBe(true)
    expect(pinEdit(old)).toEqual({ supply: 1 })
    // Pin off again: no edit left.
    expect(pinEdit({ supply: 1 })).toBeNull()
  })

  // PoE 2's Regal Orb is a p2-> row in its own Orbs section (own-lists2.ts).
  for (const [game, type, cat] of [['poe1', 'currency', 'orbs'], ['poe2', 'p2->orbs2', 'orbs2']] as const) {
    it(`${game}: in the filter, the unticked row hides every stack; the pinned one shows every stack`, () => {
      lootGame.value = game
      try {
        const c = defaultCurrency()
        const it = { name: 'Regal Orb', cls: 'Stackable Currency', type, tier: null, cat, chaos: 0.2, full: 10 } as unknown as CurrencyItem
        const pinned = pinEdit(undefined)!
        expect(stacksFor(it, { ...c, items: { [it.name]: pinned } })[0]).toBe(1)
        expect(stacksFor(it, { ...c, items: { [it.name]: tickEdit(pinned)! } }).every(k => k == null)).toBe(true)
      } finally { lootGame.value = 'poe1' }
    })
  }

  it('CurrencyTab ticks and pins through row-pin, and What\'s new\'s loot-pin spot is the opened row\'s pin', () => {
    const src = fs.readFileSync(path.resolve(__dirname, '../../src/web/woke/loot-filter/CurrencyTab.vue'), 'utf8')
    expect(src).toMatch(/function toggleOn \(name: string\) \{\s+setEdit\(name, tickEdit\(/)
    expect(src).toMatch(/function togglePin \(name: string\) \{\s+setEdit\(name, pinEdit\(/)
    // The spot sits on the pin button of the row Show me opens (Regal Orb),
    // not on whichever row's striped piece came first.
    const pin = /<button v-if="r\.pinnable"[\s\S]*?<\/button>/.exec(src)![0]
    expect(pin).toContain(':data-goto-spot="r.it.name === focusItem ? \'loot-pin\' : undefined"')
    expect(src.match(/'loot-pin'/g)).toHaveLength(1)
    // A flashed pin shows (it's hidden until the row is hovered).
    expect(src).toMatch(/\.pin\[data-goto-flashed\][^{]*\{ opacity: 1; \}/)
  })
})
