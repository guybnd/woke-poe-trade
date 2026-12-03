// Flips' Sell for tab: divines or the small unit, per currency, on real
// poe.ninja exchange replies (testing/fixtures/ninja-exchange, cut to 9 days):
// PoE 1 Covens on 3 Dec 2026 (chaos), PoE 2 Fate of the Vaal's last week (exalts).
import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import {
  busiest, divineHistory, divineNow, gapText, gapTitle, isWild, primaryPerDivine, readPairs, sellForText, sellGap, sortGaps
} from '@/web/woke/scarab-flip/sell-for'
import type { Details, Overview, SellGap } from '@/web/woke/scarab-flip/sell-for'

const fixture = (name: string) => JSON.parse(readFileSync(new URL(`../../../testing/fixtures/ninja-exchange/${name}.json`, import.meta.url), 'utf-8')) as Details

// The overviews' core, as poe.ninja sent it: PoE 1 counts in chaos (divines a
// chaos), PoE 2 in divines (exalts and chaos a divine).
const POE1: Overview = { core: { primary: 'chaos', rates: { divine: 0.005818 } } }
const POE2: Overview = { core: { primary: 'divine', rates: { exalted: 161.3, chaos: 33.03 } } }

describe('PoE 1: divines or chaos', () => {
  const now = divineNow(POE1, 'chaos')!
  const divine = { now, history: divineHistory(fixture('poe1-covens-divine'), 'chaos') }
  const per = primaryPerDivine(POE1, 'chaos', now)

  it('reads the divine at 172c now and each day from its own page', () => {
    expect(now).toBeCloseTo(171.88, 1)
    expect(per).toBeCloseTo(171.88, 1)
    expect(divine.history[0]).toEqual({ at: '2026-12-03T00:00:00Z', rate: 171.9, volume: 8193987 })
    // The week the divine went from 124c to 172c: why each day uses its own price.
    expect(divine.history.map(h => h.rate).slice(0, 7)).toEqual([171.9, 171.7, 171.8, 144.7, 123.5, 136.9, 156.1])
  })

  it('Orb of Fusing: selling for divines pays 3% more over the week', () => {
    const g = sellGap('Orb of Fusing', readPairs(fixture('poe1-covens-orb-of-fusing')), 'chaos', divine, per)!
    expect(g.days).toBe(7)
    // Each day's divine pair at that day's divine price, then averaged.
    expect(g.divineValue).toBeCloseTo(0.13948, 4)
    expect(g.smallRate).toBeCloseTo(0.13503, 4)
    expect(g.sellFor).toBe('divine')
    expect(g.gap).toBeCloseTo(0.0329, 3)
    expect(sellForText(g)).toBe('divines')
    expect(gapText(g)).toBe('+3%')
    expect(g.thin).toBe(false)
  })

  it('Exalted Orb: both ways pay about the same', () => {
    const g = sellGap('Exalted Orb', readPairs(fixture('poe1-covens-exalted-orb')), 'chaos', divine, per)!
    expect(g.divineValue).toBeCloseTo(1.0122, 3)
    expect(g.smallRate).toBeCloseTo(1.0090, 3)
    expect(g.sellFor).toBe('either')
    expect(sellForText(g)).toBe('either')
    expect(gapText(g)).toBe('<1%')
    expect(gapTitle(g)).toContain('Both ways pay about the same.')
  })

  it('Regal Orb: +116% by the averages, too big a gap to trust: "check in game"; cheap Fusing +3% keeps its number', () => {
    const g = sellGap('Regal Orb', readPairs(fixture('poe1-covens-regal-orb')), 'chaos', divine, per)!
    // 0.0033 div (0.52c) a regal against 0.24c: arithmetically +116%.
    expect(g.divineValue).toBeCloseTo(0.518, 2)
    expect(g.smallRate).toBeCloseTo(0.2397, 3)
    expect(g.gap).toBeCloseTo(1.16, 2)
    // Over 100 regals to a divine, and over 30%: no orange number.
    expect(g.cheap).toBe(true)
    expect(isWild(g)).toBe(true)
    expect(gapText(g)).toBe('check in game')
    expect(gapTitle(g)).toContain('pays 116% more by these averages. A gap this big is rarely there for a seller')
    expect(gapTitle(g)).toContain('Over 100 to a divine')
    // 22 div a day through its thinner pair: not thin, so not dimmed or last.
    expect(g.thin).toBe(false)
    // Fusing is cheap too (over 1000 to a divine), but +3% is under 10%: its number shows.
    const fusing = sellGap('Orb of Fusing', readPairs(fixture('poe1-covens-orb-of-fusing')), 'chaos', divine, per)!
    expect(fusing.cheap).toBe(true)
    expect(isWild(fusing)).toBe(false)
    expect(gapText(fusing)).toBe('+3%')
    expect(gapTitle(fusing)).not.toContain('Over 100 to a divine')
    const exalted = sellGap('Exalted Orb', readPairs(fixture('poe1-covens-exalted-orb')), 'chaos', divine, per)!
    expect(exalted.cheap).toBe(true)
    expect(sortGaps([g, fusing, exalted], { key: 'gap', dir: 'desc' }).map(r => r.name)).toEqual(['Regal Orb', 'Orb of Fusing', 'Exalted Orb'])
  })

  it("a league's first 3 days leave the average", () => {
    // Covens as if it began on 25 Nov: 25-27 Nov are left out, 28 Nov to 3 Dec (6 days) stay.
    const leagueStart = Date.parse('2026-11-25T00:00:00Z')
    const g = sellGap('Orb of Fusing', readPairs(fixture('poe1-covens-orb-of-fusing')), 'chaos', divine, per, { leagueStart })!
    expect(g.days).toBe(6)
    // The fixture's 9 days run 25 Nov to 3 Dec: 25, 26 and 27 Nov dropped.
    expect(g.startDropped).toBe(3)
    expect(gapTitle(g)).toContain("The league's first 3 days are left out (3 days)")
    // Only its first 3 days in: today's rates.
    const fresh = sellGap('Orb of Fusing', readPairs(fixture('poe1-covens-orb-of-fusing')), 'chaos', divine, per, { leagueStart: Date.parse('2026-12-02T00:00:00Z') })!
    expect(fresh.days).toBe(0)
    expect(gapText(fresh)).toBe('+6%')
  })

  it('with no history, today\'s rates: Fusing +6% for divines', () => {
    const pairs = readPairs(fixture('poe1-covens-orb-of-fusing')).map(p => ({ ...p, history: [] }))
    const g = sellGap('Orb of Fusing', pairs, 'chaos', { now, history: [] }, per)!
    expect(g.days).toBe(0)
    expect(g.divineValue).toBeCloseTo(0.0009429 * now, 5)
    expect(g.smallRate).toBe(0.1524)
    expect(gapText(g)).toBe('+6%')
    expect(gapTitle(g)).toContain('Current rates')
  })

  it('the divine page failing: every day at today\'s divine price', () => {
    const g = sellGap('Orb of Fusing', readPairs(fixture('poe1-covens-orb-of-fusing')), 'chaos', { now, history: [] }, per)!
    expect(g.days).toBe(7)
    expect(g.divinePrice).toBeCloseTo(now, 5)
  })

  it('the hover explains both ways with numbers', () => {
    const g = sellGap('Orb of Fusing', readPairs(fixture('poe1-covens-orb-of-fusing')), 'chaos', divine, per)!
    const t = gapTitle(g)
    expect(t).toContain('Orb of Fusing, 7-day average:')
    // Averages of rate × that day's price, said as averages.
    expect(t).toMatch(/Sold for divines: 0\.000\d+ div each on average, worth 0\.139c on average \(each day's rate at that day's divine price; the divine averaged \d+c\)/)
    expect(t).toContain('Sold for chaos: 0.135c each on average')
    expect(t).toContain('Selling for divines pays 3% more.')
  })

  it('a currency with no divine pair has no row', () => {
    const pairs = readPairs(fixture('poe1-covens-orb-of-fusing')).filter(p => p.id !== 'divine')
    expect(sellGap('Orb of Fusing', pairs, 'chaos', divine, per)).toBeNull()
  })
})

describe('PoE 2: divines or exalts', () => {
  const now = divineNow(POE2, 'exalted')!
  const divine = { now, history: divineHistory(fixture('poe2-fotv-divine-orb'), 'exalted') }
  const per = primaryPerDivine(POE2, 'exalted', now)

  it('reads the divine at 161 ex, and volume is already in divines', () => {
    expect(now).toBe(161.3)
    expect(per).toBe(1)
  })

  it('Orb of Annulment: selling for exalts pays 35% more, over 30%: check in game', () => {
    const g = sellGap('Orb of Annulment', readPairs(fixture('poe2-fotv-orb-of-annulment')), 'exalted', divine, per)!
    expect(g.days).toBe(7)
    expect(g.divineValue).toBeCloseTo(15.41, 1)
    expect(g.smallRate).toBeCloseTo(20.8, 1)
    expect(g.sellFor).toBe('exalted')
    expect(sellForText(g)).toBe('exalts')
    expect(gapText(g)).toBe('check in game')
    expect(g.gap).toBeCloseTo(0.35, 2)
    // 0.096 div each: not cheap.
    expect(g.cheap).toBe(false)
    expect(g.thin).toBe(false)
    expect(gapTitle(g)).toContain('Sold for exalts: 20.8ex each on average')
  })

  it('a player showing chaos compares divines with chaos, and a thin chaos pair is flagged', () => {
    const cdiv = { now: divineNow(POE2, 'chaos')!, history: divineHistory(fixture('poe2-fotv-divine-orb'), 'chaos') }
    expect(cdiv.now).toBe(33.03)
    const g = sellGap('Orb of Alchemy', readPairs(fixture('poe2-fotv-orb-of-alchemy')), 'chaos', cdiv, per)!
    expect(g.small).toBe('chaos')
    // Under a divine a day goes through its chaos pair.
    expect(g.volume).toBeLessThan(1)
    expect(g.thin).toBe(true)
    expect(gapTitle(g)).toContain('Thin:')
  })
})

describe('lists and order', () => {
  it('the busiest currencies, leaving out the divine and the small unit', () => {
    const o: Overview = {
      items: [
        { id: 'divine', name: 'Divine Orb', detailsId: 'divine-orb' },
        { id: 'exalted', name: 'Exalted Orb', detailsId: 'exalted-orb' },
        { id: 'annul', name: 'Orb of Annulment', detailsId: 'orb-of-annulment' },
        { id: 'chaos', name: 'Chaos Orb', detailsId: 'chaos-orb' }
      ],
      lines: [{ id: 'divine', volumePrimaryValue: 9000 }, { id: 'exalted', volumePrimaryValue: 300 }, { id: 'annul', volumePrimaryValue: 2825 }, { id: 'chaos', volumePrimaryValue: 100 }]
    }
    expect(busiest(o, 'exalted').map(c => c.name)).toEqual(['Orb of Annulment', 'Chaos Orb'])
    expect(busiest(o, 'chaos').map(c => c.name)).toEqual(['Orb of Annulment', 'Exalted Orb'])
  })

  it('sorts by gap or name, thin rows last; cheap rows sort like the rest', () => {
    const row = (name: string, gap: number, thin = false, cheap = false) => ({ name, gap, thin, cheap }) as SellGap
    const rows = [row('B', 0.02), row('A', 0.1), row('C', 0.5, true), row('D', 0.9, false, true)]
    expect(sortGaps(rows, { key: 'gap', dir: 'desc' }).map(r => r.name)).toEqual(['D', 'A', 'B', 'C'])
    expect(sortGaps(rows, { key: 'gap', dir: 'asc' }).map(r => r.name)).toEqual(['B', 'A', 'D', 'C'])
    expect(sortGaps(rows, { key: 'item', dir: 'asc' }).map(r => r.name)).toEqual(['A', 'B', 'D', 'C'])
  })

  it('a cheap currency reads "check in game" only over 10%; any over 30%', () => {
    const row = (gap: number, cheap: boolean) => ({ name: 'X', gap, cheap, thin: false, sellFor: 'divine' }) as SellGap
    expect(gapText(row(0.1, true))).toBe('+10%')
    expect(gapText(row(0.11, true))).toBe('check in game')
    expect(gapText(row(0.25, false))).toBe('+25%')
    expect(gapText(row(0.31, false))).toBe('check in game')
  })

  it('a gap under 1% reads as either', () => {
    const pairs = [
      { id: 'divine', rate: 0.01, volume: 5000, history: [] },
      { id: 'chaos', rate: 1.7, volume: 5000, history: [] }
    ]
    const g = sellGap('Some Orb', pairs, 'chaos', { now: 170.5, history: [] }, 170.5)!
    expect(g.sellFor).toBe('either')
    expect(sellForText(g)).toBe('either')
    expect(gapText(g)).toBe('<1%')
  })
})
