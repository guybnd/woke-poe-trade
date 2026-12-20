// The trade allowance card (WOKEPOET-942, Guy's picks D2 / A2 / L2 and his item
// type chart with Exclude), PoE 1: real items give the price check's item
// types, and a PoE 1 allowance (no stash sync) gives the card and the
// lockout's why. PoE 2 is in poe2/trade-allowance.test.ts.
import { beforeAll, describe, expect, it } from 'vitest'
import type { WokeTradeAllowance } from '@ipc/woke-ops'
import { tradeTypeLabel, tagHeader, priceCheckTag } from '@/web/woke/trade-allowance/type-label'
import { cardFor, levelOf, lockWhy, meterLine, periodLabel, topShare, waitLabel, worstKind } from '@/web/woke/trade-allowance/allowance'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'

const NOW = Date.UTC(2026, 11, 8, 7)
const calls = (searches: number, fetches: number) => ({ searches, fetches })

// Real PoE 1 limits (8 Dec): 30 of 100 reads in 5 min would be 30%; here 64%.
export function poe1Allowance (): WokeTradeAllowance {
  const w = (rule: string, max: number, period: number, hits: number) => ({ rule, max, period, penalty: 60, hits, share: hits / max })
  const fetchW = [w('Account', 6, 4, 1), w('Ip', 12, 4, 2), w('Ip', 16, 12, 3), w('Ip', 100, 300, 64), w('Ip', 1000, 10800, 310)]
  const searchW = [w('Account', 3, 5, 0), w('Ip', 15, 60, 3), w('Ip', 60, 300, 13)]
  return {
    at: NOW,
    search: { policy: 'trade-search-request-limit', readAt: NOW - 20_000, windows: searchW, fullest: searchW[2], blockedUntil: null },
    fetch: { policy: 'trade-fetch-request-limit', readAt: NOW - 20_000, windows: fetchW, fullest: fetchW[3], blockedUntil: null },
    usage: [{
      period: 300,
      bySource: { 'overlay': calls(13, 54), 'stash-sync': calls(0, 0) },
      byCategory: {},
      byTool: { 'price-check': calls(11, 46), 'stash-sync': calls(0, 0), 'other': calls(2, 8) },
      byType: [
        { tool: 'price-check', key: 'Rare gloves', searches: 6, fetches: 30 },
        { tool: 'price-check', key: 'Divination cards', searches: 3, fetches: 8 },
        { tool: 'price-check', key: '=Auxium', searches: 2, fetches: 8 }
      ]
    }]
  }
}

describe('item types from real PoE 1 items', () => {
  beforeAll(loadGameData)
  it('names gear by rarity, gems and cards by kind, uniques by name', () => {
    expect(tradeTypeLabel(parseItem(fixture('items/rare-belt-catalysed.txt')))).toBe('Rare belts')
    expect(tradeTypeLabel(parseItem(fixture('items/unique-belt-catalysed.txt')))).toBe('=Auxium')
    expect(tradeTypeLabel(parseItem(fixture('items/gem-enlighten.txt')))).toBe('Skill gems')
    expect(tradeTypeLabel(parseItem(fixture('items/card-the-calling.txt')))).toBe('Divination cards')
    expect(tradeTypeLabel(parseItem(fixture('items/map-rare-t16.txt')))).toBe('Maps')
  })
  it('sends the type as an ASCII header', () => {
    const tag = priceCheckTag(parseItem(fixture('items/unique-belt-catalysed.txt')))
    expect(tagHeader(tag)).toEqual({ 'X-Woke-Trade': 'price-check;%3DAuxium' })
    expect(tagHeader(undefined)).toEqual({})
  })
})

describe('the card, PoE 1', () => {
  it('shows the fuller kind with its tools and item types, and no stash sync', () => {
    const a = poe1Allowance()
    expect(worstKind(a)).toBe('fetch')
    expect(topShare(a)).toBeCloseTo(0.64)
    expect(meterLine(a.fetch)).toBe('64/100 · 5 min')
    const c = cardFor(a, 'fetch', {}, NOW, false)!
    expect(c.level).toBe('warn')
    expect(c.tools.map(t => `${t.label} ${t.n}`)).toEqual(['Price check 46', 'Other tools 8'])
    expect(c.types.map(t => `${t.label} ${t.n}`)).toEqual(['Rare gloves 30', 'Divination cards 8', 'Auxium 8'])
    // A unique keeps its name for the item tooltip; nothing is excludable in PoE 1.
    expect(c.types[2].item).toBe('Auxium')
    expect(c.types.some(t => t.canExclude)).toBe(false)
    expect(c.advice).toEqual(['Rare gloves: 30 reads from 6 price checks.', 'The 5 min window clears within 4 min 40 s.'])

    // The card's chips (round-2 polish ta-card): short text, the sentence for the hover.
    expect(c.tips.map(t => [t.kind, t.short, t.exclude])).toEqual([['top', 'Rare gloves 30', null], ['clears', '5m', null]])
    expect(c.tips.map(t => t.line)).toEqual(c.advice)
  })
  it('gives no advice under half', () => {
    const a = poe1Allowance()
    a.fetch!.fullest = { ...a.fetch!.fullest!, hits: 30, share: 0.3 }
    expect(cardFor(a, 'fetch', {}, NOW, false)!.advice).toEqual([])
    expect(cardFor(a, 'fetch', {}, NOW, false)!.tips).toEqual([])
  })
  it('says why a lockout came', () => {
    const a = poe1Allowance()
    a.search!.blockedUntil = NOW + 58_000
    a.search!.fullest = { rule: 'Ip', max: 15, period: 60, penalty: 120, hits: 16, share: 16 / 15 }
    a.usage.push({ period: 60, bySource: { 'overlay': calls(16, 0), 'stash-sync': calls(0, 0) }, byCategory: {}, byTool: { 'price-check': calls(15, 0), 'stash-sync': calls(0, 0), 'other': calls(1, 0) }, byType: [] })
    expect(worstKind(a)).toBe('search')
    expect(lockWhy(a)).toEqual({ line: '16 searches in 1 min (limit 15): 15 price checks, 1 other.', sync: 0 })
    expect(cardFor(a, 'search', {}, NOW, false)!.blockedFor).toBe(58_000)
  })
  it('counts reads by the tool that read them, not as price checks', () => {
    const a = poe1Allowance()
    a.fetch!.blockedUntil = NOW + 30_000
    expect(lockWhy(a)).toEqual({ line: '64 reads in 5 min (limit 100): 46 by price check, 8 other.', sync: 0 })
  })
})

describe('words', () => {
  it('levels, periods and waits', () => {
    expect([levelOf(0.49), levelOf(0.5), levelOf(0.79), levelOf(0.8)]).toEqual(['ok', 'warn', 'warn', 'bad'])
    expect([periodLabel(4), periodLabel(60), periodLabel(300), periodLabel(10800)]).toEqual(['4 s', '1 min', '5 min', '3 h'])
    expect([waitLabel(500), waitLabel(100_000), waitLabel(3_660_000)]).toEqual(['1 s', '1 min 40 s', '1 h 1 min'])
  })
})
