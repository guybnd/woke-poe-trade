// Review price moves (step-hold.ts, Guy 2026-12-15): an optional mode where a
// price that would move a Loot item to other steps waits on the Prices tab
// until you Apply or Keep it. Run with a PoE 1 card and a PoE 2 omen.
import { describe, it, expect, afterAll } from 'vitest'
import { defaultCurrency, normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import { scaled } from '@/web/woke/loot-filter/loot-strictness'
import { stacksFor, stepOfPile, stepStarts } from '@/web/woke/loot-filter/loot-steps'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import type { CurrencySettings } from '@/web/woke/loot-filter/currency-settings'
import { HOLD_JUMP, HOLD_MS, answerReview, heldTitle, holdKey, holdSteps, normalizeHold, withHold } from '@/web/woke/loot-filter/step-hold'
import type { StepHold } from '@/web/woke/loot-filter/step-hold'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { stepChanges } from '@/web/woke/loot-filter/history-words'

afterAll(() => { lootGame.value = 'poe1' })

const T0 = Date.UTC(2026, 11, 15, 10)

const GAMES: Array<{ game: 'poe1' | 'poe2', item: (chaos: number) => CurrencyItem }> = [
  { game: 'poe1', item: chaos => ({ name: 'The Apothecary', cls: 'Divination Cards', type: 'divination', tier: null, cat: 'cards', chaos, est: false, full: 1 }) },
  { game: 'poe2', item: chaos => ({ name: 'Omen of Light', cls: 'Omen', type: 'currency', tier: null, cat: 'omens2', chaos, est: false, full: 1 }) }
]

for (const { game, item } of GAMES) {
  describe(`review price moves (${game})`, () => {
    const setup = () => {
      lootGame.value = game
      const cfg: CurrencySettings = scaled({ ...defaultCurrency(), on: true }, null)
      const starts = stepStarts(cfg, item(1).cat)
      const line = starts[2]
      const stepAt = (it: CurrencyItem) => stepOfPile(stacksFor(it, cfg), 1)
      const run = (chaos: number, hold: StepHold | null, now: number, review = true) => holdSteps([item(chaos)], cfg, stacksFor, hold, 'League', now, review)
      return { cfg, line, stepAt, run, key: holdKey(item(1)) }
    }

    it('a move to other steps waits, even after a day and a 3x jump', () => {
      const { line, stepAt, run, key } = setup()
      const first = run(line * 0.9, null, T0)
      const low = stepAt(first.items[0])
      const later = run(line * 0.9 * HOLD_JUMP * 2, first.next, T0 + 3 * HOLD_MS)
      expect(stepAt(later.items[0])).toBe(low)
      expect(later.items[0].held?.review).toBe(true)
      expect(later.review).toHaveLength(1)
      expect(later.review[0]).toMatchObject({ key, name: item(1).name, ref: line * 0.9, live: line * 0.9 * HOLD_JUMP * 2 })
      expect(later.review[0].to).toBeGreaterThan(later.review[0].from)
      expect(heldTitle(later.items[0].held!)).toMatch(/^Waiting for you/)
    })

    it('without review the same jump moves by itself (automatic stays the default)', () => {
      const { line, stepAt, run } = setup()
      const first = run(line * 0.9, null, T0, false)
      const later = run(line * 0.9 * HOLD_JUMP * 2, first.next, T0 + 3_600_000, false)
      expect(stepAt(later.items[0])).toBeGreaterThan(stepAt(first.items[0]))
      expect(later.review).toEqual([])
      expect(normalizeCurrency({ ...defaultCurrency() }).review).toBeUndefined()
    })

    it('a move within the same steps never asks', () => {
      const { line, run } = setup()
      const first = run(line * 1.5, null, T0)
      const later = run(line * 1.4, first.next, T0 + 3_600_000)
      expect(later.review).toEqual([])
      expect(later.items[0].held).toBeUndefined()
    })

    it('Apply moves it to today\'s price', () => {
      const { line, stepAt, run, key } = setup()
      const first = run(line * 0.9, null, T0)
      const asked = run(line * 4, first.next, T0 + 3_600_000)
      const applied = answerReview(asked.next, asked.review, 'apply')
      expect(applied.p[key]).toBe(line * 4)
      expect(applied.r?.[key]).toBeUndefined()
      const after = run(line * 4, applied, T0 + 7_200_000)
      expect(after.review).toEqual([])
      expect(stepAt(after.items[0])).toBe(stepAt(item(line * 4)))
    })

    it('Keep holds it, quietly, until the price moves it to yet other steps', () => {
      const { line, stepAt, run, key } = setup()
      const first = run(line * 0.9, null, T0)
      const low = stepAt(first.items[0])
      const asked = run(line * 4, first.next, T0 + 3_600_000)
      const kept = answerReview(asked.next, asked.review, 'keep')
      const stillKept = run(line * 4.1, kept, T0 + 2 * HOLD_MS)
      expect(stepAt(stillKept.items[0])).toBe(low)
      expect(stillKept.items[0].held?.kept).toBe(true)
      expect(stillKept.review).toEqual([expect.objectContaining({ key, kept: true })])
      // The Loot tab marks it, and the file reads it back.
      const back = normalizeHold(JSON.parse(JSON.stringify(stillKept.next)))!
      expect(back.k?.[key]).toBe(line * 4)
      expect(withHold([item(line * 4.1)], back)[0].held?.kept).toBe(true)
      // Back near the old price: nothing to ask, and the keep is done.
      const home = run(line * 0.9, stillKept.next, T0 + 3 * HOLD_MS)
      expect(home.review).toEqual([])
      expect(home.next.k?.[key]).toBeUndefined()
    })

    it('Let it move asks again', () => {
      const { line, run } = setup()
      const first = run(line * 0.9, null, T0)
      const asked = run(line * 4, first.next, T0 + 3_600_000)
      const kept = answerReview(asked.next, asked.review, 'keep')
      const freed = answerReview(kept, asked.review, 'unkeep')
      const again = run(line * 4, freed, T0 + 7_200_000)
      expect(again.review).toHaveLength(1)
      expect(again.review[0].kept).toBeUndefined()
      expect(again.items[0].held?.review).toBe(true)
    })

    it('turning review off and on again keeps your Keeps', () => {
      const { line, run, key } = setup()
      const first = run(line * 0.9, null, T0)
      // Over the line, but no 3x jump: off, sticky steps hold it for a day.
      const asked = run(line * 2, first.next, T0 + 3_600_000)
      const kept = answerReview(asked.next, asked.review, 'keep')
      const off = run(line * 2, kept, T0 + 7_200_000, false)
      expect(off.next.k?.[key]).toBe(line * 2)
      const back = run(line * 2, off.next, T0 + 10_800_000)
      expect(back.review).toEqual([expect.objectContaining({ key, kept: true })])
    })

    it('a price gone for a while keeps your keep', () => {
      const { line, run, key } = setup()
      const first = run(line * 0.9, null, T0)
      const asked = run(line * 4, first.next, T0 + 3_600_000)
      const kept = answerReview(asked.next, asked.review, 'keep')
      const gone = holdSteps([], setup().cfg, stacksFor, kept, 'League', T0 + 7_200_000, true)
      expect(gone.next.k?.[key]).toBe(line * 4)
    })
  })
}

describe('review price moves in History', () => {
  it('turning it on reads as a change on the Prices chip', () => {
    const before = { presets: { currency: { ...defaultCurrency(), on: true } } }
    const after = { presets: { currency: { ...defaultCurrency(), on: true, review: true as const } } }
    const changes = stepChanges(before as never, after as never)
    expect(changes).toContainEqual(expect.objectContaining({ tab: 'prices', what: 'price moves', from: 'Automatic', to: 'Review first' }))
  })
})
