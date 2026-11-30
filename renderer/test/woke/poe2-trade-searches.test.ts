// PoE 2's saved trade searches (trade-searches/poe2/game-list.ts): a list of
// their own and trade2 URLs, with PoE 1's list and URLs left as they were.
import { describe, it, expect } from 'vitest'
import { reactive } from 'vue'
import { gameLeagueOf, gameList, gameListRead, gameWithLeague, poe2LeagueOf, poe2WithLeague } from '@/web/woke/trade-searches/poe2/game-list'
import { emptyEntry, ensureFolder } from '@/web/woke/trade-searches/widget'
import type { TradeSearchesWidget } from '@/web/woke/trade-searches/widget'

const POE1_URL = 'https://www.pathofexile.com/trade/search/Mirage/AbC123'
const POE2_URL = 'https://www.pathofexile.com/trade2/search/poe2/Rise%20of%20the%20Abyssal/XyZ789'

function widget (): TradeSearchesWidget {
  const w = { wmId: 5, wmType: 'woke-trade-searches', entries: [{ ...emptyEntry([]), name: 'Mirage gear', url: POE1_URL }], lastFolder: 'Gear', view: 'pinned' }
  return w as unknown as TradeSearchesWidget
}

describe('gameList', () => {
  it('PoE 1 uses the widget itself and adds nothing', () => {
    const w = widget()
    const before = JSON.stringify(w)
    expect(gameList(w, false)).toBe(w)
    expect(JSON.stringify(w)).toBe(before)
  })

  it('PoE 2 starts with an empty list of its own', () => {
    const w = widget()
    const list = gameList(w, true)
    expect(list).not.toBe(w)
    expect(list.entries).toEqual([])
    expect(list.view).toBeUndefined()
    expect(list.lastFolder).toBeUndefined()
  })

  it('PoE 2 saves never touch PoE 1 searches, folders or view', () => {
    const w = widget()
    const list = gameList(w, true)
    list.entries.push({ ...emptyEntry(list.entries), name: 'Abyss rings', url: POE2_URL })
    ensureFolder(list, 'Rings')
    list.lastFolder = 'Rings'
    list.view = 'all'
    expect(w.entries.map(e => e.name)).toEqual(['Mirage gear'])
    expect(w.folders).toBeUndefined()
    expect(w.lastFolder).toBe('Gear')
    expect(w.view).toBe('pinned')
    expect(gameList(w, true).entries.map(e => e.name)).toEqual(['Abyss rings'])
    expect(gameList(w, false).entries.map(e => e.name)).toEqual(['Mirage gear'])
  })

  it('keeps PoE 2 searches through a save and reload', () => {
    const w = widget()
    gameList(w, true).entries.push({ ...emptyEntry([]), name: 'Abyss rings', url: POE2_URL })
    const reloaded = JSON.parse(JSON.stringify(w)) as TradeSearchesWidget
    expect(gameList(reloaded, true).entries.map(e => e.url)).toEqual([POE2_URL])
  })

  it('works on reactive settings, and reading it in a computed is stable', () => {
    const w = reactive(widget()) as TradeSearchesWidget
    const a = gameList(w, true)
    const b = gameList(w, true)
    expect(a).toBe(b)
    a.entries.push({ ...emptyEntry([]), name: 'x', url: POE2_URL })
    expect(w.poe2?.entries.length).toBe(1)
  })

  it('reading never adds the PoE 2 list', () => {
    const w = widget()
    expect(gameListRead(w, false)).toBe(w)
    expect(gameListRead(w, true).entries).toEqual([])
    expect(w.poe2).toBeUndefined()
    gameList(w, true).entries.push({ ...emptyEntry([]), name: 'x', url: POE2_URL })
    expect(gameListRead(w, true).entries.map(e => e.name)).toEqual(['x'])
  })

  it('a broken PoE 2 list starts again empty', () => {
    const w = widget() as TradeSearchesWidget & { poe2: unknown }
    w.poe2 = { entries: 'nope' }
    expect(gameList(w, true).entries).toEqual([])
  })
})

describe('trade2 URLs', () => {
  it('reads and swaps the league in a PoE 2 link', () => {
    expect(poe2LeagueOf(POE2_URL)).toBe('Rise of the Abyssal')
    expect(poe2WithLeague(POE2_URL, 'Standard')).toBe('https://www.pathofexile.com/trade2/search/poe2/Standard/XyZ789')
    expect(poe2WithLeague('https://www.pathofexile.com/trade2/exchange/poe2/Standard/abc', 'Fate of the Vaal')).toBe('https://www.pathofexile.com/trade2/exchange/poe2/Fate%20of%20the%20Vaal/abc')
    expect(poe2WithLeague(`${POE2_URL}/live`, 'Standard')).toBe('https://www.pathofexile.com/trade2/search/poe2/Standard/XyZ789/live')
  })

  it('leaves links it does not know as they are', () => {
    expect(poe2LeagueOf(POE1_URL)).toBeNull()
    expect(poe2WithLeague(POE1_URL, 'Standard')).toBe(POE1_URL)
    expect(poe2WithLeague(POE2_URL, null)).toBe(POE2_URL)
  })

  it('PoE 1 keeps its own URL rules', () => {
    expect(gameLeagueOf(POE1_URL, false)).toBe('Mirage')
    expect(gameWithLeague(POE1_URL, 'Keepers', false)).toBe('https://www.pathofexile.com/trade/search/Keepers/AbC123')
    expect(gameLeagueOf(POE2_URL, false)).toBeNull()
    expect(gameWithLeague(POE2_URL, 'Keepers', false)).toBe(POE2_URL)
  })

  it('PoE 2 follows the picked league on trade2 links only', () => {
    expect(gameLeagueOf(POE2_URL, true)).toBe('Rise of the Abyssal')
    expect(gameWithLeague(POE2_URL, 'Standard', true)).toContain('/trade2/search/poe2/Standard/')
    expect(gameWithLeague(POE1_URL, 'Standard', true)).toBe(POE1_URL)
  })
})
