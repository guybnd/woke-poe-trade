// Sticky steps (step-hold.ts, WOKEPOET-858): an item changes step only once
// its price clears the line by 20% up or 50% down and stays there a day.
import { describe, it, expect } from 'vitest'
import { defaultCurrency, scaled, stacksFor, stepOfPile, stepStarts } from '@/web/woke/loot-filter/currency-weights'
import type { CurrencyItem, CurrencySettings } from '@/web/woke/loot-filter/currency-weights'
import { HOLD_MS, heldTitle, holdKey, holdSteps, normalizeHold, withHold } from '@/web/woke/loot-filter/step-hold'
import type { StepHold } from '@/web/woke/loot-filter/step-hold'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import { normalizePresets } from '@/web/woke/loot-filter/presets'
import { neverSink } from '../helpers/neversink'
import { readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'

const cfg: CurrencySettings = scaled({ ...defaultCurrency(), on: true }, null)
// One card (a PoE 1 item that doesn't stack in a pile of more than one).
const card = (chaos: number, extra: Partial<CurrencyItem> = {}): CurrencyItem => ({ name: 'The Apothecary', cls: 'Divination Cards', type: 'divination', tier: null, cat: 'cards', chaos, est: false, full: 1, ...extra })
const stepAt = (it: CurrencyItem) => stepOfPile(stacksFor(it, cfg), 1)
const run = (chaos: number, hold: StepHold | null, now: number, extra?: Partial<CurrencyItem>) => holdSteps([card(chaos, extra)], cfg, stacksFor, hold, 'Keepers', now)
const T0 = Date.UTC(2026, 11, 1, 10)

// A line between two steps for a one-item pile.
const starts = stepStarts(cfg, 'cards')
const line = starts[2]

describe('sticky steps: Moving soon and the log (Price updates tab)', () => {
  it('a held move is listed with when it moves, then reported once it moves', () => {
    const hold0 = run(line * 0.9, null, T0).next
    const r1 = run(line * 1.25, hold0, T0 + 3_600_000)
    expect(r1.moved).toEqual([])
    expect(r1.soon).toEqual([expect.objectContaining({ name: 'The Apothecary', ref: line * 0.9, live: line * 1.25, at: T0 + 3_600_000 + HOLD_MS })])
    expect(r1.soon[0].to).toBeGreaterThan(r1.soon[0].from)
    const r2 = run(line * 1.3, r1.next, T0 + 3_600_000 + HOLD_MS)
    expect(r2.soon).toEqual([])
    expect(r2.moved).toEqual([expect.objectContaining({ ref: line * 0.9, live: line * 1.3, at: T0 + 3_600_000 + HOLD_MS })])
    // Nothing more to report once it took the price.
    const r3 = run(line * 1.3, r2.next, T0 + 3_600_000 + HOLD_MS + 60_000)
    expect(r3.moved).toEqual([])
  })

  it('a move within one step is no move', () => {
    const a = run(line * 1.5, null, T0).next
    const b = run(line * 2, a, T0 + 3_600_000)
    expect(b.moved).toEqual([])
    expect(b.soon).toEqual([])
  })
})

describe('sticky steps', () => {
  it('first sight takes the price as it is', () => {
    const r = run(line * 1.5, null, T0)
    expect(r.items[0].chaos).toBe(line * 1.5)
    expect(r.items[0].held).toBeUndefined()
    expect(r.next.p[holdKey(card(1))]).toBe(line * 1.5)
  })

  it('a move within one step just takes the new price', () => {
    const a = run(line * 1.5, null, T0).next
    const b = run(line * 1.4, a, T0 + 3_600_000)
    expect(b.items[0].chaos).toBe(line * 1.4)
    expect(b.items[0].held).toBeUndefined()
    // The reference only follows past the buffer.
    expect(b.next.p[holdKey(card(1))]).toBe(line * 1.5)
    expect(run(line * 2, b.next, T0 + 7_200_000).next.p[holdKey(card(1))]).toBe(line * 2)
  })

  it('a price wobbling across the line keeps its step', () => {
    let hold = run(line * 0.95, null, T0).next
    const was = stepAt(card(line * 0.95))
    for (const [i, k] of [1.05, 0.97, 1.1, 1.02].entries()) {
      const r = run(line * k, hold, T0 + (i + 1) * 3 * HOLD_MS)
      expect(stepAt(r.items[0])).toBe(was)
      expect(r.items[0].held?.live).toBe(k > 1 ? line * k : undefined)
      hold = r.next
    }
  })

  it('20% over the line moves up, but only after a day there', () => {
    const hold0 = run(line * 0.9, null, T0).next
    const low = stepAt(card(line * 0.9))
    const r1 = run(line * 1.25, hold0, T0 + 3_600_000)
    expect(stepAt(r1.items[0])).toBe(low)
    expect(r1.items[0].held?.since).toBe(T0 + 3_600_000)
    const r2 = run(line * 1.3, r1.next, T0 + 3_600_000 + HOLD_MS - 1)
    expect(stepAt(r2.items[0])).toBe(low)
    const r3 = run(line * 1.3, r2.next, T0 + 3_600_000 + HOLD_MS)
    expect(stepAt(r3.items[0])).toBeGreaterThan(low)
    expect(r3.items[0].held).toBeUndefined()
  })

  // Guy 2026-12-12: a PoE 2 unique base held at 0.28 ex while its uniques sold for 2 ex.
  it('a price three times higher or lower is a move, not a wobble: it applies at once', () => {
    const hold0 = run(line * 0.9, null, T0).next
    const up = run(line * 0.9 * 3, hold0, T0 + 3_600_000)
    expect(up.items[0].held).toBeUndefined()
    expect(up.items[0].chaos).toBe(line * 0.9 * 3)
    const down = run(line * 0.9 / 3, run(line * 0.9, null, T0).next, T0 + 3_600_000)
    expect(down.items[0].held).toBeUndefined()
    expect(down.items[0].chaos).toBe(line * 0.9 / 3)
  })
  it('a held row keeps the price it counts at, so a biased row can show today’s price with the same bias', () => {
    const hold0 = run(line * 0.9, null, T0).next
    const r1 = run(line * 1.25, hold0, T0 + 3_600_000)
    const rows = withHold([card(line * 1.25)], { ...r1.next })
    expect(rows[0].held).toMatchObject({ live: line * 1.25, ref: line * 0.9 })
  })
  it('a spike that falls back within the day never moves it', () => {
    const hold0 = run(line * 0.9, null, T0).next
    const r1 = run(line * 1.5, hold0, T0 + 1000)
    const r2 = run(line * 1.1, r1.next, T0 + 2000)
    expect(r2.next.s).toEqual({})
    const r3 = run(line * 1.5, r2.next, T0 + HOLD_MS + 5000)
    expect(r3.items[0].held?.since).toBe(T0 + HOLD_MS + 5000)
  })

  it('going down takes 50% under the line', () => {
    const hold0 = run(line * 1.1, null, T0).next
    const high = stepAt(card(line * 1.1))
    // A third under the line isn't enough.
    expect(stepAt(run(line * 0.7, hold0, T0 + 2 * HOLD_MS).items[0])).toBe(high)
    const r1 = run(line * 0.6, hold0, T0)
    const r2 = run(line * 0.6, r1.next, T0 + HOLD_MS)
    expect(stepAt(r2.items[0])).toBeLessThan(high)
  })

  it('never holds a guess, your own price, or another league', () => {
    const hold0 = run(line * 0.9, null, T0).next
    expect(run(line * 1.5, hold0, T0 + 1, { est: true }).items[0].held).toBeUndefined()
    expect(run(line * 1.5, hold0, T0 + 1, { own: true }).items[0].held).toBeUndefined()
    expect(holdSteps([card(line * 1.5)], cfg, stacksFor, hold0, 'Standard', T0 + 1).items[0].held).toBeUndefined()
  })

  it('your bias applies at once: the hold is on the price before it', () => {
    const biased = { ...cfg, items: { 'The Apothecary': { mult: 2 } } }
    const a = holdSteps([card(line * 0.9 * 2)], biased, stacksFor, null, 'Keepers', T0)
    expect(a.next.p[holdKey(card(1))]).toBeCloseTo(line * 0.9)
    const b = holdSteps([card(line * 0.9)], cfg, stacksFor, a.next, 'Keepers', T0 + 1)
    expect(b.items[0].held).toBeUndefined()
  })

  it('leaving a unique out of an average is a new key', () => {
    const u = { name: 'x', chaos: 1, tier: 3, counted: true, chase: false, out: false }
    expect(holdKey(card(1, { uniques: [u] }))).not.toBe(holdKey(card(1, { uniques: [{ ...u, out: true }] })))
  })

  it('the Loot tab shows the held price, and the file reads back', () => {
    const r1 = run(line * 1.25, run(line * 0.9, null, T0).next, T0 + 1)
    const saved = normalizeHold(JSON.parse(JSON.stringify(r1.next)))
    const rows = withHold([card(line * 1.25)], saved)
    expect(rows[0].chaos).toBe(line * 0.9)
    expect(heldTitle(rows[0].held!, new Date(T0))).toMatch(/moves tomorrow at|moves at/)
    expect(normalizeHold({ league: 1 })).toBeNull()
  })

  it('runs in a real PoE 1 build and holds a card there', () => {
    const presets = normalizePresets({})
    presets.currency.on = true
    const prices = (chaos: number) => (_g: unknown, base: string) => base === 'The Apothecary' ? { chaos, thin: false } : base === 'Divine Orb' ? { chaos: 160, thin: false } : null
    const build = (chaos: number, hold: StepHold | null, now: number) => composeFilter(neverSink('2-SEMI-STRICT'), {
      presets,
      rules: [],
      edits: [],
      buildRules: {} as never,
      build: null,
      moves: [],
      safetyNet: { on: false } as never,
      prices: { lookup: prices(chaos), loot: prices(chaos), safety: null, breakdown: null },
      dustList: null,
      heldBack: () => false,
      stackHeld: () => false,
      stepHold: { hold, league: 'Keepers', now }
    })
    const a = build(8, null, T0)
    const key = Object.keys(a.stepHold!.p).find(k => k.endsWith('|The Apothecary'))!
    expect(a.stepHold!.p[key]).toBe(8)
    // Over Big's line (10c) by 40% for an hour: still counts at 8c.
    const b = build(14, a.stepHold, T0 + 3_600_000)
    const item = b.currencyItems.find(i => i.name === 'The Apothecary')
    expect(item?.chaos).toBe(8)
    expect(item?.held?.live).toBe(14)
    // A day later it takes the new price.
    const c = build(14, b.stepHold, T0 + 3_600_000 + HOLD_MS)
    expect(c.currencyItems.find(i => i.name === 'The Apothecary')?.chaos).toBe(14)
  })

  it('a build at another Strictness does not let a held item go', () => {
    const hold0 = run(line * 0.95, null, T0).next
    const r1 = run(line * 1.1, hold0, T0 + 1)
    expect(r1.items[0].held).toBeDefined()
    // Steps far apart: both prices on one step there.
    const loose = { ...cfg, line: cfg.line / 10, from: cfg.from.map(f => f * 10) as CurrencySettings['from'] }
    const r2 = holdSteps([card(line * 1.1)], loose, stacksFor, r1.next, 'Keepers', T0 + 2)
    expect(r2.items[0].held).toBeUndefined()
    const r3 = run(line * 1.1, r2.next, T0 + 3)
    expect(r3.items[0].held?.live).toBe(line * 1.1)
  })

  it('a build with the item unpriced keeps its hold (startup, a thin spell)', () => {
    const r1 = run(line * 1.25, run(line * 0.9, null, T0).next, T0 + 1)
    const empty = holdSteps([card(line * 1.25, { est: true })], cfg, stacksFor, r1.next, 'Keepers', T0 + 2).next
    const nothing = holdSteps([], cfg, stacksFor, empty, 'Keepers', T0 + 3).next
    const r2 = run(line * 1.25, nothing, T0 + 4)
    expect(r2.items[0].chaos).toBe(line * 0.9)
    expect(r2.items[0].held?.since).toBe(T0 + 1)
  })

  it('turning from up to down starts the day again', () => {
    const mid = line * 1.0001
    const hold0 = run(mid, null, T0).next
    const r1 = run(mid * 1.6, hold0, T0)
    // 0.6, not 0.5: a third of the price or less is a move (HOLD_JUMP), not a hold.
    const r2 = run(mid * 0.6, r1.next, T0 + HOLD_MS / 2)
    expect(r2.items[0].held?.since).toBe(T0 + HOLD_MS / 2)
    expect(run(mid * 0.6, r2.next, T0 + HOLD_MS).items[0].held).toBeDefined()
  })

  // PoE 2's filter (loot-filter/poe2) is its own widget with its own price
  // ruler: PoE 1's sticky steps must not reach it (its own filter has its
  // own, shadow/step-hold2.ts).
  it('PoE 2 filter stays on its own price ruler', () => {
    const dir = join(__dirname, '../../src/web/woke/loot-filter/poe2')
    for (const f of readdirSync(dir, { recursive: true }) as string[]) {
      if (!/\.(ts|vue)$/.test(f)) continue
      const text = readFileSync(join(dir, f), 'utf8')
      expect(text, f).not.toMatch(/\/step-hold'|from '\.\.\/compose'|from '\.\.\/currency-weights'/)
    }
  })
})
