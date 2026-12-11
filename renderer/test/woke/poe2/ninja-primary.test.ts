// MONEY-1 (bug hunt 2026-12-12): poe.ninja's PoE 2 replies were read only when
// their `primary` was "divine". Today's Conquerors of Wraeclast replies answer
// `primary: "chaos"` (empty so far), and the unit can change. Each test takes a
// real divine reply (testing/fixtures/poe2-ninja, ninja-history: Runes of Aldur)
// and re-prices it in chaos or exalts, the shape poe.ninja's chaos reply has
// (`rates` = each other orb per one primary), and expects the same chaos prices.
import { describe, expect, it, vi } from 'vitest'
import { fixture } from '../../helpers/game-data'
import { exchangeRows, itemRows } from '@/web/background/poe2/ninja'
import { chaosPerOrb, divinesPerOrb } from '@/web/background/ninja-units'
import { MIN_VOLUME, divPerPrimary, pairValues, readPairs } from '@/web/woke/search/poe2/exchange-flips'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: vi.fn() } }))
const { ninjaDetailsPoints } = await import('@/web/woke/price-insight/ninja-daily')

interface Core { rates: Record<string, number>, primary: string }
const read = (name: string) => JSON.parse(fixture(name))

// A divine-primary reply re-priced in `to` (chaos or exalted).
function reprice<T extends { core: Core, lines?: Array<Record<string, unknown>> }> (reply: T, to: string): T {
  const { chaos: c, exalted: e } = reply.core.rates
  const perDiv: Record<string, number> = { divine: 1, chaos: c, exalted: e }
  const k = perDiv[to]
  const rates: Record<string, number> = {}
  for (const orb of ['divine', 'chaos', 'exalted']) if (orb !== to) rates[orb] = perDiv[orb] / k
  const scale = (v: unknown) => typeof v === 'number' ? v * k : v
  return {
    ...reply,
    core: { ...reply.core, rates, primary: to, secondary: 'divine' },
    lines: reply.lines?.map(l => ({ ...l, primaryValue: scale(l.primaryValue), volumePrimaryValue: scale(l.volumePrimaryValue) }))
  }
}

// Same rows, each within 6 significant digits (the precision rows are kept at).
const sameChaos = (a: Array<{ name: string, chaos: number }>, b: Array<{ name: string, chaos: number }>) =>
  a.length === b.length && a.every((r, i) => r.name === b[i].name && Math.abs(r.chaos / b[i].chaos - 1) < 1e-4)
const byName = (rows: Array<{ name: string, chaos: number, vol?: number }> | null) => new Map(rows!.map(r => [r.name, r]))

describe('poe.ninja PoE 2 replies in any unit', () => {
  const currency = read('poe2-ninja/Currency.json')
  const divine = byName(exchangeRows('Currency', currency))

  it('the divine reply reads as before (Divine Orb at its rate, chaos about 1c)', () => {
    expect(divine.get('Divine Orb')!.chaos).toBeCloseTo(currency.core.rates.chaos, 3)
    expect(divine.get('Chaos Orb')!.chaos).toBeCloseTo(1, 1)
    expect(divine.get('Exalted Orb')!.chaos).toBeLessThan(1)
  })

  for (const unit of ['chaos', 'exalted']) {
    it(`a reply priced in ${unit} gives the same chaos prices and volumes (in divines)`, () => {
      const rows = byName(exchangeRows('Currency', reprice(currency, unit)))
      expect(rows.size).toBe(divine.size)
      for (const [name, r] of divine) {
        expect(Math.abs(rows.get(name)!.chaos / r.chaos - 1), name).toBeLessThan(1e-4)
        if (r.vol != null) expect(Math.abs(rows.get(name)!.vol! / r.vol - 1), name).toBeLessThan(1e-3)
      }
      const runes = read('poe2-ninja/Runes.json')
      expect(sameChaos(exchangeRows('Runes', reprice(runes, unit))!, exchangeRows('Runes', runes)!)).toBe(true)
      const uniques = read('poe2-ninja/UniqueWeapons.json')
      expect(sameChaos(itemRows('UniqueWeapon', reprice(uniques, unit))!, itemRows('UniqueWeapon', uniques)!)).toBe(true)
    })
  }

  it("today's empty Conquerors reply (primary chaos, no rates) is still nothing", () => {
    expect(exchangeRows('Currency', { core: { items: [], rates: {}, primary: 'chaos' } as never, lines: [] })).toBeNull()
  })

  it('the helper: chaos and divines per orb in each unit', () => {
    const core = currency.core as Core
    for (const unit of ['divine', 'chaos', 'exalted']) {
      const c = reprice({ core }, unit).core
      expect(chaosPerOrb(c, 'divine')).toBeCloseTo(core.rates.chaos, 6)
      expect(chaosPerOrb(c, 'chaos')).toBeCloseTo(1, 9)
      expect(divinesPerOrb(c, 'exalted')).toBeCloseTo(1 / core.rates.exalted, 9)
    }
  })
})

describe('Currency Exchange flips: pair values in any unit', () => {
  const core = read('poe2-ninja/Currency.json').core as Core
  const divine = pairValues(core.rates, core.primary)!

  it('divine reply as before', () => {
    expect(divine).toEqual({ divine: 1, exalted: 1 / core.rates.exalted, chaos: 1 / core.rates.chaos })
  })
  for (const unit of ['chaos', 'exalted']) {
    it(`a ${unit} reply gives the same divines per orb`, () => {
      const c = reprice({ core }, unit).core
      const v = pairValues(c.rates, c.primary)!
      for (const id of ['divine', 'exalted', 'chaos']) expect(v[id], id).toBeCloseTo(divine[id], 9)
    })
    it(`a ${unit} reply's pair volume counts in divines against MIN_VOLUME`, () => {
      const c = reprice({ core }, unit).core
      // 10 of the primary orb traded a day: well under 10 div unless the primary is divine.
      const pairs = readPairs({ pairs: [{ id: 'exalted', rate: 2, volumePrimaryValue: MIN_VOLUME }] }, divPerPrimary({ core: c }))
      expect(pairs[0].volume).toBeLessThan(MIN_VOLUME)
      expect(pairs[0].volume).toBeCloseTo(MIN_VOLUME * divine[unit], 9)
    })
  }
  it('a divine reply keeps its volume', () => {
    expect(readPairs({ pairs: [{ id: 'exalted', rate: 2, volumePrimaryValue: 12 }] }, divPerPrimary({ core }))[0].volume).toBe(12)
  })
})

describe('League chart (poe.ninja details) in any unit', () => {
  const UNCUT = read('ninja-history/poe2-runes-of-aldur-uncut-skill-gem-level-19.json')
  const base = ninjaDetailsPoints(UNCUT, { game: 'poe2', now: Date.parse('2026-12-03T12:00:00Z') })
  const ended = ninjaDetailsPoints(UNCUT, { game: 'poe2', inDivines: true })

  for (const unit of ['chaos', 'exalted']) {
    it(`a ${unit} answer reads the same line, running and finished`, () => {
      const body = reprice(UNCUT, unit)
      const pts = ninjaDetailsPoints(body, { game: 'poe2', now: Date.parse('2026-12-03T12:00:00Z') })
      expect(pts.length).toBe(base.length)
      expect(pts[pts.length - 1].chaos).toBeCloseTo(base[base.length - 1].chaos, 4)
      const last = ninjaDetailsPoints(body, { game: 'poe2', inDivines: true })
      expect(last.length).toBe(ended.length)
      expect(last[last.length - 1].chaos).toBeCloseTo(ended[ended.length - 1].chaos, 6)
    })
  }
})
