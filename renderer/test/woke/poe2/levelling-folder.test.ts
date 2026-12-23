// The ready-made Levelling folder in Trade searches (trade-searches/levelling.ts), with each game's real stat and item data.
import fs from 'fs'
import path from 'path'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { init, useGameData } from '@/assets/data'
import { PRESETS, addLevelling, levellingSearches } from '@/web/woke/trade-searches/levelling'
import { emptyEntry, sortEntries, type TradeSearchList } from '@/web/woke/trade-searches/widget'
import { forgetNames, statTradeIds } from '@/web/woke/search/lookups/trade-words'
import { poe2StatIds } from '@/web/woke/search/poe2/trade-words'

vi.mock('@/web/price-check/trade/common', () => ({ getTradeEndpoint: () => 'www.pathofexile.com' }))

const load = (game: 'poe1' | 'poe2') => async () => { useGameData(game); await init('en'); forgetNames() }
const pools = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/explicit-pools.json'), 'utf8'))
afterAll(load('poe1'))

describe.each(['poe1', 'poe2'] as const)('%s', (game) => {
  beforeAll(load(game))
  const made = () => levellingSearches(game === 'poe2' ? poe2StatIds(() => pools) : statTradeIds, 'Standard')
  const query = (url: string) => JSON.parse(new URL(url).searchParams.get('q')!).query

  it('every search reads in full and has its level', () => {
    const list = made()
    expect(list.map(s => s.name)).toEqual(PRESETS[game].flatMap(f => f.searches.map(s => s[0])))
    for (const s of list) {
      expect(new URL(s.url).pathname).toBe(game === 'poe2' ? '/trade2/search/poe2/Standard' : '/trade/search/Standard')
      const q = query(s.url)
      if (s.folder === 'Uniques') { expect(q.name).toBe(s.name); continue }
      expect(q.filters.req_filters.filters.lvl.max).toBe(Number(s.folder.slice(6)))
      expect(q.stats.flatMap((g: { filters: unknown[] }) => g.filters).length + Object.keys(q.filters).length).toBeGreaterThan(2)
    }
  })
  it('an empty list gets it open, once, in the order written', () => {
    const list: TradeSearchList = { entries: [] }
    addLevelling(list, made())
    expect(list.folders!.map(f => f.name)).toEqual(['Levelling', 'Levelling/Level 30', 'Levelling/Level 60', 'Levelling/Uniques'])
    expect(list.closedFolders).toBeUndefined()
    expect(sortEntries(list.entries, 'opened').map(e => e.name)).toEqual(made().map(s => s.name))
    expect(new Set(list.entries.map(e => e.id)).size).toBe(list.entries.length)
    // Removed by the player: it stays removed.
    list.entries = []; list.folders = []
    addLevelling(list, made())
    expect(list.entries).toEqual([])
  })
})

describe('a list with searches', () => {
  beforeAll(load('poe1'))
  const entry = (id: number, category: string) => ({ ...emptyEntry([]), id, name: `s${id}`, url: 'https://www.pathofexile.com/trade/search/Standard/a', category })
  it('keeps its own folders first and gets it folded', () => {
    const list: TradeSearchList = { entries: [entry(4, 'Uniques'), entry(9, '')], folders: [{ name: 'Rings', icon: 'item:Divine Orb' }] }
    addLevelling(list, levellingSearches(statTradeIds, 'Standard'))
    expect(list.folders!.map(f => f.name).slice(0, 3)).toEqual(['Rings', 'Uniques', 'Levelling'])
    expect(list.folders![0].icon).toBe('item:Divine Orb')
    expect(list.closedFolders).toEqual(['Levelling'])
    expect(list.entries.slice(0, 2).map(e => e.id)).toEqual([4, 9])
  })
  it('comes after a folder that only has folders in it', () => {
    const list: TradeSearchList = { entries: [entry(1, 'Builds/Mine')] }
    addLevelling(list, levellingSearches(statTradeIds, 'Standard'))
    expect(list.folders!.map(f => f.name).slice(0, 3)).toEqual(['Builds', 'Builds/Mine', 'Levelling'])
  })
  it('a Levelling folder of the player\'s own takes them', () => {
    const list: TradeSearchList = { entries: [entry(1, 'leveling/act 1')] }
    addLevelling(list, levellingSearches(statTradeIds, 'Standard'))
    expect(new Set(list.entries.map(e => e.category.split('/')[0]))).toEqual(new Set(['leveling']))
    expect(list.closedFolders).toEqual(['leveling/Level 30', 'leveling/Level 60', 'leveling/Uniques'])
  })
})
