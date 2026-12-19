import { describe, expect, it } from 'vitest'
import {
  DEFAULT_CHEAP_UNDER, IDLE_END_MS, MAX_SIMULATED_DECKS, cardFilterOf, REPLAY_MAX_MS, calibration, markSeen, replaySince, expectedValue, isBigHit, isOver, luckPercentile, luckRank, openOrSell, ownAverage,
  parseCardLine, recordPrice, runningResult, savedOrToday, setCardEdit, startSession, toRecord, totals, withEdits
} from '@/web/woke/stacked-decks/deck'
import type { PriceOf } from '@/web/woke/stacked-decks/deck'
import { WEIGHTS, dropChance, isCommonCard } from '@/web/woke/stacked-decks/weights'
import { dropRateHeld, guardCardPrice, withoutHeld } from '@/web/woke/stacked-decks/guard'

const PRICES: Record<string, number> = { 'Rain of Chaos': 0.5, 'The Lover': 1, 'Her Mask': 2, 'The Doctor': 900 }
const price: PriceOf = name => PRICES[name] ?? null

describe('parseCardLine', () => {
  it('reads the card from the Client.txt line', () => {
    expect(parseCardLine('2026/11/08 18:04:11 3725546 1186a8a3 [INFO Client 4567] : Card drawn from the deck: <divination>{The Doctor}')).toBe('The Doctor')
    expect(parseCardLine("2026/11/08 18:04:11 1 a [INFO Client 1] : Card drawn from the deck: <divination>{The Wolven King's Bite}")).toBe("The Wolven King's Bite")
  })

  it('ignores other lines, and chat that only quotes it', () => {
    expect(parseCardLine('2026/11/08 18:04:11 1 a [INFO Client 1] : You have entered Strand.')).toBeNull()
    expect(parseCardLine('2026/11/08 18:04:11 1 a [INFO Client 1] @From Someone: Card drawn from the deck: <divination>{The Doctor}')).toBeNull()
  })
})

describe('totals', () => {
  const draws = ['Rain of Chaos', 'Rain of Chaos', 'The Doctor', 'Her Mask', 'Unknown Card']

  it('adds up spent, got and the result, by card total', () => {
    const t = totals(draws, price, 3)
    expect(t.decks).toBe(5)
    expect(t.spent).toBe(15)
    expect(t.got).toBe(903)
    expect(t.result).toBe(888)
    expect(t.unpriced).toBe(1)
    expect(t.rows.map(r => r.name)).toEqual(['The Doctor', 'Her Mask', 'Rain of Chaos', 'Unknown Card'])
    expect(t.rows.find(r => r.name === 'Rain of Chaos')).toMatchObject({ qty: 2, total: 1 })
  })

  it('takes one copy of the best card off for "without top card"', () => {
    const t = totals(draws, price, 3)
    expect(t.top?.name).toBe('The Doctor')
    expect(t.withoutTop).toBe(888 - 900)
  })

  it('has no spent or result without a deck price', () => {
    const t = totals(draws, price, null)
    expect(t.spent).toBeNull()
    expect(t.result).toBeNull()
    expect(t.withoutTop).toBeNull()
  })
})

describe('cheap cards', () => {
  const draws = ['Rain of Chaos', 'Rain of Chaos', 'The Doctor', 'Her Mask', 'Unknown Card']

  it('defaults to under 2c, counted, for old configs too', () => {
    expect(cardFilterOf({})).toEqual({ under: DEFAULT_CHEAP_UNDER, count: true })
    expect(cardFilterOf(undefined)).toEqual({ under: 2, count: true })
    expect(cardFilterOf({ cheapUnder: 0, countCheap: false })).toEqual({ under: 0, count: false })
    expect(cardFilterOf({ cheapUnder: NaN })).toEqual({ under: 2, count: true })
  })

  it('folds cards under the cut-off out of the list but keeps them in the totals', () => {
    const t = totals(draws, price, 3, { under: 2, count: true })
    expect(t.rows.map(r => r.name)).toEqual(['The Doctor', 'Her Mask', 'Unknown Card'])
    expect(t.cheap.map(r => r.name)).toEqual(['Rain of Chaos'])
    expect(t.cheapQty).toBe(2)
    expect(t.cheapChaos).toBe(1)
    expect(t.got).toBe(903)
    expect(t.result).toBe(888)
  })

  it('leaves them out of Got and Result when not counted', () => {
    const t = totals(draws, price, 3, { under: 2, count: false })
    expect(t.got).toBe(902)
    expect(t.result).toBe(887)
    expect(t.withoutTop).toBe(887 - 900)
    expect(t.unpriced).toBe(1)
  })

  it('never takes a top card that is left out', () => {
    const t = totals(['Rain of Chaos', 'The Lover'], price, 1, { under: 2, count: false })
    expect(t.top).toBeNull()
    expect(t.result).toBe(-2)
    expect(t.withoutTop).toBe(-2)
  })

  it('folds a common card poe.ninja leaves out, once other prices are in', () => {
    const common = (name: string) => name === 'Unknown Card'
    const t = totals(draws, price, 3, { under: 2, count: true }, common)
    expect(t.rows.map(r => r.name)).toEqual(['The Doctor', 'Her Mask'])
    expect(t.cheap.map(r => r.name)).toEqual(['Rain of Chaos', 'Unknown Card'])
    expect(t.cheapQty).toBe(3)
    expect(t.cheapChaos).toBe(1)
    expect(t.unpriced).toBe(1)
    expect(t.got).toBe(903)
    // A rare one stays listed; so does every card before prices load.
    expect(totals(draws, price, 3, { under: 2, count: true }).rows.map(r => r.name)).toContain('Unknown Card')
    expect(totals(draws, () => null, null, { under: 2, count: true }, () => true).cheap).toEqual([])
    expect(totals(draws, price, 3, { under: 0, count: true }, common).cheap).toEqual([])
  })

  it('knows the common deck cards poe.ninja leaves out', () => {
    for (const name of ['The Carrion Crow', 'Her Mask', 'Thunderous Skies', 'Glimmer of Hope', 'The Inoculated', 'The Deal']) expect(isCommonCard(name)).toBe(true)
    for (const name of ['The Doctor', 'The Apothecary', 'Unknown Card']) expect(isCommonCard(name)).toBe(false)
  })

  it('lists every card at 0', () => {
    const t = totals(draws, price, 3, { under: 0, count: false })
    expect(t.cheapQty).toBe(0)
    expect(t.got).toBe(903)
  })

  it('leaves them out of the chart only when not counted', () => {
    const d = ['Rain of Chaos', 'The Doctor', 'Her Mask']
    expect(runningResult(d, price, 3, 120, { under: 2, count: true })).toEqual([-2.5, 894.5, 893.5])
    expect(runningResult(d, price, 3, 120, { under: 2, count: false })).toEqual([-3, 894, 893])
  })
})

describe('runningResult', () => {
  it('is the result after each deck', () => {
    expect(runningResult(['Rain of Chaos', 'The Doctor', 'Her Mask'], price, 3)).toEqual([-2.5, 894.5, 893.5])
  })

  it('thins long sessions and keeps the last point', () => {
    const draws = Array.from({ length: 1000 }, () => 'The Lover')
    const pts = runningResult(draws, price, 3, 100)
    expect(pts.length).toBeLessThanOrEqual(101)
    expect(pts[pts.length - 1]).toBe(-2000)
  })
})

describe('sessions', () => {
  it('end after 15 minutes without a card', () => {
    const s = startSession(1000, 'Allflame', 3, 180)
    expect(isOver(s, 1000 + IDLE_END_MS - 1)).toBe(false)
    expect(isOver(s, 1000 + IDLE_END_MS)).toBe(true)
  })

  it('save with their prices, which a record keeps', () => {
    const s = startSession(1000, 'Allflame', null, null)
    s.draws.push('The Doctor', 'Rain of Chaos', 'Rain of Chaos')
    const r = toRecord(s, 2000, price, 3, 180)
    expect(r).toMatchObject({ decks: 3, deckChaos: 3, divine: 180, endedAt: 2000, league: 'Allflame' })
    expect(r.cards).toEqual([{ name: 'The Doctor', qty: 1, chaos: 900 }, { name: 'Rain of Chaos', qty: 2, chaos: 0.5 }])
    expect(recordPrice(r)('The Doctor')).toBe(900)
    expect(recordPrice(r)('Her Mask')).toBeNull()
  })
})

describe('ownAverage (D1) and openOrSell (C1)', () => {
  // 200 decks: 199 Lovers (1c) and one Doctor (900c).
  const records = [{ decks: 200, cards: [{ name: 'The Lover', qty: 199, chaos: 1 }, { name: 'The Doctor', qty: 1, chaos: 900 }] }]

  it('averages at today\'s prices, and without the luckiest 1%', () => {
    const own = ownAverage(records, price)!
    expect(own.decks).toBe(200)
    expect(own.perDeck).toBeCloseTo((199 + 900) / 200)
    // 1% of 200: the Doctor and one Lover come off.
    expect(own.perDeckTrimmed).toBeCloseTo(198 / 198)
  })

  it('says open, open for luck, or sell', () => {
    const own = ownAverage(records, price)!
    expect(openOrSell(own, 0.5)).toBe('open')
    expect(openOrSell(own, 3)).toBe('luck')
    expect(openOrSell(own, 6)).toBe('sell')
  })

  it('has nothing to say without decks', () => {
    expect(ownAverage([], price)).toBeNull()
  })
})

describe('community weights (D2) and luck (C3)', () => {
  const tiny = { patch: 't', samples: 1, weights: { 'Rain of Chaos': 3, 'The Doctor': 1 } }

  it('expects the weighted value of a deck', () => {
    const e = expectedValue(tiny, price)!
    expect(e.perDeck).toBeCloseTo(0.75 * 0.5 + 0.25 * 900)
    expect(e.unpricedShare).toBe(0)
  })

  it('bundles the Prohibited Library weights', () => {
    expect(Object.keys(WEIGHTS.weights).length).toBeGreaterThan(300)
    expect(WEIGHTS.weights['Rain of Chaos']).toBeGreaterThan(WEIGHTS.weights['The Doctor'] ?? 0)
  })

  it('calibrates the weights by your own decks only once there are enough', () => {
    const e = expectedValue(tiny, price)!
    expect(calibration({ decks: 100, perDeck: 400, perDeckTrimmed: 400 }, e)).toBe(1)
    expect(calibration({ decks: 600, perDeck: e.perDeck * 1.2, perDeckTrimmed: 1 }, e)).toBeCloseTo(1.2)
    // A wild ratio is kept in range.
    expect(calibration({ decks: 600, perDeck: 1e6, perDeckTrimmed: 1e6 }, e)).toBe(1.6)
  })

  it('puts a session among simulated ones, the same way every time', () => {
    const e = expectedValue({ patch: 't', samples: 1, weights: { 'Rain of Chaos': 1, 'The Lover': 1 } }, price)!
    // 10 decks of 0.5c or 1c: all Lovers is as lucky as it gets.
    expect(luckPercentile(e, 10, 10, 1, 7)).toBeGreaterThan(0.99)
    expect(luckPercentile(e, 10, 5, 1, 7)).toBeLessThan(0.01)
    const mid = luckPercentile(e, 10, 7.5, 1, 7)!
    expect(mid).toBeGreaterThan(0.3)
    expect(mid).toBeLessThan(0.7)
    expect(luckPercentile(e, 10, 7.5, 1, 7)).toBe(mid)
  })

  it('tags the gauge top or bottom, never 0%', () => {
    expect(luckRank(0.95)).toEqual({ text: 'top 5%', lucky: true })
    expect(luckRank(0.5)).toEqual({ text: 'top 50%', lucky: true })
    expect(luckRank(0.2)).toEqual({ text: 'bottom 20%', lucky: false })
    expect(luckRank(1)).toEqual({ text: 'top 1%', lucky: true })
    expect(luckRank(0)).toEqual({ text: 'bottom 1%', lucky: false })
  })
})

describe('luck for long sessions', () => {
  it('uses a normal curve past the simulation cap', () => {
    const e = expectedValue({ patch: 't', samples: 1, weights: { 'Rain of Chaos': 1, 'The Lover': 1 } }, price)!
    const n = MAX_SIMULATED_DECKS * 2
    expect(luckPercentile(e, n, 0.75 * n)).toBeCloseTo(0.5, 2)
    expect(luckPercentile(e, n, 0.75 * n + 100)).toBeGreaterThan(0.99)
  })
})

describe('replay marks', () => {
  const T = new Date(2026, 10, 8, 18, 4, 11).getTime()
  const a = '2026/11/08 18:04:11 1 a [INFO Client 1] : Card drawn from the deck: <divination>{The Lover}'
  const b = '2026/11/08 18:04:11 2 a [INFO Client 1] : Card drawn from the deck: <divination>{The Lover}'

  it('counts a line once, and another line of the same second', () => {
    const w = { seenUntil: null as number | null, seenLines: [] as string[] }
    expect(markSeen(w, a, T)).toBe(true)
    expect(markSeen(w, a, T)).toBe(false)
    expect(markSeen(w, b, T + 400)).toBe(true)
    expect(w).toEqual({ seenUntil: T, seenLines: [a, b] })
    expect(markSeen(w, 'later', T + 1000)).toBe(true)
    expect(w.seenLines).toEqual(['later'])
  })

  it('replays from the second of the last card, at most half a day back', () => {
    expect(replaySince(T, T + 60_000)).toBe(T - 1000)
    expect(replaySince(T, T + REPLAY_MAX_MS * 3)).toBe(T + REPLAY_MAX_MS * 2)
    expect(replaySince(null, T)).toBeNull()
  })
})

describe('isBigHit', () => {
  it('is at or above the line in divines', () => {
    expect(isBigHit(180, 180, 1)).toBe(true)
    expect(isBigHit(179, 180, 1)).toBe(false)
    expect(isBigHit(900, null, 1)).toBe(false)
    expect(isBigHit(null, 180, 1)).toBe(false)
  })
})

describe('guardCardPrice', () => {
  it("doesn't count a price poe.ninja had on one day only (Thirst for Knowledge at 14,139c)", () => {
    expect(guardCardPrice(14139, [null, null, null, null, null, null, 0], 30)).toEqual({ ninja: 14139, chaos: null, kind: 'one-day' })
  })

  it('counts a sudden step at the usual price', () => {
    // 1c for five days, then 200c.
    const g = [-99.5, -99.5, -99.5, -99.5, -99.5, -99.5, 0]
    const h = guardCardPrice(200, g, 30)
    expect(h?.kind).toBe('spike')
    expect(h?.chaos).toBeCloseTo(1)
  })

  it('keeps a steady price, a thin one and a cheap one-day one', () => {
    expect(guardCardPrice(165.8, [18.69, 35.62, 37.53, 35.85, 32.92, 29.36, 21.21], 30)).toBeNull()
    expect(guardCardPrice(4, [null, 21.08, 6.87, 193.8, 317.7, 92.19, 500.0], 30)).toBeNull()
    expect(guardCardPrice(3, [null, null, null, null, null, null, 0], 30)).toBeNull()
  })
})

describe('drop-rate check', () => {
  const steady = [0, 0, 0, 0, 0, 0, 0]
  const deck = (name: string) => ({ chance: dropChance(name), deckChaos: 3 })

  it("doesn't count a common card priced like a rare one, even when poe.ninja's line is steady (Loyalty at 53 div)", () => {
    // Loyalty drops in about 1 in 45 decks: 10,000c would be ~220c a deck from it alone.
    expect(1 / dropChance('Loyalty')).toBeLessThan(60)
    expect(guardCardPrice(10_000, steady, 30, deck('Loyalty'))).toEqual({ ninja: 10_000, chaos: null, kind: 'drop-rate' })
    // No earlier price on poe.ninja's line either.
    expect(guardCardPrice(10_000, [null, null, 0, 0, 0, 0, 0], 30, deck('Loyalty'))?.kind).toBe('drop-rate')
  })

  it('a fake that climbs again after days counts as 0, not at the earlier fake', () => {
    // 10,000c for five days, then 60,000c: the line check alone would count 10,000c.
    const climbed = [-83.3, -83.3, -83.3, -83.3, -83.3, -83.3, 0]
    expect(guardCardPrice(60_000, climbed, 30)?.chaos).toBeCloseTo(10_000, -2)
    expect(guardCardPrice(60_000, climbed, 30, deck('Loyalty'))).toEqual({ ninja: 60_000, chaos: null, kind: 'drop-rate' })
  })

  it("a one-day price keeps its own reason (the line check's comes first)", () => {
    expect(guardCardPrice(14139, [null, null, null, null, null, null, 0], 30, deck('Thirst for Knowledge'))?.kind).toBe('one-day')
  })

  it('keeps real prices: a cheap common card, a rare card at a high price', () => {
    expect(guardCardPrice(2, steady, 30, deck('Loyalty'))).toBeNull()
    expect(guardCardPrice(19, steady, 30, deck('Matryoshka'))).toBeNull()
    expect(guardCardPrice(8_000, steady, 30, deck('The Doctor'))).toBeNull()
  })

  it('needs a deck price and a weight', () => {
    expect(guardCardPrice(10_000, steady, 30, { chance: dropChance('Loyalty'), deckChaos: null })).toBeNull()
    expect(guardCardPrice(10_000, steady, 30, { chance: dropChance('Not A Card'), deckChaos: 3 })).toBeNull()
    expect(dropRateHeld(null, dropChance('Loyalty'), 3)).toBeNull()
  })

  it('a session saved with the fake price counts the card as 0', () => {
    const saved: PriceOf = name => name === 'Loyalty' ? 10_000 : 2
    const px = withoutHeld(saved, name => dropRateHeld(saved(name), dropChance(name), 3))
    expect(px('Loyalty')).toBeNull()
    expect(px('Rain of Chaos')).toBe(2)
  })
})

describe('withoutHeld', () => {
  it("drops a saved price that today's check still calls fake, and only that", () => {
    const saved: PriceOf = name => ({ 'Thirst for Knowledge': 14000, 'The Doctor': 900, 'Old Card': 3 } as Record<string, number>)[name] ?? null
    const held = (name: string) => name === 'Thirst for Knowledge' ? { ninja: 14139, chaos: null, kind: 'one-day' as const } : name === 'Old Card' ? { ninja: 400, chaos: 2, kind: 'spike' as const } : null
    const px = withoutHeld(saved, held)
    expect(px('Thirst for Knowledge')).toBeNull()
    expect(px('The Doctor')).toBe(900)
    // Saved before the spike: its own price stands.
    expect(px('Old Card')).toBe(3)
  })
})

describe('your edits (the shared line item)', () => {
  const draws = ['Rain of Chaos', 'Rain of Chaos', 'The Doctor', 'Her Mask', 'Unknown Card']

  it('a card left out stays listed, struck, and counts nowhere', () => {
    const t = totals(draws, price, 3, null, undefined, { 'The Doctor': { out: true } })
    const doctor = t.rows.find(r => r.name === 'The Doctor')!
    expect(doctor.out).toBe(true)
    expect(doctor.total).toBe(900)
    expect(t.got).toBe(0.5 * 2 + 2)
    expect(t.top?.name).toBe('Her Mask')
  })

  it('your price replaces poe.ninja\'s, gives a price to an unpriced card and is never folded as cheap', () => {
    const t = totals(draws, price, 3, { under: 2, count: false }, undefined, { 'Unknown Card': { each: 10 }, 'Rain of Chaos': { each: 1 } })
    expect(t.rows.find(r => r.name === 'Unknown Card')).toMatchObject({ each: 10, total: 10, mine: true })
    expect(t.rows.find(r => r.name === 'Rain of Chaos')).toMatchObject({ each: 1, mine: true })
    expect(t.unpriced).toBe(0)
    expect(t.got).toBe(900 + 2 + 10 + 2)
  })

  it('a cheap card left out stays with the cheap cards, counted nowhere', () => {
    const t = totals(draws, price, 3, { under: 2, count: true }, undefined, { 'Rain of Chaos': { out: true } })
    expect(t.cheap.find(r => r.name === 'Rain of Chaos')).toMatchObject({ out: true })
    expect(t.rows.some(r => r.name === 'Rain of Chaos')).toBe(false)
    expect(t.cheapQty).toBe(0)
  })

  it('the running result follows your edits', () => {
    expect(runningResult(['The Doctor', 'Her Mask'], price, 3, 120, null, { 'The Doctor': { out: true } })).toEqual([-3, -4])
    expect(runningResult(['Unknown Card'], price, 3, 120, null, { 'Unknown Card': { each: 10 } })).toEqual([7])
  })

  it('setCardEdit drops an edit that is back to as read, and a saved session keeps them', () => {
    let e = setCardEdit(undefined, 'The Doctor', { out: true })
    e = setCardEdit(e, 'The Doctor', { each: 800 })
    expect(e).toEqual({ 'The Doctor': { out: true, each: 800 } })
    expect(setCardEdit(setCardEdit(e, 'The Doctor', { out: false }), 'The Doctor', { each: undefined })).toEqual({})
    const s = { ...startSession(0, 'L', 3, 200), draws: ['The Doctor'], edits: e }
    expect(toRecord(s, 1, price, 3, 200).edits).toEqual(e)
    expect(withEdits(price, e)('The Doctor')).toBe(0)
  })
})

describe('savedOrToday', () => {
  it('prices the cards a saved session never drew at today\'s price, so its expectation counts every card', () => {
    const today: PriceOf = name => name === 'The Doctor' ? 1000 : 1
    const saved: PriceOf = name => name === 'Rain of Chaos' ? 2 : null
    const px = savedOrToday(saved, today)
    expect(px('Rain of Chaos')).toBe(2)
    expect(px('The Doctor')).toBe(1000)
    // Only the drawn card's price would leave the big cards out of the expectation.
    expect(expectedValue(WEIGHTS, px)!.perDeck).toBeGreaterThan(expectedValue(WEIGHTS, saved)?.perDeck ?? 0)
  })
})
