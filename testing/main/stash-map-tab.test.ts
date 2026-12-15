// The map tab (main/src/woke/personal/stash-reader.ts): read through
// /api/stash, special map sections only, each again only when its count
// changed. Fixtures are trimmed real replies. No live calls.
import { describe, it, expect, beforeEach } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { SECTION_FRESH_MS, StashReader, readCache } from '../../main/src/woke/personal/stash-reader'
import type { HttpReply } from '../../main/src/woke/personal/stash-reader'
import { StashApiError, apiStashId, parseApiStash, specialSections } from '../../main/src/woke/personal/stash-parse'

const fixture = (name: string) => fs.readFileSync(path.join(__dirname, '..', 'fixtures', 'stash', name), 'utf8')

const MAP_ID = 'b552e885569c1b5bd429b375ba36897d630aa8ac39ef9526cf811f7fa41c0da5'
const PROFILE = '<title>View Profile - Path of Exile - Guy#1234</title>'

beforeEach(() => {
  process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-maptab-'))
})

describe('map tab reply', () => {
  it('lists every section with its map and count', () => {
    const r = parseApiStash(fixture('map-root.json'))
    expect(r.id).toBe('b552e88556')
    expect(r.items).toEqual([])
    expect(r.children.map(c => [c.section, c.name, c.count])).toEqual([
      ['special', 'Nightmare Map', 2],
      ['special', 'Nightmare Map', 58],
      ['special', 'Valdo Map', 31],
      ['special', 'The Eradicator', 24],
      ['unique', 'Mao Kun', 8],
      ['tier16', 'Map (Tier 16)', 72]
    ])
  })

  it('special sections only: tiers and unique maps stay unread', () => {
    const r = parseApiStash(fixture('map-root.json'))
    expect(specialSections(r.children).map(c => c.name)).toEqual(['Nightmare Map', 'Nightmare Map', 'Valdo Map', 'The Eradicator'])
  })

  it('a section reply brings its maps as ordinary stash items', () => {
    const r = parseApiStash(fixture('map-nightmare.json'))
    expect(r.items).toHaveLength(2)
    expect(r.items[0]).toMatchObject({ typeLine: 'Nightmare Map', baseType: 'Nightmare Map', frame: 2, stack: 1 })
    expect(r.items[0].name).toBeTruthy()
  })

  it('an error reply throws with its code', () => {
    expect(() => parseApiStash('{"error":{"code":6,"message":"Forbidden"}}')).toThrow(StashApiError)
    expect(() => parseApiStash('<html>')).toThrow(StashApiError)
    expect(() => parseApiStash('{}')).toThrow(StashApiError)
  })

  it('the /api/stash id is the first 10 characters of the listed one', () => {
    expect(apiStashId(MAP_ID)).toBe('b552e88556')
    expect(apiStashId('i18')).toBeNull()
  })
})

describe('reading a map tab', () => {
  const TABS = [
    { n: 'Currency', i: 0, id: 'c0', type: 'CurrencyStash', colour: { r: 0, g: 0, b: 0 } },
    { n: 'Maps', i: 1, id: MAP_ID, type: 'MapStash', colour: { r: 0, g: 0, b: 0 } },
    { n: 'Gear', i: 2, id: 'g2', type: 'PremiumStash', colour: { r: 0, g: 0, b: 0 } }
  ]

  interface Opts { mapStatus?: number, order?: 'map-first', slowAfter?: number }

  function makeReader (root: () => string, opts: Opts = {}) {
    let clock = 1_000_000
    const asked: string[] = []
    const tabs = opts.order ? TABS : TABS.slice(0, 2)
    const list = JSON.stringify({ numTabs: tabs.length, tabs, items: [] })
    let apiCalls = 0
    let slowed = false
    const reader = new StashReader({
      fetch: async (url): Promise<HttpReply> => {
        const u = new URL(url)
        if (u.pathname.endsWith('/my-account')) return { status: 200, headers: {}, body: PROFILE }
        if (u.pathname.startsWith('/api/stash/')) {
          asked.push(u.pathname)
          if (opts.mapStatus) return { status: opts.mapStatus, headers: {}, body: '{"error":{"code":1,"message":"Resource not found"}}' }
          if (opts.slowAfter != null && !slowed && ++apiCalls > opts.slowAfter) {
            slowed = true
            return { status: 429, headers: { 'retry-after': '30' }, body: '' }
          }
          const parts = u.pathname.split('/')
          return { status: 200, headers: {}, body: parts.length === 5 ? root() : fixture('map-nightmare.json') }
        }
        asked.push(`tab ${u.searchParams.get('tabIndex')!}`)
        return { status: 200, headers: {}, body: u.searchParams.get('tabs') === '1' ? list : '{"items":[]}' }
      },
      now: () => clock,
      sleep: async (ms) => { clock += ms },
      onStatus: () => {},
      choice: async () => ({ template: 'custom', ids: ['c0', MAP_ID, 'g2'] })
    })
    return { reader, asked, advance: (ms: number) => { clock += ms } }
  }

  it('one call for the sections, one per special section, never by tab index', async () => {
    const { reader, asked } = makeReader(() => fixture('map-root.json'))
    await reader.setLeague('Covens')
    const s = await reader.read('manual')
    expect(s.error).toBeNull()
    expect(asked).toEqual([
      'tab 0',
      '/api/stash/Covens/b552e88556',
      '/api/stash/Covens/b552e88556/a63b6072f5',
      '/api/stash/Covens/b552e88556/83dabd519c',
      '/api/stash/Covens/b552e88556/6ce2c8c285',
      '/api/stash/Covens/b552e88556/30357be5df'
    ])
    const maps = (await readCache('Covens'))!.tabs.find(t => t.id === MAP_ID)!
    expect(maps.sections!.map(x => x.name)).toEqual(['Nightmare Map', 'Nightmare Map', 'Valdo Map', 'The Eradicator'])
    // The fake answers every section with the same two maps.
    expect(maps.items).toHaveLength(8)
    expect(maps.readAt).not.toBeNull()
  })

  it('reads a section again only when its count changed, and drops a section gone', async () => {
    let root = fixture('map-root.json')
    const { reader, asked } = makeReader(() => root)
    await reader.setLeague('Covens')
    await reader.read('manual')
    asked.length = 0
    const json = JSON.parse(root)
    json.stash.children.find((c: { id: string }) => c.id === '6ce2c8c285').metadata.items = 30
    json.stash.children = json.stash.children.filter((c: { id: string }) => c.id !== '30357be5df')
    root = JSON.stringify(json)
    const s = await reader.read('manual')
    expect(s.error).toBeNull()
    expect(asked).toEqual(['tab 0', '/api/stash/Covens/b552e88556', '/api/stash/Covens/b552e88556/6ce2c8c285'])
    const maps = (await readCache('Covens'))!.tabs.find(t => t.id === MAP_ID)!
    expect(maps.sections!.map(x => [x.name, x.count])).toEqual([['Nightmare Map', 2], ['Nightmare Map', 58], ['Valdo Map', 30]])
    expect(maps.items).toHaveLength(6)
  })

  it('reads a same-count section again after a day: a swapped map keeps the count', async () => {
    const { reader, asked, advance } = makeReader(() => fixture('map-root.json'))
    await reader.setLeague('Covens')
    await reader.read('manual')
    asked.length = 0
    advance(SECTION_FRESH_MS + 1)
    await reader.read('manual')
    expect(asked.filter(p => p.split('/').length === 6)).toHaveLength(4)
  })

  it('a 403 on the map tab fails that tab only: not signed out, the other tabs still read', async () => {
    const { reader, asked } = makeReader(() => fixture('map-root.json'), { mapStatus: 403, order: 'map-first' })
    await reader.setLeague('Covens')
    const s = await reader.read('manual')
    expect(s.error).toBeNull()
    expect(s.account).toBe('Guy#1234')
    expect(asked).toEqual(['tab 0', '/api/stash/Covens/b552e88556', 'tab 2'])
    // Never read and refused: left out of the cache, so the rest still counts.
    const cache = (await readCache('Covens'))!
    expect(cache.tabs.map(t => t.name)).toEqual(['Currency', 'Gear'])
    expect(cache.tabs.every(t => t.readAt != null)).toBe(true)
  })

  it('slowed down half way, the next read goes on from the sections already read', async () => {
    const { reader, asked, advance } = makeReader(() => fixture('map-root.json'), { slowAfter: 3 })
    await reader.setLeague('Covens')
    const s = await reader.read('manual')
    expect(s.error).toBeNull()
    expect(s.waiting).toBe(1)
    let maps = (await readCache('Covens'))!.tabs.find(t => t.id === MAP_ID)!
    expect(maps.readAt).toBeNull()
    expect(maps.sections!.filter(x => x.count >= 0)).toHaveLength(2)
    asked.length = 0
    advance(10 * 60 * 1000)
    await reader.read('manual')
    expect(asked.filter(p => p.split('/').length === 6)).toEqual(['/api/stash/Covens/b552e88556/6ce2c8c285', '/api/stash/Covens/b552e88556/30357be5df'])
    maps = (await readCache('Covens'))!.tabs.find(t => t.id === MAP_ID)!
    expect(maps.readAt).not.toBeNull()
    expect(maps.items).toHaveLength(8)
  })

  it('a refused map read says signed out', async () => {
    const { reader } = makeReader(() => '{"error":{"code":6,"message":"Forbidden"}}')
    await reader.setLeague('Covens')
    const s = await reader.read('manual')
    expect(s.error?.kind).toBe('signed-out')
  })
})
