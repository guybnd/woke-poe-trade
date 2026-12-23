// Typed prices in the player's unit, kept in divines (Guy's pick typed A,
// 2026-12-19): the shared helper, and the Market tracker's alerts and lowest
// price, in PoE 1 and PoE 2.
import { afterEach, describe, expect, it } from 'vitest'
import { divToTyped, priceText, setDivineRate, setExaltRate, setSmallUnitPick, typedNumber, typedToDiv, typedUnit, typedWord } from '@/web/woke/ui/small-unit'
import { alertScale, checkAlert, migrateAlerts, MIN_DIV, minDivOf } from '@/web/woke/market/widget'
import type { MarketGameState, WatchedItem } from '@/web/woke/market/widget'

// poe.ninja, 2026-12-19. PoE 2: 1 div = 19.7c = 275 ex. PoE 1: 1 div = 180c.
const DIV2 = 19.7
const EX2 = 19.7 / 275
const DIV1 = 180

afterEach(() => { setSmallUnitPick('ex'); setDivineRate(undefined); setExaltRate(undefined) })

describe('the typed unit', () => {
  it('PoE 2: exalts by default, chaos or divines as picked', () => {
    setDivineRate(DIV2); setExaltRate(EX2)
    setSmallUnitPick('ex')
    expect(typedUnit()).toEqual({ label: 'ex', chaos: EX2 })
    expect(typedWord(typedUnit())).toBe('exalts')
    setSmallUnitPick('chaos')
    expect(typedUnit()).toEqual({ label: 'c', chaos: 1 })
    setSmallUnitPick('div')
    expect(typedUnit()).toEqual({ label: 'div', chaos: DIV2 })
  })

  it('an orb is never priced in itself: an Exalted Orb in chaos, a Divine Orb in exalts', () => {
    setDivineRate(DIV2); setExaltRate(EX2)
    expect(typedUnit({}, 'Exalted Orb').label).toBe('c')
    setSmallUnitPick('div')
    expect(typedUnit({}, 'Divine Orb').label).toBe('ex')
  })

  it('PoE 1: chaos by default (no exalt rate), divines as picked', () => {
    setDivineRate(DIV1)
    setSmallUnitPick('ex')
    expect(typedUnit().label).toBe('c')
    setSmallUnitPick('div')
    expect(typedUnit()).toEqual({ label: 'div', chaos: DIV1 })
    expect(typedUnit({}, 'Divine Orb').label).toBe('c')
  })

  it('a price kept in divines reads back the number typed', () => {
    setDivineRate(DIV2); setExaltRate(EX2)
    const u = typedUnit()
    const div = typedToDiv(60, u)!
    expect(div).toBeCloseTo(60 / 275)
    expect(typedNumber(divToTyped(div, u)!)).toBe(60)
    // No divine rate yet: none can be worked out, except in divines.
    expect(divToTyped(0.2, u, null)).toBeNull()
    expect(divToTyped(0.2, { label: 'div', chaos: 0 }, null)).toBe(0.2)
  })
})

describe('Market tracker alerts kept in divines', () => {
  const item = (name: string, above?: number, below?: number): WatchedItem => ({ type: 'Currency', name, variant: '', above, below })
  const state = (items: WatchedItem[]): MarketGameState => ({ watchlist: items, minChaos: 5, typeFilter: '' })

  it('PoE 2: an alert typed in exalts reads the same number after, kept in divines', () => {
    // "tell me when Orb of Annulment is under 60 ex"
    const s = state([item('Orb of Annulment', undefined, 60), item('Exalted Orb', 0.1)])
    expect(migrateAlerts(s, { divine: DIV2, exalt: EX2 }, true)).toBe(true)
    const [annul, ex] = s.watchlist
    expect(annul.belowDiv).toBeCloseTo(60 / 275, 6)
    // Read back in exalts: 60, not 59.9 or 60.01.
    expect(typedNumber(annul.belowDiv! * DIV2 / EX2)).toBe(60)
    expect(annul.below).toBeUndefined()
    // The Exalted Orb's own alert was in chaos.
    expect(ex.aboveDiv).toBeCloseTo(0.1 / DIV2, 4)
    // Once done, not again.
    expect(migrateAlerts(s, { divine: DIV2, exalt: EX2 }, true)).toBe(false)
  })

  it('PoE 2 waits for an exalt rate; PoE 1 alerts were in chaos', () => {
    const s2 = state([item('Orb of Annulment', 60)])
    expect(migrateAlerts(s2, { divine: DIV2, exalt: null }, true)).toBe(false)
    expect(s2.watchlist[0].above).toBe(60)
    const s1 = state([item('Mirror of Kalandra', 9000, 45)])
    migrateAlerts(s1, { divine: DIV1, exalt: null }, false)
    expect(s1.watchlist[0].aboveDiv).toBe(50)
    expect(s1.watchlist[0].belowDiv).toBe(0.25)
  })

  it('fires on the price in divines, so exalts losing value moves nothing', () => {
    const w: WatchedItem = { type: 'Currency', name: 'Orb of Annulment', variant: '', belowDiv: 60 / 275 }
    // 50 ex at 275 a divine: under.
    expect(checkAlert(w, 50 / 275)).toEqual({ state: 'below', fire: true })
    // Exalts halve against the divine: the same annul is 100 ex, still under 0.22 div.
    expect(checkAlert({ ...w, alertState: null }, 100 / 550).state).toBe('below')
    expect(checkAlert(w, 0.3).state).toBeNull()
  })

  it('the Divine Orb\'s own alert is in chaos: its price in divines is always 1', () => {
    // PoE 1: "Divine Orb at 200c or more", at 180c a divine.
    const s = state([item('Divine Orb', 200, 150)])
    migrateAlerts(s, { divine: DIV1, exalt: null }, false)
    const w = s.watchlist[0]
    expect(w.aboveDiv).toBe(200)
    expect(checkAlert(w, DIV1 / alertScale('Divine Orb', DIV1)).state).toBeNull()
    expect(checkAlert(w, 210 / alertScale('Divine Orb', 210)).state).toBe('above')
    expect(checkAlert({ ...w, alertState: null }, 140 / alertScale('Divine Orb', 140)).state).toBe('below')
    // PoE 2: "at 300 ex or more" is 300 exalts' chaos.
    const s2 = state([item('Divine Orb', 300)])
    migrateAlerts(s2, { divine: DIV2, exalt: EX2 }, true)
    expect(s2.watchlist[0].aboveDiv).toBeCloseTo(300 * EX2)
  })

  it('a large PoE 1 alert reads back exactly: 1234c', () => {
    const s = state([item('Mirror Shard', 1234)])
    migrateAlerts(s, { divine: 150, exalt: null }, false)
    expect(typedNumber(s.watchlist[0].aboveDiv! * 150)).toBe(1234)
  })

  it('Movers\' lowest price starts again at 0.03 div (the old exalt or chaos number is left)', () => {
    expect(minDivOf(state([]))).toBe(MIN_DIV)
    expect(minDivOf({ ...state([]), minDiv: 0.5 })).toBe(0.5)
  })

  it('shows no more digits than a price has once the divine has moved, but never in the typed box', () => {
    // 8 chaos kept in divines at 150, read back at 147.4.
    expect(priceText(8 / 150 * 147.4)).toBe('7.86')
    expect(priceText(224.195)).toBe('224.2')
    expect(priceText(5240.73)).toBe('5,241')
    expect(priceText(0.054321)).toBe('0.0543')
    for (const [typed, text] of [[0.05, '0.05'], [12.55, '12.55'], [125.5, '125.5'], [455220, '455,220']] as const) expect(priceText(typed / 150 * 150)).toBe(text)
    // The box keeps every digit typed, or the next key would land on a rounded number.
    for (const typed of [1.125, 125.75, 1234.6, 1234.65]) expect(typedNumber(typed / 150 * 150)).toBe(typed)
  })
})
