// Needs a second look (Guy's pick, 2026-12-15, WOKEPOET-997): a price move
// on few listings, a fake-price sign or a 10x jump never moves an item by
// itself. Automatic holds it until it has held 3 days; the Prices tab lists
// it in its own fold. Launch week's Runemastered Hunting Shoes went
// 1.2 ex → 1,586 ex on the top unique's few listings and moved at once.
import { describe, it, expect } from 'vitest'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { scaled } from '@/web/woke/loot-filter/loot-strictness'
import { stacksFor, stepOfPile, stepStarts } from '@/web/woke/loot-filter/loot-steps'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import type { CurrencySettings } from '@/web/woke/loot-filter/currency-settings'
import { DOUBT_MS, HOLD_MS, bigJump, heldTitle, holdKey, holdSteps } from '@/web/woke/loot-filter/step-hold'
import type { StepHold } from '@/web/woke/loot-filter/step-hold'
import { SURE_LISTINGS, itemDoubt, rowDoubt } from '@/web/woke/loot-filter/price-review'

const cfg: CurrencySettings = scaled({ ...defaultCurrency(), on: true }, null)
const card = (chaos: number, extra: Partial<CurrencyItem> = {}): CurrencyItem => ({ name: 'The Apothecary', cls: 'Divination Cards', type: 'divination', tier: null, cat: 'cards', chaos, est: false, full: 1, ...extra })
// A PoE 2 unique base priced by its top unique, as the Loot tab has it.
const shoes = (chaos: number): CurrencyItem => ({ name: 'Runemastered Hunting Shoes', cls: 'Boots', type: 'uniques', tier: null, cat: 'uniques', chaos, est: false, full: 1, top: 'Briarpatch' })
const stepAt = (it: CurrencyItem) => stepOfPile(stacksFor(it, cfg), 1)
const T0 = Date.UTC(2026, 11, 15, 10)
const line = stepStarts(cfg, 'cards')[2]
const run = (it: CurrencyItem, hold: StepHold | null, now: number, review: boolean | 'drops' = false, doubt?: (it: CurrencyItem) => boolean) =>
  holdSteps([it], cfg, stacksFor, hold, 'Dawn', now, review, doubt)

describe('needs a second look: Automatic', () => {
  it('a 10x jump waits 3 days, not one, before it moves the item', () => {
    const low = card(line * 0.5)
    const hold0 = run(low, null, T0).next
    const was = stepAt(low)
    const r1 = run(card(line * 6), hold0, T0 + 3_600_000)
    expect(stepAt(r1.items[0])).toBe(was)
    expect(r1.items[0].held?.doubt).toBe(true)
    const r2 = run(card(line * 6), r1.next, T0 + 3_600_000 + HOLD_MS)
    expect(stepAt(r2.items[0])).toBe(was)
    const r3 = run(card(line * 6), r2.next, T0 + 3_600_000 + DOUBT_MS)
    expect(r3.items[0].held).toBeUndefined()
    expect(r3.next.p[holdKey(low)]).toBe(line * 6)
  })

  // Guy's pick, 2026-12-15 (WOKEPOET-1002): launch week's Iron Greaves went
  // 20 ex (a thin guess) → 1.3 ex (the real price). Not doubtful: one day.
  it('a solid 15x drop waits the normal day, not 3 days, and isn\'t doubtful', () => {
    const hi = card(line * 6)
    const hold0 = run(hi, null, T0).next
    const was = stepAt(hi)
    const r1 = run(card(line * 0.4), hold0, T0 + 3_600_000)
    expect(stepAt(r1.items[0])).toBe(was)
    expect(r1.items[0].held?.doubt).toBeUndefined()
    const r2 = run(card(line * 0.4), r1.next, T0 + 3_600_000 + HOLD_MS)
    expect(r2.items[0].held).toBeUndefined()
    expect(r2.next.p[holdKey(hi)]).toBe(line * 0.4)
  })

  it('a 4x jump on a sure price still moves at once (Guy 2026-12-12)', () => {
    const hold0 = run(card(line * 0.5), null, T0).next
    const r = run(card(line * 2), hold0, T0 + 3_600_000)
    expect(r.items[0].held).toBeUndefined()
    expect(r.next.p[holdKey(card(1))]).toBe(line * 2)
  })

  it('a 4x jump on a doubted price (few listings) waits 3 days', () => {
    const doubt = () => true
    const hold0 = run(card(line * 0.5), null, T0, false, doubt).next
    const r1 = run(card(line * 2), hold0, T0 + 3_600_000, false, doubt)
    expect(r1.items[0].held?.doubt).toBe(true)
    expect(run(card(line * 2), r1.next, T0 + 3_600_000 + HOLD_MS, false, doubt).items[0].held).toBeDefined()
    expect(run(card(line * 2), r1.next, T0 + 3_600_000 + DOUBT_MS, false, doubt).items[0].held).toBeUndefined()
  })

  it('the hover says it waits 3 days', () => {
    const t = heldTitle({ live: 100, since: T0, doubt: true }, new Date(T0))
    expect(t).toContain('Held until the price proves real')
    expect(heldTitle({ live: 100 })).toContain('for a day')
    expect(heldTitle({ live: 100, doubt: true })).toContain('for 3 days')
  })
})

describe('needs a second look: Review', () => {
  it('a doubtful rise asks even under Review drops only; a sure one passes', () => {
    const doubt = (it: CurrencyItem) => it.name === 'Runemastered Hunting Shoes'
    const a = holdSteps([shoes(line * 0.9), card(line * 0.9)], cfg, stacksFor, null, 'Dawn', T0, 'drops', doubt).next
    const r = holdSteps([shoes(line * 1.5), card(line * 1.5)], cfg, stacksFor, a, 'Dawn', T0 + 3_600_000, 'drops', doubt)
    expect(r.review.map(m => m.name)).toEqual(['Runemastered Hunting Shoes'])
    expect(r.review[0].doubt).toBe(true)
  })

  it('a 10x rise is marked doubtful in Review all', () => {
    const a = run(shoes(line * 0.5), null, T0, true).next
    const r = run(shoes(line * 6), a, T0 + 3_600_000, true)
    expect(r.review).toHaveLength(1)
    expect(r.review[0].doubt).toBe(true)
    expect(bigJump(r.review[0])).toBe(true)
  })

  it('a 15x drop to a sure price is not doubtful in Review all', () => {
    const a = run(shoes(line * 6), null, T0, true).next
    const r = run(shoes(line * 0.4), a, T0 + 3_600_000, true)
    expect(r.review).toHaveLength(1)
    expect(r.review[0].doubt).toBeUndefined()
    expect(bigJump(r.review[0])).toBe(false)
  })

  it('a 15x drop to a doubted price (few listings) is still doubtful', () => {
    const doubt = () => true
    const a = run(shoes(line * 6), null, T0, true, doubt).next
    const r = run(shoes(line * 0.4), a, T0 + 3_600_000, true, doubt)
    expect(r.review[0].doubt).toBe(true)
  })

  it('a small sure move in Review all is not doubtful', () => {
    const a = run(card(line * 0.9), null, T0, true).next
    const r = run(card(line * 1.5), a, T0 + 3_600_000, true)
    expect(r.review).toHaveLength(1)
    expect(r.review[0].doubt).toBeUndefined()
  })
})

describe('what makes a price doubtful', () => {
  it('PoE 2: under 5 listings of the top unique', () => {
    expect(rowDoubt({ chaos: 1586, list: 3 })).toBe('3 listings')
    expect(rowDoubt({ chaos: 1586, list: 1 })).toBe('1 listing')
    expect(rowDoubt({ chaos: 1586, list: SURE_LISTINGS })).toBeNull()
    expect(rowDoubt(null)).toBeNull()
  })

  it('a unique base reads its top unique', () => {
    const asked: string[] = []
    const doubt = itemDoubt((ns, name) => { asked.push(`${ns}:${name}`); return name === 'Briarpatch' ? { chaos: 1586, list: 3 } : null })
    expect(doubt(shoes(1586))).toBe(true)
    expect(asked).toEqual(['UNIQUE:Briarpatch'])
    expect(itemDoubt(() => ({ chaos: 1586, list: 40 }))(shoes(1586))).toBe(false)
  })

  it('a finder that throws counts as sure, never breaks the build', () => {
    expect(itemDoubt(() => { throw new Error('no prices') })(shoes(1))).toBe(false)
  })
})
