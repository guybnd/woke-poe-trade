// Prices tab polish (Guy's picks, 2026-12-15): Ask me later, Review drops
// only, kept drift, rows that only change stacks, and what the tab reads off
// poe.ninja (the week's line, thin markets). Run with a PoE 1 card and a
// PoE 2 omen.
import { describe, it, expect, afterAll } from 'vitest'
import { defaultCurrency, scaled, stacksFor, stepOfPile, stepStarts } from '@/web/woke/loot-filter/currency-weights'
import type { CurrencyItem, CurrencySettings } from '@/web/woke/loot-filter/currency-weights'
import { SNOOZE_MS, answerReview, heldTitle, holdKey, holdSteps, normalizeHold, oneStep, reviewUndo, undoReview, withHold } from '@/web/woke/loot-filter/step-hold'
import type { PriceReview, ReviewMode, StepHold } from '@/web/woke/loot-filter/step-hold'
import { normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import { lootDivine, lootGame, lootPriceDiv } from '@/web/woke/loot-filter/loot-game'
import { stepChanges } from '@/web/woke/loot-filter/history-words'
import { DAY_MS, byJump, byWorth, changeText, driftText, isUp, keptDrift, movePct, moveTrust, ninjaRowOf, sparkPoints, weekRowOf } from '@/web/woke/loot-filter/price-review'
import type { NinjaRow } from '@/web/woke/loot-filter/price-review'

afterAll(() => { lootGame.value = 'poe1' })

const T0 = Date.UTC(2026, 11, 15, 10)
const H = 3_600_000

const GAMES: Array<{ game: 'poe1' | 'poe2', item: (chaos: number) => CurrencyItem }> = [
  { game: 'poe1', item: chaos => ({ name: 'The Apothecary', cls: 'Divination Cards', type: 'divination', tier: null, cat: 'cards', chaos, est: false, full: 1 }) },
  { game: 'poe2', item: chaos => ({ name: 'Omen of Light', cls: 'Omen', type: 'currency', tier: null, cat: 'omens2', chaos, est: false, full: 1 }) }
]

for (const { game, item } of GAMES) {
  describe(`prices tab polish (${game})`, () => {
    const setup = () => {
      lootGame.value = game
      const cfg: CurrencySettings = scaled({ ...defaultCurrency(), on: true }, null)
      const line = stepStarts(cfg, item(1).cat)[2]
      const stepAt = (it: CurrencyItem) => stepOfPile(stacksFor(it, cfg), 1)
      const run = (chaos: number, hold: StepHold | null, now: number, review: ReviewMode = true) => holdSteps([item(chaos)], cfg, stacksFor, hold, 'League', now, review)
      return { cfg, line, stepAt, run, key: holdKey(item(1)) }
    }

    it('Ask me later holds it off the list for a day, then asks again', () => {
      const { line, stepAt, run, key } = setup()
      const first = run(line * 0.9, null, T0)
      const low = stepAt(first.items[0])
      const asked = run(line * 4, first.next, T0 + H)
      const later = answerReview(asked.next, asked.review, 'snooze', T0 + H)
      expect(later.z?.[key]).toBe(T0 + H + SNOOZE_MS)
      expect(later.r?.[key]).toBeUndefined()
      const quiet = run(line * 4, later, T0 + 2 * H)
      expect(quiet.review).toHaveLength(1)
      expect(quiet.review[0].snoozed).toBe(T0 + H + SNOOZE_MS)
      expect(stepAt(quiet.items[0])).toBe(low)
      // Saved and read back, the snooze survives.
      const back = normalizeHold(JSON.parse(JSON.stringify(quiet.next)))
      expect(back?.z?.[key]).toBe(T0 + H + SNOOZE_MS)
      const again = run(line * 4, back, T0 + H + SNOOZE_MS + 1)
      expect(again.review[0].snoozed).toBeUndefined()
      expect(again.next.r?.[key]).toBe(1)
      // Ask now clears it at once.
      const now = answerReview(quiet.next, quiet.review, 'unkeep', T0 + 3 * H)
      expect(now.z?.[key]).toBeUndefined()
      expect(run(line * 4, now, T0 + 3 * H).review[0].snoozed).toBeUndefined()
    })

    it('Review drops only: a rise follows the sticky steps, a drop waits', () => {
      const { line, stepAt, run } = setup()
      const first = run(line * 0.9, null, T0, 'drops')
      const up = run(line * 4, first.next, T0 + H, 'drops')
      expect(up.review).toEqual([])
      expect(stepAt(up.items[0])).toBeGreaterThan(stepAt(first.items[0]))
      const down = run(line * 0.5, up.next, T0 + 2 * H, 'drops')
      expect(down.review).toHaveLength(1)
      expect(isUp(down.review[0])).toBe(false)
      expect(stepAt(down.items[0])).toBe(stepAt(up.items[0]))
      expect(normalizeCurrency({ ...defaultCurrency(), review: 'drops' }).review).toBe('drops')
      expect(normalizeCurrency({ ...defaultCurrency(), review: 'sometimes' as never }).review).toBeUndefined()
    })

    it('Keep records when, and kept drift flags it once the market leaves it a day', () => {
      const { line, run, key } = setup()
      const first = run(line * 4, null, T0)
      const asked = run(line * 0.9, first.next, T0 + H)
      const kept = answerReview(asked.next, asked.review, 'keep', T0 + H)
      expect(kept.kt?.[key]).toBe(T0 + H)
      const day = run(line * 0.9, kept, T0 + 2 * H)
      const row = day.review[0]
      expect(row).toMatchObject({ kept: true, keptAt: T0 + H })
      expect(keptDrift(row, T0 + 2 * H)).toBeNull()
      expect(keptDrift(row, T0 + H + DAY_MS + 1)).toBeCloseTo(4 / 0.9)
      expect(driftText(4 / 0.9)).toBe('4.4x the market')
      // Apply clears the keep and its time.
      const applied = answerReview(day.next, day.review, 'apply', T0 + 3 * H)
      expect(applied.k?.[key]).toBeUndefined()
      expect(applied.kt?.[key]).toBeUndefined()
    })

    it('Review drops only keeps your Keep and Ask me later on a held rise, for Review all', () => {
      const { line, run, key } = setup()
      // Just over the line: the sticky steps hold it under Review drops.
      const first = run(line * 0.9, null, T0)
      const asked = run(line * 1.1, first.next, T0 + H)
      expect(asked.review).toHaveLength(1)
      const later = answerReview(asked.next, asked.review, 'snooze', T0 + H)
      const drops = run(line * 1.1, later, T0 + 2 * H, 'drops')
      expect(drops.review).toEqual([])
      expect(drops.next.z?.[key]).toBe(T0 + H + SNOOZE_MS)
      expect(run(line * 1.1, drops.next, T0 + 3 * H).review[0].snoozed).toBe(T0 + H + SNOOZE_MS)
      const kept = answerReview(asked.next, asked.review, 'keep', T0 + H)
      const drops2 = run(line * 1.1, kept, T0 + 2 * H, 'drops')
      expect(drops2.next.k?.[key]).toBe(line * 1.1)
      expect(drops2.next.kt?.[key]).toBe(T0 + H)
      expect(run(line * 1.1, drops2.next, T0 + 3 * H).review[0].kept).toBe(true)
    })

    it('the Loot tab says when a snoozed item asks again', () => {
      const { line, run } = setup()
      const first = run(line * 0.9, null, T0)
      const asked = run(line * 4, first.next, T0 + H)
      const later = answerReview(asked.next, asked.review, 'snooze', T0 + H)
      const quiet = run(line * 4, later, T0 + 2 * H)
      expect(quiet.items[0].held?.snoozed).toBe(T0 + H + SNOOZE_MS)
      const row = withHold([item(line * 4)], quiet.next)[0]
      expect(row.held?.snoozed).toBe(T0 + H + SNOOZE_MS)
      expect(heldTitle(row.held!, new Date(T0 + 2 * H))).toContain('asks again on the Prices tab')
    })

    it('Undo puts back only the answered items, and never across leagues', () => {
      const { line, run, key } = setup()
      const first = run(line * 0.9, null, T0)
      const asked = run(line * 4, first.next, T0 + H)
      const undo = reviewUndo(asked.next, [key])
      const applied = answerReview(asked.next, asked.review, 'apply', T0 + H)
      // A price that came in since for another item stays.
      const since: typeof applied = { ...applied, p: { ...applied.p, 'other|Thing': 7 } }
      const back = undoReview(since, undo)!
      expect(back.p[key]).toBe(asked.next.p[key])
      expect(back.r?.[key]).toBe(1)
      expect(back.h?.[key]).toBe(1)
      expect(back.p['other|Thing']).toBe(7)
      expect(run(line * 4, back, T0 + 2 * H).review).toHaveLength(1)
      expect(undoReview({ ...since, league: 'Other' }, undo)).toBeNull()
    })

    it('History names the three modes', () => {
      setup()
      const cfg = (v?: true | 'drops') => ({ presets: { currency: { ...defaultCurrency(), on: true, ...(v ? { review: v } : {}) } } })
      const words = (from?: true | 'drops', to?: true | 'drops') => stepChanges(cfg(from) as never, cfg(to) as never).find(c => c.key === 'cur.review')
      expect(words(undefined, 'drops')).toMatchObject({ from: 'Automatic', to: 'Review drops only' })
      expect(words('drops', true)).toMatchObject({ from: 'Review drops only', to: 'Review first' })
    })
  })
}

// Guy's screenshot, 2026-12-15: Potent Liquid Melancholy "51 ex → 18 ex,
// Big → Big" was listed though one still drops as Big; only stacks moved.
const STACKED: Array<{ game: 'poe1' | 'poe2', item: (chaos: number) => CurrencyItem }> = [
  { game: 'poe1', item: chaos => ({ name: 'Orb of Annulment', cls: 'Stackable Currency', type: 'currency', tier: null, cat: 'orbs', chaos, est: false, full: 20 }) },
  { game: 'poe2', item: chaos => ({ name: 'Potent Liquid Melancholy', cls: 'Stackable Currency', type: 'currency', tier: null, cat: 'emotions2', chaos, est: false, full: 10 }) }
]
for (const { game, item } of STACKED) {
  it(`${game}: a price that only changes stacks follows the sticky steps, never asks`, () => {
    lootGame.value = game
    const cfg: CurrencySettings = scaled({ ...defaultCurrency(), on: true }, null)
    const line = stepStarts(cfg, item(1).cat)[2]
    const one = (c: number) => oneStep(stacksFor(item(c), cfg))
    const all = (c: number) => JSON.stringify(stacksFor(item(c), cfg))
    let pair: [number, number] | null = null
    for (let a = line * 0.05; a < line * 400 && !pair; a *= 1.07) {
      for (let b = a * 1.07; b < a * 4; b *= 1.07) if (one(a) === one(b) && one(a) > 0 && all(a) !== all(b)) { pair = [a, b]; break }
    }
    expect(pair, 'a price pair that only moves stacks').not.toBeNull()
    const first = holdSteps([item(pair![1])], cfg, stacksFor, null, 'League', T0, true)
    const later = holdSteps([item(pair![0])], cfg, stacksFor, first.next, 'League', T0 + H, true)
    expect(later.review).toEqual([])
  })
}

describe('what the Prices tab reads off poe.ninja', () => {
  const move = (over: Partial<PriceReview> = {}): PriceReview => ({ key: 'k', name: 'Breachstone', cat: 'splinters2', ref: 57, live: 155, from: 4, to: 5, ...over })

  it('the move in %, and biggest first', () => {
    expect(movePct(move())).toBe(172)
    expect(movePct(move({ ref: 70, live: 25 }))).toBe(-64)
    const rows = [move({ name: 'a', live: 5 }), move({ name: 'b', live: 155 }), move({ name: 'c', live: 21 })]
    expect(rows.sort(byWorth).map(r => r.name)).toEqual(['b', 'c', 'a'])
  })

  it('a unique base reads its top unique; gem bands and averages have no row', () => {
    const asked: string[] = []
    const find = (ns: string, name: string): NinjaRow | null => { asked.push(`${ns}:${name}`); return ns === 'UNIQUE' && name === 'Sacred Focus' ? { chaos: 65 } : null }
    const base = move({ name: 'Antique Rod', item: { name: 'Antique Rod', cls: 'Wands', type: 'uniques', tier: null, cat: 'uniques', chaos: 65, est: false, full: 1, top: 'Sacred Focus' } })
    expect(ninjaRowOf(base, find)).toEqual({ chaos: 65, category: 'gear' })
    expect(asked).toEqual(['UNIQUE:Sacred Focus'])
    expect(ninjaRowOf(move({ item: { ...base.item!, top: undefined, avg: true } }), find)).toBeNull()
    asked.length = 0
    expect(ninjaRowOf(move(), find)).toBeNull()
    expect(asked).toEqual(['ITEM:Breachstone', 'DIVINATION_CARD:Breachstone', 'UNIQUE:Breachstone'])
  })

  it('PoE 1: the week from the 7-day line, and a gappy line is a thin market', () => {
    lootGame.value = 'poe1'
    // % change from the first day, today last: 57 ex a week ago, 155 now.
    const graph = [0, 4, 10, 40, 90, 130, 172]
    const t = moveTrust(move(), () => ({ chaos: 155, graph }))
    expect(t.week).toHaveLength(7)
    expect(t.week[0]).toBeCloseTo(57, 0)
    expect(t.week[6]).toBeCloseTo(155, 0)
    expect(sparkPoints(t.week).split(' ')).toHaveLength(7)
    const thin = moveTrust(move(), () => ({ chaos: 155, graph: [null, null, null, 0, null, 10, 172] }))
    expect(thin.doubt?.kind).toBe('thin')
  })

  // WOKEPOET-998 (Guy's picks change=A, trend=A, 2026-12-15).
  it('the change chip: ×N from three times up, % below', () => {
    // Launch week's PoE 2 Runemastered Hunting Shoes: 1.2 ex → 1,586 ex.
    expect(changeText(move({ ref: 1.2, live: 1586 }))).toBe('×1,300')
    expect(changeText(move({ ref: 8.4, live: 720 }))).toBe('×86')
    expect(changeText(move({ ref: 10, live: 34 }))).toBe('×3.4')
    expect(changeText(move({ ref: 10, live: 30 }))).toBe('×3')
    // PoE 1: a unique from 50c to 216c, and a drop.
    expect(changeText(move({ ref: 50, live: 216 }))).toBe('×4.3')
    expect(changeText(move({ ref: 57, live: 155 }))).toBe('+172%')
    expect(changeText(move({ ref: 70, live: 25 }))).toBe('\u221264%')
    expect(changeText(move({ ref: 300, live: 10 }))).toBe('\u221297%')
    expect(changeText(move({ ref: 0, live: 10 }))).toBe('')
  })

  it('a unique base priced by its average draws its top unique\'s week, without its doubt', () => {
    const graph = [0, 4, 10, 40, 90, 130, 172]
    const uniques = [
      { name: 'Left Out', chaos: 900, tier: null, counted: false, chase: true, out: true },
      { name: 'Sacred Focus', chaos: 80, tier: null, counted: true, chase: false, out: false },
      { name: 'Cheap One', chaos: 3, tier: null, counted: true, chase: false, out: false }
    ]
    const base = move({ name: 'Antique Rod', item: { name: 'Antique Rod', cls: 'Wands', type: 'uniques', tier: null, cat: 'uniques', chaos: 30, est: false, full: 1, avg: true, of: 3, uniques } })
    const find = (ns: string, name: string): NinjaRow | null => ns === 'UNIQUE' && name === 'Sacred Focus' ? { chaos: 80, graph: [null, null, null, 0, null, 10, 172], list: 2 } : null
    expect(weekRowOf(base, find)?.of).toBe('Sacred Focus')
    const t = moveTrust(base, (ns, name) => find(ns, name) && { ...find(ns, name)!, graph })
    expect(t.week).toHaveLength(7)
    expect(t.week[6]).toBeCloseTo(80, 0)
    expect(t.weekOf).toBe('Sacred Focus')
    // The thin line belongs to the top unique, not the average: no doubt.
    expect(moveTrust(base, find).doubt).toBeNull()
    // No history at all: no week ("no week" on the row).
    expect(moveTrust(base, () => null)).toEqual({ week: [], doubt: null, why: null })
    // A PoE 2 base with its own top unique reads that one, as before.
    lootGame.value = 'poe2'
    const shoes = move({ name: 'Runemastered Hunting Shoes', cat: 'uniques', item: { name: 'Runemastered Hunting Shoes', cls: 'Boots', type: 'uniques', tier: null, cat: 'uniques', chaos: 1.2, est: false, full: 1, top: 'Briarpatch' } })
    const own = moveTrust(shoes, (ns, name) => ns === 'UNIQUE' && name === 'Briarpatch' ? { chaos: 1586, graph } : null)
    expect(own.week).toHaveLength(7)
    expect(own.weekOf).toBeUndefined()
    lootGame.value = 'poe1'
  })

  // WOKEPOET-999 (Guy's picks unit=A, group=A, 2026-12-15).
  it('PoE 2: each price in divines once it is worth one, with the live rate in exalts', () => {
    lootGame.value = 'poe2'
    // poe.ninja's Divine Orb at 300 of its unit, the Exalted Orb at 1: 300 ex.
    const div = lootDivine(300, 1)
    expect(div).toBe(300)
    expect(lootPriceDiv(1.2, div)).toBe('1.2 ex')
    expect(lootPriceDiv(1586, div)).toBe('5.3 div')
    expect(lootPriceDiv(216, div)).toBe('216 ex')
    expect(lootPriceDiv(330, div)).toBe('1.1 div')
    expect(lootPriceDiv(300, div)).toBe('1 div')
    // No exalt rate yet: no divine either, so the exalt price as before.
    expect(lootDivine(300, undefined)).toBeNull()
    expect(lootPriceDiv(1586, null)).toBe('1,586 ex')
    lootGame.value = 'poe1'
  })

  it('PoE 1: divines in chaos, the exalt rate left out', () => {
    lootGame.value = 'poe1'
    const div = lootDivine(200, 7)
    expect(div).toBe(200)
    expect(lootPriceDiv(6200, div)).toBe('31 div')
    expect(lootPriceDiv(10400, div)).toBe('52 div')
    expect(lootPriceDiv(22, div)).toBe('22c')
    expect(lootPriceDiv(30000, div)).toBe('150 div')
    expect(lootPriceDiv(22, lootDivine(0, 7))).toBe('22c')
  })

  it('Going up / down: most steps jumped first, then biggest price', () => {
    const rows = [
      move({ name: 'Small to Normal, pricey', from: 1, to: 2, live: 900 }),
      move({ name: 'Decent to Tink', from: 3, to: 5, live: 50 }),
      move({ name: 'Small to Tink', from: 1, to: 5, live: 20 }),
      move({ name: 'Decent to Big', from: 3, to: 4, live: 60 }),
      move({ name: 'Big to Small', from: 4, to: 1, live: 2 })
    ]
    expect(rows.sort(byJump).map(r => r.name)).toEqual(['Small to Tink', 'Big to Small', 'Decent to Tink', 'Small to Normal, pricey', 'Decent to Big'])
  })
})
