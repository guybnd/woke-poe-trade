// League start mode (Guy's pick A, 2026-12-01, WOKEPOET-860): a new league's
// first 3 days show every currency and fragment and cap Strictness at
// Semi-strict, until poe.ninja's currency prices settle. PoE 1 only: PoE 2's
// loot filter is its own tool, and the mode never turns on there.
import fs from 'fs'
import path from 'path'
import { beforeAll, describe, expect, it } from 'vitest'
import { START_CAP, START_DAYS, leagueStartMode, pricesSettled, startDaysLeft } from '@/web/woke/loot-filter/league-start'
import { defaultCurrency, normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import { offSteps, stacksFor } from '@/web/woke/loot-filter/loot-steps'
import { scaled, shownLevel, startCapped, withStart } from '@/web/woke/loot-filter/loot-strictness'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import type { ComposeInput } from '@/web/woke/loot-filter/compose'
import { matchItem } from '@/web/woke/loot-filter/match'
import { DEFAULT_BUILD_RULES } from '@/web/woke/loot-filter/build-rules'
import { defaultPresets, normalizePresets } from '@/web/woke/loot-filter/presets'
import { dropLookup, priceBreakdown, priceLookup, safetyLookup } from '@/web/woke/loot-filter/economy'
import { loadOwnTables, ownTables } from '@/web/woke/loot-filter/own-lists'
import { randomDropsOnBase } from '@/web/woke/loot-filter/random-drops'
import { uniquesOnBase } from '@/web/woke/shared/uniques-on-base'
import { parseDenseChunks } from '@/web/woke/market/parse'
import { CATEGORY_TYPES } from '@/web/woke/market/types'
import type { PriceItem } from '@/web/woke/market/types'
import type { TipPack } from '@/web/woke/ui/tooltip/tip-content'
import { FIXTURES, fixture, loadGameData } from '../helpers/game-data'
import { facts } from '../helpers/filter-guard'
import { neverSink } from '../helpers/neversink'

const DAY = 86400e3
const START = Date.UTC(2026, 11, 5, 20)

// Real PoE 1 poe.ninja lines: the dense overview the fake app serves.
const dense = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'http/poe.ninja/poe1/api/economy/current/dense/overviews.json'), 'utf8'))
const URL_OF = Object.fromEntries(Object.entries(CATEGORY_TYPES).map(([url, type]) => [type, url]))
const poe1Items: PriceItem[] = parseDenseChunks((dense.currencyOverviews ?? []).concat(dense.itemOverviews ?? []).map((o: { type: string, lines: unknown[] }) => ({
  ns: 'ITEM', url: URL_OF[o.type], lines: JSON.stringify(o.lines)
})))
// Real PoE 2 poe.ninja currency lines (testing/fixtures/poe2-ninja), as PriceItems.
const poe2Reply = JSON.parse(fixture('poe2-ninja/Currency.json')) as { core: { items: Array<{ id: string, name: string }> }, lines: Array<{ id: string, primaryValue: number, sparkline?: { data?: Array<number | null> } }> }
const poe2Names = new Map(poe2Reply.core.items.map(i => [i.id, i.name]))
const poe2Items: PriceItem[] = poe2Reply.lines.filter(l => poe2Names.has(l.id) && l.primaryValue > 0).map(l => {
  const data = l.sparkline?.data ?? []
  const prev = data[data.length - 2]
  const last = data[data.length - 1]
  const d1 = typeof prev === 'number' && typeof last === 'number' && 1 + last / 100 > 0 ? l.primaryValue * (1 + prev / 100) / (1 + last / 100) : undefined
  return { type: 'Currency', name: poe2Names.get(l.id)!, variant: '', chaos: l.primaryValue, ...(d1 ? { d1 } : {}) }
})

// The recorded PoE 1 feed is small (7 currency and fragment lines): to judge
// settling, the real lines plus 40 more priced like a league's orbs.
const feed: PriceItem[] = [...poe1Items, ...Array.from({ length: 40 }, (_, n) => ({ type: n % 4 ? 'Currency' : 'Fragment', name: `Test line ${n}`, variant: '', chaos: 0.5 + n }))]
// Day one of a league: poe.ninja has no yesterday yet.
const dayOne = (items: PriceItem[]) => items.map(({ d1, ...i }) => i)
// Prices still jumping: every currency line 40% off yesterday's.
const jumpy = (items: PriceItem[]) => items.map(i => ({ ...i, d1: i.chaos * 1.4 }))
// Settled: every line within 2% of yesterday's.
const calm = (items: PriceItem[]) => items.map(i => ({ ...i, d1: i.chaos * 1.02 }))

describe('when league start mode is on', () => {
  const base = { game: 'poe1' as const, league: 'Keepers', startedAt: START, items: dayOne(poe1Items) }
  it('reads the real PoE 1 feed', () => {
    expect(poe1Items.some(i => i.type === 'Currency' && i.name === 'Divine Orb')).toBe(true)
    expect(poe1Items.some(i => i.type === 'Fragment')).toBe(true)
  })
  it('is on for the first 3 days while prices jump', () => {
    expect(leagueStartMode({ ...base, now: START + 1000 })).toEqual({ cap: START_CAP, until: START + START_DAYS * DAY })
    expect(leagueStartMode({ ...base, items: jumpy(feed), now: START + 1.5 * DAY })?.cap).toBe(2)
    expect(startDaysLeft(leagueStartMode({ ...base, now: START + 1.5 * DAY })!, START + 1.5 * DAY)).toBe(2)
  })
  it('ends at 3 days, before the start, in Standard, or once turned off for the league', () => {
    expect(leagueStartMode({ ...base, now: START + 3 * DAY })).toBeNull()
    expect(leagueStartMode({ ...base, now: START - 1000 })).toBeNull()
    expect(leagueStartMode({ ...base, league: 'Standard', now: START + 1000 })).toBeNull()
    expect(leagueStartMode({ ...base, startedAt: null, now: START + 1000 })).toBeNull()
    expect(leagueStartMode({ ...base, offIn: 'Keepers', now: START + 1000 })).toBeNull()
    // Turned off in the last league: on again in the new one.
    expect(leagueStartMode({ ...base, offIn: 'Mercenaries', now: START + 1000 })).not.toBeNull()
  })
  it('ends early once poe.ninja\'s currency prices settle', () => {
    expect(pricesSettled(dayOne(feed))).toBe(false)
    expect(pricesSettled(jumpy(feed))).toBe(false)
    expect(pricesSettled(calm(feed))).toBe(true)
    expect(leagueStartMode({ ...base, items: calm(feed), now: START + 2 * DAY })).toBeNull()
    // Settled once in this league: stays off when a later snapshot jumps again.
    expect(leagueStartMode({ ...base, items: jumpy(feed), settledIn: 'Keepers', now: START + 2.5 * DAY })).toBeNull()
    // Too few lines to tell (the real feed alone): not settled.
    expect(pricesSettled(calm(poe1Items))).toBe(false)
    // Day-1 stand-ins never count.
    expect(pricesSettled(calm(feed).map(i => ({ ...i, day1: true })))).toBe(false)
  })
  it('never turns on in PoE 2 (its loot filter is its own tool), with real PoE 2 prices', () => {
    expect(poe2Items.length).toBeGreaterThan(0)
    expect(leagueStartMode({ game: 'poe2', league: 'Rise of the Abyssal', startedAt: START, items: dayOne(poe2Items), now: START + 1000 })).toBeNull()
    // The settled check itself copes with PoE 2 lines.
    expect(typeof pricesSettled(poe2Items)).toBe('boolean')
  })
})

const orb = (name: string, chaos: number, cat = 'orbs', type = 'currency->others') => ({ name, cat, type, chaos, full: 20, est: false }) as CurrencyItem
const stepOf = (it: CurrencyItem, c: ReturnType<typeof scaled>) => { const s = stacksFor(it, c); let k = 0; s.forEach((at, i) => { if (at != null && at <= 1) k = i + 1 }); return k }

describe('what it does to the Loot settings', () => {
  it('caps Strictness at Semi-strict, a hand multiplier too, never raises it', () => {
    const c = withStart(defaultCurrency(), 2)
    expect(shownLevel(startCapped(c, '6-UBER-PLUS-STRICT'), '6-UBER-PLUS-STRICT')).toBe(2)
    expect(scaled(c, '6-UBER-PLUS-STRICT').line).toBeCloseTo(0.2)
    expect(scaled(c, '6-UBER-PLUS-STRICT').level).toBe(2)
    expect(shownLevel(startCapped({ ...c, mult: 2 }, '2-SEMI-STRICT'), '2-SEMI-STRICT')).toBe(2)
    expect(scaled(c, '1-REGULAR').level).toBe(1)
    expect(startCapped(defaultCurrency(), '6-UBER-PLUS-STRICT')).toEqual(defaultCurrency())
  })
  it('shows every currency and fragment, even with Small and Normal off', () => {
    const c = { ...defaultCurrency(), on: true, offBy: { all: [1, 2] } }
    const wis = orb('Scroll of Wisdom', 0.01)
    const frag = orb('Sacrifice at Dusk', 0.02, 'fragother', 'fragments')
    const off = scaled(c, '6-UBER-PLUS-STRICT')
    expect(stepOf(wis, off)).toBe(0)
    const on = scaled(withStart(c, 2), '6-UBER-PLUS-STRICT')
    expect(stepOf(wis, on)).toBe(1)
    expect(offSteps(wis, on)).toEqual([])
    expect(offSteps(wis, off)).toEqual([1, 2])
    expect(stepOf(frag, on)).toBeGreaterThan(0)
  })
  it('leaves rows hidden by hand, gold and other pages alone', () => {
    const c = withStart({ ...defaultCurrency(), on: true, items: { 'Scroll of Wisdom': { step: 0 as const } }, catMode: { oils: 'off' as const } }, 2)
    const on = scaled(c, '6-UBER-PLUS-STRICT')
    expect(stepOf(orb('Scroll of Wisdom', 0.01), on)).toBe(0)
    expect(stepOf(orb('Clear Oil', 0.01, 'oils', 'currency->oil'), on)).toBe(0)
    const card = { name: 'Rain of Chaos', cat: 'cardcur', type: 'divination', chaos: 0.01, full: 8, est: false } as CurrencyItem
    expect(stepOf(card, on)).toBe(0)
  })
  it('the turned-off league is saved; the cap never is', () => {
    expect(normalizeCurrency({ startOff: 'Keepers', start: 2 } as never)).toMatchObject({ startOff: 'Keepers' })
    expect(normalizeCurrency({ startOff: 'Keepers', start: 2 } as never).start).toBeUndefined()
  })
})

// The whole filter, on our own skeleton at Uber plus with real PoE 1 prices.
describe('the filter it writes', () => {
  const drops = JSON.parse(fs.readFileSync(path.join(__dirname, '../../public/data/tips/drops.json'), 'utf8')) as NonNullable<TipPack['drops']>
  beforeAll(async () => {
    await loadGameData()
    await loadOwnTables()
  })
  function ours (startCap: number | null) {
    const p = defaultPresets()
    p.currency.on = true
    const random = randomDropsOnBase(drops)
    return composeFilter(neverSink('6-UBER-PLUS-STRICT'), {
      presets: normalizePresets(p),
      rules: [],
      edits: [],
      buildRules: { ...DEFAULT_BUILD_RULES },
      build: null,
      moves: [],
      safetyNet: { on: true, minChaos: 20 },
      prices: { lookup: priceLookup(poe1Items, random, 'max'), safety: safetyLookup(poe1Items, random), breakdown: priceBreakdown(poe1Items, uniquesOnBase), loot: dropLookup(poe1Items, random, null, new Set(), uniquesOnBase), pricedTypes: new Set(poe1Items.map(i => i.type)) },
      dustList: null,
      heldBack: () => false,
      stackHeld: () => false,
      own: ownTables.value,
      ownBase: true,
      startCap
    } as ComposeInput).doc
  }
  it('shows a cheap orb at Uber plus only in league start mode, and keeps the level in the header', () => {
    const cheap = poe1Items.filter(i => i.type === 'Currency' && i.chaos > 0 && i.chaos < 0.5 && !i.variant).map(i => i.name)
    expect(cheap.length).toBeGreaterThan(0)
    const name = cheap[0]
    const item = facts({ itemClass: 'Stackable Currency', baseType: name, stackSize: 1, areaLevel: 83 })
    const off = ours(null)
    const on = ours(2)
    expect(on.strictness).toBe('6-UBER-PLUS-STRICT')
    expect(matchItem(off, item).visibility).toBe('Hide')
    expect(matchItem(on, item).visibility).toBe('Show')
  })
})
