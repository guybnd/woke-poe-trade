// PoE 2's loot filter: league start mode (league-start2.ts) on NeverSink's
// real PoE 2 files, and sticky steps (shadow/step-hold2.ts) on our own.
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { gunzipSync } from 'zlib'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { applyEdits2, defaultPoe2Loot } from '@/web/woke/loot-filter/poe2/edits'
import { itemFacts2, matchItem2 } from '@/web/woke/loot-filter/poe2/match'
import { START_CAP, daysSettled, leagueStartMode2, poe2LeagueStart, startShowsType, startVis } from '@/web/woke/loot-filter/poe2/league-start2'
import { floorOf2, ownFilter2Text, stepOf2 } from '@/web/woke/loot-filter/poe2/shadow/own2'
import { HOLD_MS, holdPrices2, normalizeHold2 } from '@/web/woke/loot-filter/poe2/shadow/step-hold2'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import { fixture } from '../../helpers/game-data'
import type { PriceDays } from '@/web/background/poe2/price-days'

const FIX = path.join(__dirname, '../../../../testing/fixtures')
const ns2 = (file: string) => parseFilter(gunzipSync(fs.readFileSync(path.join(FIX, 'filters/neversink2', `${file}.filter.gz`))).toString('utf8'))
const SEMI = ns2('2-SEMI-STRICT')
const VERY = ns2('4-VERY-STRICT')
const poe2Item = (file: string) => itemFacts2(fs.readFileSync(path.join(FIX, 'poe2', file), 'utf8'), null)
const currency = (name: string, cls = 'Stackable Currency') => ({ ...itemFacts2([`Item Class: ${cls}`, 'Rarity: Currency', name, '--------', 'Stack Size: 1/20'].join('\n'), null), areaLevel: 80 })

const DAY = 86400e3
const T0 = Date.UTC(2026, 11, 11, 19)
const ON = { cap: START_CAP, until: T0 + 3 * DAY }

describe('PoE 2 league start mode', () => {
  it('has 1.0\'s start date, for its hardcore league too', () => {
    expect(poe2LeagueStart('Conquerors of Wraeclast')).toBe(T0)
    expect(poe2LeagueStart('HC Conquerors of Wraeclast')).toBe(T0)
    expect(poe2LeagueStart('Runes of Aldur')).toBeNull()
    expect(poe2LeagueStart(null)).toBeNull()
  })

  it('is on for the first 3 days only, never in Standard, off when turned off or settled', () => {
    const at = (now: number, extra: Partial<Parameters<typeof leagueStartMode2>[0]> = {}) =>
      leagueStartMode2({ league: 'Conquerors of Wraeclast', startedAt: T0, settled: false, now, ...extra })
    expect(at(T0 - 1)).toBeNull()
    expect(at(T0 + DAY)).toEqual(ON)
    expect(at(T0 + 3 * DAY)).toBeNull()
    expect(at(T0 + DAY, { offIn: 'Conquerors of Wraeclast' })).toBeNull()
    expect(at(T0 + DAY, { offIn: 'Runes of Aldur' })).toEqual(ON)
    expect(at(T0 + DAY, { settled: true })).toBeNull()
    expect(at(T0 + DAY, { league: 'Standard' })).toBeNull()
    expect(at(T0 + DAY, { startedAt: null })).toBeNull()
  })

  it('settles on our own daily price record: 30+ currency lines moving under 15%', () => {
    const record = (n: number, move: number, days = 2): PriceDays => ({
      days: ['2026-12-12', '2026-12-13'].slice(0, days),
      prices: Object.fromEntries(Array.from({ length: n }, (_, i) => [`${i % 2 ? 'Currency' : 'Fragments'}|Orb ${i}|`, days === 2 ? [10, 10 * (1 + move)] : [10]]))
    })
    expect(daysSettled(record(40, 0.05))).toBe(true)
    expect(daysSettled(record(40, 0.4))).toBe(false)
    expect(daysSettled(record(20, 0.05))).toBe(false)
    expect(daysSettled(record(40, 0.05, 1))).toBe(false)
    // Runes aren't counted.
    expect(daysSettled({ days: ['a', 'b'], prices: Object.fromEntries(Array.from({ length: 40 }, (_, i) => [`Runes|R${i}|`, [10, 10]])) })).toBe(false)
    expect(daysSettled(null)).toBe(false)
  })

  it('shows NeverSink 2\'s hidden currency, fragments and runes, not gold', () => {
    expect(startShowsType('currency')).toBe(true)
    expect(startShowsType('currency->omen')).toBe(true)
    expect(startShowsType('fragments->generic')).toBe(true)
    expect(startShowsType('sockets->general')).toBe(true)
    expect(startShowsType('gold')).toBe(false)
    expect(startShowsType('currencyish')).toBe(false)
    const s = defaultPoe2Loot()
    // Semi-strict hides the cheapest supplies; league start shows them.
    const shard = currency('Transmutation Shard')
    expect(matchItem2(applyEdits2(SEMI, s), shard).visibility).toBe('Hide')
    expect(matchItem2(applyEdits2(SEMI, { ...s, vis: startVis(SEMI, s.vis, ON) }), shard).visibility).toBe('Show')
    // Off: nothing changes.
    expect(startVis(SEMI, s.vis, null)).toBe(s.vis)
    // Gold's hidden piles stay hidden (Very strict hides small ones).
    const vis = startVis(VERY, {}, ON)
    expect(Object.keys(vis).some(k => k.startsWith('gold|'))).toBe(false)
    expect(vis['currency|supplymagic']).toBe('Show')
    expect(vis['sockets->general|supplylow']).toBe('Show')
    // NeverSink's minimise catch-alls (font 18, no background) stay hidden:
    // every base they list has a step of its own (WOKEPOET-869).
    expect(Object.keys(vis).filter(k => k.endsWith('|exhide'))).toEqual([])
    expect(vis['fragments->generic|exhide']).toBeUndefined()
  })

  it('shows every base of a minimise catch-all through its own step, not font 18', () => {
    let seen = 0
    for (const doc of [SEMI, VERY]) {
      const on = applyEdits2(doc, { ...defaultPoe2Loot(), vis: startVis(doc, {}, ON) })
      for (const b of doc.blocks) {
        if (b.tier !== 'exhide' || !b.type || !startShowsType(b.type)) continue
        if (!b.conditions.find(c => c.key === 'Class')?.values.includes('Stackable Currency')) continue
        for (const name of b.conditions.find(c => c.key === 'BaseType')?.values ?? []) {
          const got = matchItem2(on, currency(name))
          seen++
          expect(got.visibility, `${b.type} ${name}`).toBe('Show')
          expect(got.final?.block.tier, `${b.type} ${name}`).not.toBe('exhide')
        }
      }
    }
    expect(seen).toBeGreaterThan(100)
  })

  it('shows Very strict\'s hidden cheap currency and runes at Very strict (no Strictness cap, pick 1C)', () => {
    const s = defaultPoe2Loot()
    const on = applyEdits2(VERY, { ...s, vis: startVis(VERY, s.vis, ON) })
    const off = applyEdits2(VERY, s)
    for (const [name, cls] of [['Orb of Transmutation', 'Stackable Currency'], ['Lesser Jeweller\'s Orb', 'Stackable Currency'], ['Lesser Iron Rune', 'Augment']]) {
      const it = currency(name, cls)
      expect(matchItem2(off, it).visibility, name).toBe('Hide')
      expect(matchItem2(on, it).visibility, name).toBe('Show')
    }
  })

  it('keeps a step you hid yourself hidden', () => {
    const vis = startVis(SEMI, { 'currency|supplieslow': 'Hide' }, ON)
    expect(vis['currency|supplieslow']).toBe('Hide')
    expect(matchItem2(applyEdits2(SEMI, { ...defaultPoe2Loot(), vis }), currency('Transmutation Shard')).visibility).toBe('Hide')
  })

  it('leaves real PoE 2 gear and gems as NeverSink has them', () => {
    const s = defaultPoe2Loot()
    const on = applyEdits2(SEMI, { ...s, vis: startVis(SEMI, s.vis, ON) })
    const off = applyEdits2(SEMI, s)
    for (const f of ['UncutSkillGem.txt', 'RareItem.txt', 'MagicItem.txt', 'NormalItem.txt', 'WaystoneMagic.txt']) {
      const it = { ...poe2Item(f), areaLevel: 80 }
      expect(matchItem2(on, it).visibility, f).toBe(matchItem2(off, it).visibility)
    }
  })
})

describe('our own PoE 2 filter: league start and sticky steps', () => {
  const DIV = 100
  it('steps by share of a divine and lifts the price floor for currency in league start', () => {
    expect(stepOf2(150, DIV, 0)).toBe('s')
    expect(stepOf2(25, DIV, 0)).toBe('a')
    expect(stepOf2(0.25, DIV, 0.002)).toBe('e')
    expect(stepOf2(0.1, DIV, 0.002)).toBe('exhide')
    expect(stepOf2(5, null, 0)).toBe('e')
    expect(floorOf2('currency', 5)).toBeGreaterThan(0)
    expect(floorOf2('currency', 5, true)).toBe(0)
    expect(floorOf2('gems->lineage', 5, true)).toBeGreaterThan(0)
  })

  it('hides no priced currency in league start (real PoE 2 data and poe.ninja prices)', () => {
    const items = fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/en/items.ndjson'), 'utf8')
      .trim().split('\n').map(l => JSON.parse(l) as Poe2DataItem)
    const lists = readLists2(items)
    const prices = new Map<string, number>()
    for (const f of ['Currency', 'Runes']) {
      const j = JSON.parse(fixture(`poe2-ninja/${f}.json`)) as { items: Array<{ id: string, name: string }>, lines: Array<{ id: string, primaryValue: number }> }
      for (const it of j.items) {
        const line = j.lines.find(l => l.id === it.id)
        if (line) prices.set(it.name, line.primaryValue)
      }
    }
    const price = (n: string) => prices.get(n) ?? null
    // Uber plus hides cheap currency and runes on price; league start (floor
    // lifted for them, Strictness kept) hides none, while lineage gems keep theirs.
    const off = parseFilter(ownFilter2Text({ level: 6, lists, price, divine: 1 }))
    const on = parseFilter(ownFilter2Text({ level: 6, lists, price, divine: 1, start: true }))
    const hidden = (d: ReturnType<typeof parseFilter>, type: string) => d.blocks.some(b => b.type === type && b.tier === 'exhide' && b.visibility === 'Hide')
    expect(hidden(off, 'currency')).toBe(true)
    expect(hidden(off, 'sockets->general')).toBe(true)
    expect(hidden(on, 'currency')).toBe(false)
    expect(hidden(on, 'sockets->general')).toBe(false)
    // A cheap orb: hidden at Uber plus, shown in league start.
    const cheap = [...prices].filter(([n]) => lists.currency.includes(n)).sort((x, y) => x[1] - y[1])[0][0]
    const it = currency(cheap)
    expect(matchItem2(off, it).visibility).toBe('Hide')
    expect(matchItem2(on, it).visibility).toBe('Show')
  })

  const steps = (_: string, c: number) => stepOf2(c, DIV, 0)
  const run = (live: number, hold: ReturnType<typeof holdPrices2>['next'] | null, now: number) =>
    holdPrices2(new Map([['Omen of Light', live]]), steps, hold, 'Conquerors of Wraeclast', now)

  it('takes a new price within the same step at once', () => {
    const r0 = run(30, null, T0)
    const r1 = run(35, r0.next, T0 + 1000)
    expect(r1.price.get('Omen of Light')).toBe(35)
    expect(r1.held.size).toBe(0)
  })

  it('holds a price that only just crossed a line, and one that cleared it until a day passed', () => {
    // 'a' starts at 20 (0.2 divine).
    const r0 = run(21, null, T0)
    const r1 = run(19, r0.next, T0 + 1000)
    expect(r1.price.get('Omen of Light')).toBe(21)
    expect(r1.held.has('Omen of Light')).toBe(true)
    // Half of 21 clears the line going down: held a day, then let go.
    const r2 = run(10, r1.next, T0 + 2000)
    expect(r2.price.get('Omen of Light')).toBe(21)
    const r3 = run(10, r2.next, T0 + 2000 + HOLD_MS)
    expect(r3.price.get('Omen of Light')).toBe(10)
    expect(r3.held.size).toBe(0)
  })

  it('starts over in another league, and keeps holds for items priced out for a while', () => {
    const r0 = run(21, null, T0)
    const r1 = run(10, r0.next, T0 + 1000)
    expect(holdPrices2(new Map([['Omen of Light', 10]]), steps, r1.next, 'Standard', T0).price.get('Omen of Light')).toBe(10)
    const gone = holdPrices2(new Map(), steps, r1.next, 'Conquerors of Wraeclast', T0 + 5000)
    expect(gone.next.p['Omen of Light']).toBe(21)
    expect(gone.next.s['Omen of Light']).toBe(-(T0 + 1000))
    expect(normalizeHold2(JSON.parse(JSON.stringify(gone.next)))).toEqual(gone.next)
    expect(normalizeHold2({ league: 1 })).toBeNull()
  })
})
