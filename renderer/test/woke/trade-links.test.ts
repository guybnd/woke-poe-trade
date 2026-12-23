// The pathofexile.com search pages the tools open: the whole address, per game,
// for every builder that isn't inside a window (those: trade-links-windows.test.ts).
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'

vi.mock('@/web/background/IPC', () => ({
  MainProcess: { onEvent: () => ({ abort: () => {} }), sendEvent: () => {} },
  Host: { proxy: async () => new Response('{}') }
}))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ language: 'en', widgets: [] }),
  saveConfig: () => {},
  poeWebApi: () => 'www.pathofexile.com',
  beforeQuitSave: new Set()
}))

/* eslint-disable import-x/first */
import { tradeSearchUrl as claudeUrl } from '@/web/woke/claude-link/suggestions'
import { tradeLink } from '@/web/woke/disenchant/widget'
import { poe2TradeUrl } from '@/web/woke/megalo/poe2/pool'
import { newItemTradeUrl } from '@/web/woke/new-item/query'
import { orbTradeUrl } from '@/web/woke/scrying/scry'
import { tradeUrl } from '@/web/woke/search/search'
import { identifiedTradeUrl, unidentifiedTradeUrl } from '@/web/woke/shared/unid-prices'
import { tradeResultUrl, tradeSearchUrl } from '@/web/woke/shared/trade-url'
import type { ClaudeSuggestion } from '@ipc/claude-link'
/* eslint-enable import-x/first */

const SITE = 'https://www.pathofexile.com'
// A private league's name has brackets and spaces.
const LEAGUE = 'My League (PL123)'
const L = 'My%20League%20(PL123)'
const q = (body: unknown) => encodeURIComponent(JSON.stringify(body))
const suggestion = (query: unknown) => ({ id: 's', kind: 'trade-search', query }) as unknown as ClaudeSuggestion

describe('trade links, PoE 1', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('a named item (search, item menu, build gear)', () => {
    expect(tradeUrl(LEAGUE, { name: "Kaom's Heart", type: 'Glorious Plate' }))
      .toBe(`${SITE}/trade/search/${L}?q=${q({ query: { status: { option: 'online' }, name: "Kaom's Heart", type: 'Glorious Plate' }, sort: { price: 'asc' } })}`)
    expect(tradeUrl(LEAGUE, { type: 'x' }, 'ru.pathofexile.com').startsWith(`https://ru.pathofexile.com/trade/search/${L}?q=`)).toBe(true)
  })

  it('unidentified and identified copies of a rolled unique', () => {
    const body = (identified: string) => ({
      query: { status: { option: 'securable' }, name: "Watcher's Eye", type: 'Prismatic Jewel', stats: [], filters: { misc_filters: { filters: { identified: { option: identified } } } } },
      sort: { price: 'asc' }
    })
    expect(unidentifiedTradeUrl(LEAGUE, "Watcher's Eye")).toBe(`${SITE}/trade/search/${L}?q=${q(body('false'))}`)
    expect(identifiedTradeUrl(LEAGUE, "Watcher's Eye")).toBe(`${SITE}/trade/search/${L}?q=${q(body('true'))}`)
  })

  it('a unique to disenchant', () => {
    expect(tradeLink(LEAGUE, { name: "Speaker's Wreath", base: 'Prophet Crown' }, 84, 'ru.pathofexile.com', true))
      .toBe(`https://ru.pathofexile.com/trade/search/${L}?q=${q({ query: { status: { option: 'online' }, name: "Speaker's Wreath", type: 'Prophet Crown', filters: { misc_filters: { filters: { ilvl: { min: 84 } } } } }, sort: { price: 'asc' } })}`)
  })

  it("a map's Scrying Orb", () => {
    expect(orbTradeUrl(LEAGUE, '2279'))
      .toBe(`${SITE}/trade/search/${L}?q=${q({ query: { status: { option: 'securable' }, type: { discriminator: 'scrying_orb', option: '2279' }, stats: [] }, sort: { price: 'asc' } })}`)
  })

  it('an item the data lacks, and a search Claude suggests', () => {
    expect(newItemTradeUrl(LEAGUE, { name: 'A & B', type: 'C+D' }))
      .toBe(`${SITE}/trade/search/${L}?q=${q({ query: { status: { option: 'online' }, name: 'A & B', type: 'C+D', filters: {} }, sort: { price: 'asc' } })}`)
    expect(claudeUrl(suggestion({ query: { term: '50% #1' } }), LEAGUE, 'www.pathofexile.com'))
      .toBe(`${SITE}/trade/search/${L}?q=${q({ query: { term: '50% #1' } })}`)
  })
})

describe('trade links, PoE 2', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
  })
  afterAll(() => { Data.useGameData('poe1') })

  it('a named item, its item level under type filters', () => {
    expect(tradeUrl(LEAGUE, { name: 'Mageblood', type: 'Utility Belt', filters: { misc_filters: { filters: { ilvl: { min: 80 } } } } }))
      .toBe(`${SITE}/trade2/search/poe2/${L}?q=${q({ query: { status: { option: 'online' }, name: 'Mageblood', type: 'Utility Belt', filters: { type_filters: { filters: { ilvl: { min: 80 } } } }, stats: [] }, sort: { price: 'asc' } })}`)
  })

  // The price check's "identified on trade" for an unidentified rolled unique opened PoE 1's site in PoE 2.
  it('unidentified and identified copies of a rolled unique', () => {
    const body = (identified: string) => ({
      query: { status: { option: 'securable' }, name: 'Morior Invictus', stats: [], filters: { misc_filters: { filters: { identified: { option: identified } } } } },
      sort: { price: 'asc' }
    })
    expect(identifiedTradeUrl(LEAGUE, 'Morior Invictus')).toBe(`${SITE}/trade2/search/poe2/${L}?q=${q(body('true'))}`)
    expect(unidentifiedTradeUrl(LEAGUE, 'Morior Invictus')).toBe(`${SITE}/trade2/search/poe2/${L}?q=${q(body('false'))}`)
    // On one base, the base goes with the name.
    expect(new URL(identifiedTradeUrl(LEAGUE, 'Megalomaniac')).searchParams.get('q')).toContain('"name":"Megalomaniac","type":"Diamond"')
  })

  it('a Megalomaniac or Pale Sovereign search', () => {
    expect(poe2TradeUrl(LEAGUE, { type: 'Diamond', name: 'Megalomaniac' }))
      .toBe(`${SITE}/trade2/search/poe2/${L}?q=${q({ query: { status: { option: 'online' }, type: 'Diamond', name: 'Megalomaniac' }, sort: { price: 'asc' } })}`)
  })

  it('a search Claude suggests, sent as written', () => {
    expect(claudeUrl(suggestion({ query: { type: 'Gold Ring' } }), LEAGUE, 'www.pathofexile.com'))
      .toBe(`${SITE}/trade2/search/poe2/${L}?q=${q({ query: { type: 'Gold Ring' } })}`)
  })
})

describe('the shared builder', () => {
  const body = { query: { term: '50% #1 & more' } }
  it.each([
    ['PoE 1', false, `${SITE}/trade/search/${L}`],
    ['PoE 2', true, `${SITE}/trade2/search/poe2/${L}`]
  ])('%s: a search by its body, and one by its id', (_, poe2, page) => {
    expect(tradeSearchUrl(LEAGUE, body, { poe2 })).toBe(`${page}?q=${q(body)}`)
    expect(tradeResultUrl(LEAGUE, 'AbC123', { poe2 })).toBe(`${page}/AbC123`)
  })
  it('follows the game on screen and the host given', () => {
    expect(tradeResultUrl('Standard', 'x', { host: 'ru.pathofexile.com' })).toBe('https://ru.pathofexile.com/trade/search/Standard/x')
    Data.useGameData('poe2')
    try {
      expect(tradeResultUrl('Standard', 'x')).toBe(`${SITE}/trade2/search/poe2/Standard/x`)
    } finally {
      Data.useGameData('poe1')
    }
  })
})
