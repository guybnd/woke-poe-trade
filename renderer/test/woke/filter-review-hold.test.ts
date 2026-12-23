// Price review's hold, ticks and the Prices tab (bug hunt 2026-12-15,
// WOKEPOET-1010): a league switch keeps each league's Keeps and waits, the
// Loot tab marks only what review held, a Keep is for the move you kept, Undo
// stays in its league, default ticks follow the row, a folded list's ticks
// count, and each price notice opens its own tab. Run with a PoE 1 card and
// a PoE 2 omen.
import { describe, it, expect, afterAll } from 'vitest'
import { nextTick, ref } from 'vue'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { scaled } from '@/web/woke/loot-filter/loot-strictness'
import { stacksFor } from '@/web/woke/loot-filter/loot-steps'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import type { CurrencySettings } from '@/web/woke/loot-filter/currency-settings'
import { HOLD_MS, OTHER_LEAGUES, SNOOZE_MS, answerReview, heldTitle, holdKey, holdSteps, lastUndo, normalizeHold, oneStep, reviewUndo, undoReview, withHold } from '@/web/woke/loot-filter/step-hold'
import type { ReviewMode, StepHold } from '@/web/woke/loot-filter/step-hold'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { usePicks } from '@/web/woke/loot-filter/picks'
import { startsTicked } from '@/web/woke/loot-filter/price-review'
import { priceNoticeTab } from '@/web/woke/loot-filter/notices'

afterAll(() => { lootGame.value = 'poe1' })

const T0 = Date.UTC(2026, 11, 15, 10)
const H = 3_600_000

const GAMES: Array<{ game: 'poe1' | 'poe2', item: (chaos: number) => CurrencyItem }> = [
  { game: 'poe1', item: chaos => ({ name: 'The Apothecary', cls: 'Divination Cards', type: 'divination', tier: null, cat: 'cards', chaos, est: false, full: 1 }) },
  { game: 'poe2', item: chaos => ({ name: 'Omen of Light', cls: 'Omen', type: 'currency', tier: null, cat: 'omens2', chaos, est: false, full: 1 }) }
]

for (const { game, item } of GAMES) {
  describe(`price review hold (${game})`, () => {
    const setup = () => {
      lootGame.value = game
      const cfg: CurrencySettings = scaled({ ...defaultCurrency(), on: true }, null)
      const one = (c: number) => oneStep(stacksFor(item(c), cfg))
      // A price well inside each step one of it shows at (the middle of its
      // range on a log scale).
      const at: Record<number, number> = {}
      const seen: Record<number, number[]> = {}
      for (let c = 0.01; c < 1e6; c *= 1.02) (seen[one(c)] ??= []).push(c)
      for (const [s, cs] of Object.entries(seen)) at[Number(s)] = Math.sqrt(cs[0] * cs[cs.length - 1])
      // Just under and just over the line from step 3 to 4: a small move.
      const under = seen[3][seen[3].length - 2]
      const over = seen[4][1]
      const run = (chaos: number, hold: StepHold | null, now: number, review: ReviewMode = true, league = 'Keepers') => holdSteps([item(chaos)], cfg, stacksFor, hold, league, now, review)
      return { cfg, at, under, over, one, run, key: holdKey(item(1)) }
    }

    // Finding 6: one saved hold per game, so Standard for an evening wiped
    // every Keep, Ask me later and wait in the league, and each waiting drop
    // then applied by itself.
    it('a league switch and back keeps that league\'s Keeps, waits and prices', () => {
      const { at, run, key } = setup()
      const first = run(at[3], null, T0)
      const asked = run(at[1], first.next, T0 + H)
      expect(asked.review).toHaveLength(1)
      const kept = answerReview(asked.next, asked.review, 'keep', T0 + H)
      // An evening in Standard: its own prices, nothing of Keepers' applies there.
      const std = run(at[1] * 1.1, kept, T0 + 2 * H, true, 'Standard')
      expect(std.next.league).toBe('Standard')
      expect(std.review).toEqual([])
      expect(std.next.o?.Keepers?.k?.[key]).toBe(at[1])
      // Saved and read back, then home: still kept where it was.
      const saved = normalizeHold(JSON.parse(JSON.stringify(std.next)))
      const home = run(at[1], saved, T0 + 3 * H)
      expect(home.next.league).toBe('Keepers')
      expect(home.review).toEqual([expect.objectContaining({ key, kept: true })])
      expect(home.items[0].held?.kept).toBe(true)
      expect(home.next.p[key]).toBe(at[3])
      // And Standard's is aside in turn.
      expect(home.next.o?.Standard?.p[key]).toBe(at[1] * 1.1)
      expect(home.next.o?.Keepers).toBeUndefined()
    })

    it('a move waiting for you still waits after a league switch and back', () => {
      const { at, run, key } = setup()
      const first = run(at[3], null, T0)
      const asked = run(at[1], first.next, T0 + H)
      const later = answerReview(asked.next, asked.review, 'snooze', T0 + H)
      const std = run(at[2], later, T0 + 2 * H, true, 'Standard')
      const home = run(at[1], std.next, T0 + 3 * H)
      expect(home.review).toEqual([expect.objectContaining({ key, snoozed: T0 + H + SNOOZE_MS })])
      const again = run(at[1], home.next, T0 + H + SNOOZE_MS + 1)
      expect(again.items[0].held?.review).toBe(true)
      expect(again.next.p[key]).toBe(at[3])
    })

    it('a hold saved before (one league, no `o`) reads as that league\'s and goes aside on a switch', () => {
      const { at, run, key } = setup()
      const old = { league: 'Keepers', p: { [key]: at[3] }, s: {}, h: { [key]: 1 }, r: {}, k: { [key]: at[1] }, kt: { [key]: T0 }, z: {} }
      const read = normalizeHold(JSON.parse(JSON.stringify(old)))!
      expect(read).toEqual(old)
      const same = run(at[1], read, T0 + H)
      expect(same.review).toEqual([expect.objectContaining({ key, kept: true })])
      const std = run(at[2], read, T0 + H, true, 'Standard')
      expect(std.next.o?.Keepers).toMatchObject({ p: { [key]: at[3] }, k: { [key]: at[1] } })
      expect(run(at[1], std.next, T0 + 2 * H).review).toEqual([expect.objectContaining({ key, kept: true })])
    })

    it(`keeps the last ${OTHER_LEAGUES} other leagues, newest last`, () => {
      const { at, run } = setup()
      let hold: StepHold | null = null
      for (const league of ['A', 'B', 'C', 'D', 'E', 'F', 'G']) hold = run(at[2], hold, T0, true, league).next
      expect(hold!.league).toBe('G')
      expect(Object.keys(hold!.o!)).toEqual(['B', 'C', 'D', 'E', 'F'].slice(-OTHER_LEAGUES))
      // Back to an old one: it comes out, the one left goes in last.
      const back = run(at[2], hold, T0, true, 'D').next
      expect(Object.keys(back.o!)).toEqual(['C', 'E', 'F', 'G'].slice(-OTHER_LEAGUES))
      // A broken aside entry is dropped, the rest read.
      const read = normalizeHold({ ...back, o: { ...back.o, X: { p: 'no' } } })!
      expect(Object.keys(read.o!)).toEqual(Object.keys(back.o!))
    })

    // Finding 10: the Loot tab said "You kept it here" on an item sticky
    // steps held while review was off (its Keep is saved for later).
    it('with review off, an item held by sticky steps isn\'t marked kept', () => {
      const { at, under, over, run, key } = setup()
      const first = run(under, null, T0)
      const asked = run(at[1], first.next, T0 + H)
      const kept = answerReview(asked.next, asked.review, 'keep', T0 + H)
      // Off: the Keep is saved; a rise past the line is held a day by sticky steps.
      const off = run(over, kept, T0 + 2 * H, false)
      expect(off.next.k?.[key]).toBe(at[1])
      expect(off.items[0].held).toBeDefined()
      expect(off.items[0].held?.kept).toBeUndefined()
      const [row] = withHold([item(over)], normalizeHold(JSON.parse(JSON.stringify(off.next))))
      expect(row.held).toBeDefined()
      expect(row.held?.kept).toBeUndefined()
      expect(heldTitle(row.held!)).toMatch(/^Held/)
    })

    it('under "Review drops only", a rise held by sticky steps isn\'t marked kept or later, and an old Ask me later isn\'t carried', () => {
      const { at, under, over, run, key } = setup()
      const first = run(under, null, T0)
      const asked = run(at[1], first.next, T0 + H)
      const later = answerReview(asked.next, asked.review, 'snooze', T0 + H)
      // The snooze ran out; the price rose instead: it passes.
      const rise = run(over, later, T0 + H + SNOOZE_MS + 1, 'drops')
      expect(rise.review).toEqual([])
      expect(rise.next.z?.[key]).toBeUndefined()
      const [row] = withHold([item(over)], rise.next)
      expect(row.held).toBeDefined()
      expect(row.held?.snoozed).toBeUndefined()
      // A Keep carried for that rise doesn't mark it either.
      const kept = answerReview(asked.next, asked.review, 'keep', T0 + H)
      const rise2 = run(over, kept, T0 + 2 * H, 'drops')
      expect(rise2.next.k?.[key]).toBe(at[1])
      expect(withHold([item(over)], rise2.next)[0].held).toBeDefined()
      expect(withHold([item(over)], rise2.next)[0].held?.kept).toBeUndefined()
    })

    // Finding 14: a Keep stored only the price it was kept against, so after
    // the item rose to another step, the next drop to the same step was
    // taken as kept and held silently.
    it('a Keep is for the move you kept: after a rise to another step, a drop asks again', () => {
      const { at, one, run, key } = setup()
      expect(at[4]).toBeLessThan(at[3] * 10)
      const first = run(at[3], null, T0)
      const asked = run(at[2], first.next, T0 + H, 'drops')
      expect(asked.review).toHaveLength(1)
      const kept = answerReview(asked.next, asked.review, 'keep', T0 + H)
      // A rise passes under drops only: at once on a 3x jump, else after a
      // day past the line.
      let up = run(at[4], kept, T0 + 2 * H, 'drops')
      if (one(up.next.p[key]) !== 4) up = run(at[4], up.next, T0 + 2 * H + HOLD_MS + 1, 'drops')
      expect(one(up.next.p[key])).toBe(4)
      expect(up.next.k?.[key]).toBe(at[2])
      // The same drop again, now from 4: it asks.
      const down = run(at[2], up.next, T0 + 3 * H + HOLD_MS, 'drops')
      expect(down.review).toEqual([expect.objectContaining({ key, from: 4, to: 2 })])
      expect(down.review[0].kept).toBeUndefined()
      expect(down.items[0].held?.review).toBe(true)
      // The move you kept still holds quietly while it stays that move.
      const still = run(at[2] * 1.05, kept, T0 + 2 * H, 'drops')
      expect(still.review).toEqual([expect.objectContaining({ key, kept: true })])
      expect(kept.kf?.[key]).toBe(at[3])
      // Undo of a Keep takes the from-price back too.
      const undo = reviewUndo(asked.next, [key])
      expect(undoReview(kept, undo)!.kf?.[key]).toBeUndefined()
    })
  })
}

// Finding 22a: Undo after a league switch took the other league's answer off
// the list and did nothing.
describe('Undo on the Prices tab stays in its league', () => {
  it('finds the newest answer in the league played now, or none', () => {
    const hold = (league: string): StepHold => ({ league, p: {}, s: {}, h: {} })
    const undo = (league: string) => reviewUndo(hold(league), ['k'])
    const list = [undo('Keepers'), undo('Keepers'), undo('Standard')]
    expect(lastUndo(list, hold('Keepers'))).toBe(1)
    expect(lastUndo(list, hold('Standard'))).toBe(2)
    expect(lastUndo([undo('Standard')], hold('Keepers'))).toBe(-1)
    expect(lastUndo(list, null)).toBe(-1)
  })
})

interface Row { id: string, to: number, doubt?: boolean }
const btn = (shiftKey = false) => ({ target: {}, shiftKey }) as unknown as MouseEvent

// Finding 9: a row's default tick was read the first time it was seen, so a
// row that turned doubtful (or into a move to Hidden) stayed ticked for Apply.
describe('default ticks follow the row until you tick it yourself', () => {
  it('a row that turns doubtful or would hide an item loses its default tick', async () => {
    const list = ref<Row[]>([{ id: 'a', to: 3 }, { id: 'b', to: 3 }, { id: 'c', to: 3 }])
    const p = usePicks(() => list.value, r => r.id, r => startsTicked(r, r.doubt === true))
    expect(p.picked.value.map(r => r.id)).toEqual(['a', 'b', 'c'])
    list.value = [{ id: 'a', to: 3, doubt: true }, { id: 'b', to: 0 }, { id: 'c', to: 3 }]
    await nextTick()
    expect(p.picked.value.map(r => r.id)).toEqual(['c'])
    // Sure again: ticked again.
    list.value = [{ id: 'a', to: 3 }, { id: 'b', to: 0 }, { id: 'c', to: 3 }]
    await nextTick()
    expect(p.picked.value.map(r => r.id)).toEqual(['a', 'c'])
  })

  it('a row you ticked or unticked keeps your tick', async () => {
    const list = ref<Row[]>([{ id: 'a', to: 3 }, { id: 'b', to: 0 }])
    const p = usePicks(() => list.value, r => r.id, r => startsTicked(r, r.doubt === true))
    p.click(btn(), 0)
    p.click(btn(), 1)
    expect(p.picked.value.map(r => r.id)).toEqual(['b'])
    list.value = [{ id: 'a', to: 3 }, { id: 'b', to: 0, doubt: true }]
    await nextTick()
    expect(p.picked.value.map(r => r.id)).toEqual(['b'])
    // Answered and back: its default again.
    p.forget([list.value[1]])
    list.value = [{ id: 'a', to: 3 }, { id: 'b', to: 0 }]
    await nextTick()
    expect(p.picked.value.map(r => r.id)).toEqual([])
  })
})

// Finding 15: a folded list's header box showed its rows ticked, but the bar
// counted 0 and Apply skipped them.
describe('a folded list\'s ticks', () => {
  it('count on the bar and in Apply, like its header box shows; Shift + Click counts the rows on screen', () => {
    const rows: Row[] = ['up1', 'up2', 'down1', 'down2'].map(id => ({ id, to: 3 }))
    const open = ref(true)
    const shown = () => open.value ? rows : rows.slice(2)
    const p = usePicks(() => rows, r => r.id, () => false, shown)
    p.toggleRows(rows.slice(0, 2))
    open.value = false
    expect(p.stateOf(rows.slice(0, 2))).toBe('all')
    expect(p.picked.value.map(r => r.id)).toEqual(['up1', 'up2'])
    // On screen now: down1, down2. A click and a Shift + Click over those.
    p.click(btn(), 0)
    p.click(btn(true), 1)
    expect(p.picked.value.map(r => r.id)).toEqual(['up1', 'up2', 'down1', 'down2'])
    p.allOrNone()
    expect(p.picked.value).toEqual([])
  })
})

// Finding 5: the What's new line and the "N items would move" notice opened
// the Loot tab unless the mode was Review all; under Review all the safety
// net and old-prices notices opened the review list.
describe('each price notice opens its own tab', () => {
  it('our own filter: moves waiting on Prices, the safety net and old prices on Loot', () => {
    expect(priceNoticeTab('prices', true)).toBe('prices')
    for (const id of ['safety', 'net-prices', 'prices-old']) expect(priceNoticeTab(id, true)).toBe('currency')
  })
  it('a filter file: all on its Prices tab', () => {
    for (const id of ['prices', 'safety', 'net-prices', 'prices-old']) expect(priceNoticeTab(id, false)).toBe('prices')
  })
})
