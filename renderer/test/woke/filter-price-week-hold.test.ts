// Two follow-ups to the Prices tab (Guy, 2026-12-15): the Loot tab's hover
// on a held price says 3 days when the build holds it 3 days (it said "a
// day"), and the Prices tab's week line turns amber when it runs against
// the move. PoE 1 card rows and a PoE 2 unique base.
import { describe, it, expect } from 'vitest'
import type { CurrencyItem } from '@/web/woke/loot-filter/currency-weights'
import { heldTitle, holdKey, withHold } from '@/web/woke/loot-filter/step-hold'
import type { StepHold } from '@/web/woke/loot-filter/step-hold'
import { weekRunsAgainst } from '@/web/woke/loot-filter/price-review'

const card = (chaos: number): CurrencyItem => ({ name: 'The Apothecary', cls: 'Divination Cards', type: 'divination', tier: null, cat: 'cards', chaos, est: false, full: 1 })
const shoes = (chaos: number): CurrencyItem => ({ name: 'Runemastered Hunting Shoes', cls: 'Boots', type: 'uniques', tier: null, cat: 'uniques', chaos, est: false, full: 1, top: 'Briarpatch' })
const T0 = Date.UTC(2026, 11, 15, 10)
const holdOf = (it: CurrencyItem, was: number): StepHold => ({ league: 'Dawn', p: { [holdKey(it)]: was }, s: { [holdKey(it)]: T0 }, h: { [holdKey(it)]: 1 } })

describe('Loot tab hover on a held price', () => {
  it('a 10x rise held by the build says 3 days (PoE 1 card)', () => {
    const it0 = card(500)
    const [row] = withHold([it0], holdOf(it0, 40))
    expect(row.held?.doubt).toBe(true)
    expect(heldTitle(row.held!, new Date(T0))).toContain('Held until the price proves real')
  })

  it('a price on few listings says 3 days even under 10x (PoE 2 unique base)', () => {
    const it0 = shoes(30)
    const [row] = withHold([it0], holdOf(it0, 10), it => it.name === 'Runemastered Hunting Shoes')
    expect(row.held?.doubt).toBe(true)
    expect(heldTitle({ ...row.held!, since: undefined })).toContain('for 3 days')
  })

  it('a sure price and a solid 15x drop say a day', () => {
    const up = card(80)
    expect(withHold([up], holdOf(up, 40), () => false)[0].held?.doubt).toBeUndefined()
    const drop = shoes(1.3)
    const [row] = withHold([drop], holdOf(drop, 20), () => false)
    expect(row.held?.doubt).toBeUndefined()
    expect(heldTitle({ ...row.held!, since: undefined })).toContain('for a day')
  })

  it('a doubt check that throws reads as sure', () => {
    const it0 = card(80)
    expect(withHold([it0], holdOf(it0, 40), () => { throw new Error('no prices') })[0].held?.doubt).toBeUndefined()
  })
})

describe('Prices tab week line', () => {
  it('runs against a rise when the week fell, and with it when the week rose', () => {
    expect(weekRunsAgainst([300, 260, 216], { ref: 50, live: 216 })).toBe(true)
    expect(weekRunsAgainst([120, 160, 216], { ref: 50, live: 216 })).toBe(false)
  })
  it('runs against a drop when the week rose', () => {
    expect(weekRunsAgainst([1, 1.1, 1.3], { ref: 20, live: 1.3 })).toBe(true)
    expect(weekRunsAgainst([5, 2, 1.3], { ref: 20, live: 1.3 })).toBe(false)
  })
  it('no week, or no move, is never against', () => {
    expect(weekRunsAgainst([], { ref: 1, live: 5 })).toBe(false)
    expect(weekRunsAgainst([3], { ref: 1, live: 5 })).toBe(false)
    expect(weekRunsAgainst([5, 3], { ref: 2, live: 2 })).toBe(false)
  })
})
