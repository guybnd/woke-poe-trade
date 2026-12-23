// The Loot tab's tick box and Always show pin on one row (CurrencyTab, both
// games): unticking a pinned row hides it for real and takes the pin off, and
// the pin, still offered on an unticked row, shows it again.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { cycleEdit, pinEdit, pinnable, pinnedOf, rowState, tickEdit, withoutOff } from '@/web/woke/loot-filter/row-pin'
import { stacksFor } from '@/web/woke/loot-filter/loot-steps'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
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
    // Its own By price estimate goes, as on the item's card: every stack shows.
    expect(pinEdit({ priced: true, mult: 2 })).toEqual({ mult: 2, supply: 1 })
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

  // Guy's pick (WOKEPOET-1093): one spot per row steps price -> hidden ->
  // always -> price; a row the pin isn't offered on steps price <-> hidden.
  it('the state spot cycles price, hidden, always, and back', () => {
    let e: ReturnType<typeof cycleEdit> = null
    expect(rowState(e ?? undefined)).toBe('price')
    e = cycleEdit(e ?? undefined, true); expect(e).toEqual({ step: 0 }); expect(rowState(e!)).toBe('hidden')
    e = cycleEdit(e!, true); expect(e).toEqual({ supply: 1 }); expect(rowState(e!)).toBe('always')
    e = cycleEdit(e!, true); expect(e).toBeNull(); expect(rowState(e ?? undefined)).toBe('price')
    // Other edits ride along the whole way.
    expect(cycleEdit({ mult: 2 }, true)).toEqual({ mult: 2, step: 0 })
    expect(cycleEdit({ mult: 2, step: 0 }, true)).toEqual({ mult: 2, supply: 1 })
    expect(cycleEdit({ mult: 2, supply: 1 }, true)).toEqual({ mult: 2 })
    // No pin offered (its own step): hidden goes straight back.
    expect(cycleEdit({ step: 3 }, false)).toEqual({ step: 0 })
    expect(cycleEdit({ step: 0 }, false)).toBeNull()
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

  it('CurrencyTab cycles through row-pin, and What\'s new\'s loot-pin spot is the opened row\'s state spot', () => {
    const src = fs.readFileSync(path.resolve(__dirname, '../../src/web/woke/loot-filter/CurrencyTab.vue'), 'utf8')
    expect(src).toMatch(/setEdit\(r\.it\.name, cycleEdit\(/)
    expect(src).toMatch(/function togglePin \(name: string\) \{\s+setEdit\(name, pinEdit\(/)
    // The spot sits on the state spot of the row Show me opens (Regal Orb),
    // not on whichever row's striped piece came first.
    const spot = /<button v-if="r\.it\.type !== 'gold'"[\s\S]*?<\/button>/.exec(src)![0]
    expect(spot).toContain(':data-goto-spot="r.it.name === focusItem ? \'loot-pin\' : undefined"')
    expect(src.match(/'loot-pin'/g)).toHaveLength(1)
    // A flashed spot shows its icon (hidden until the row is hovered).
    expect(src).toMatch(/\.state\[data-goto-flashed\] i \{ opacity: 1; \}|\.state\[data-goto-flashed\] i[^{]*\{ opacity: 1; \}/)
  })
})
