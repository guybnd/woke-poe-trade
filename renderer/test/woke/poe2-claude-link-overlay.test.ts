// The Claude link's overlay side in PoE 2 (web/woke/claude-link/suggestions.ts):
// a trade search Claude runs goes to PoE 2's trade site in PoE 2's league, its
// body sent as Claude wrote it, and a suggested search opens on trade2. The main
// side's PoE 2 tool list is in claude-link.test.ts; PoE 1 is checked last here.
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import type { ClaudeSuggestion } from '@ipc/claude-link'

const LEAGUE = 'Rise of the Abyssal'
const proxied: Array<{ url: string, body: unknown }> = []
const answers: unknown[] = []
let onEvent: ((e: { topic: string, data: unknown }) => void) | null = null

vi.mock('@/web/background/IPC', () => ({
  MainProcess: { onEvent: (_: string, fn: (e: { topic: string, data: unknown }) => void) => { onEvent = fn; return { abort: () => {} } } },
  Host: {
    proxy: async (url: string, init: { body?: string }) => {
      proxied.push({ url, body: init?.body ? JSON.parse(init.body) : null })
      // trade2's own answers: a search id with result hashes, then the listings.
      if (url.includes('/search/')) return new Response(JSON.stringify({ id: 'Qp2', complexity: 3, total: 2, result: ['r0', 'r1'] }))
      return new Response(JSON.stringify({
        result: ['r0', 'r1'].map((id, i) => ({
          id,
          item: { ilvl: 81 + i, corrupted: i === 1, verified: true, realm: 'poe2', implicitMods: [], explicitMods: ['+37% to Cold Resistance'] },
          listing: {
            indexed: new Date(Date.now() - 3600_000).toISOString(),
            price: { type: '~price', amount: 3 + i, currency: 'exalted' },
            account: { name: `seller${i}#1234`, lastCharacterName: `Char${i}`, online: { league: LEAGUE } }
          }
        }))
      }))
    }
  }
}))
const config = { leagueId: 'Mirage', accountName: 'me#0001', woke: { poe2: { leagueId: LEAGUE } }, widgets: [] as unknown[] }
vi.mock('@/web/Config', () => ({
  AppConfig: () => config,
  saveConfig: () => {},
  poeWebApi: () => 'www.pathofexile.com',
  beforeQuitSave: new Set()
}))
vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async (op: string, data: unknown) => {
    if (op === 'claude-answer') answers.push(data)
    if (op === 'suggestions-list') return []
    return null
  }
}))

/* eslint-disable import-x/first */
import { apply, startClaudeLink, tradeSearchUrl } from '@/web/woke/claude-link/suggestions'
/* eslint-enable import-x/first */

const suggestion = (s: Partial<ClaudeSuggestion> = {}): ClaudeSuggestion => ({
  id: 's1',
  kind: 'trade-search',
  title: 'Cold res rings',
  why: 'cheap res',
  createdAt: 1,
  status: 'new',
  resolvedAt: null,
  query: { query: { type: 'Gold Ring', stats: [{ type: 'and', filters: [{ id: 'explicit.stat_4220027924' }] }] }, sort: { price: 'asc' } },
  ...s
})

async function ask (args: unknown) {
  answers.length = 0
  onEvent!({ topic: 'claude-ask', data: { id: 'a1', kind: 'trade-search', args } })
  await vi.waitFor(() => { expect(answers).toHaveLength(1) }, { timeout: 10_000 })
  return answers[0] as { ok: boolean, data?: any, error?: string }
}

describe('Claude link overlay side in PoE 2', () => {
  const opened: string[] = []
  beforeAll(() => {
    Data.useGameData('poe2')
    vi.stubGlobal('window', { open: (u: string) => { opened.push(u) } })
    startClaudeLink()
  })
  afterAll(() => {
    vi.unstubAllGlobals()
    Data.useGameData('poe1')
  })
  beforeEach(() => { proxied.length = 0; opened.length = 0 })

  it("runs Claude's search on trade2 in PoE 2's league, the body as written", async () => {
    const res = await ask({ query: suggestion().query, count: 2 })
    expect(res.ok).toBe(true)
    expect(proxied[0].url).toBe(`www.pathofexile.com/api/trade2/search/poe2/${LEAGUE}`)
    // Status filled in, Claude's stats and type kept: no PoE 1 to PoE 2 rewrite.
    expect(proxied[0].body).toMatchObject({ query: { status: { option: 'securable' }, type: 'Gold Ring', stats: [{ type: 'and', filters: [{ id: 'explicit.stat_4220027924' }] }] }, sort: { price: 'asc' } })
    expect(proxied[1].url).toMatch(/\/api\/trade2\/fetch\/r0,r1/)
    expect(res.data.league).toBe(LEAGUE)
    expect(res.data.url).toBe(`https://www.pathofexile.com/trade2/search/poe2/${encodeURIComponent(LEAGUE)}/Qp2`)
    expect(res.data.listings.map((l: any) => [l.price, l.currency])).toEqual([[3, 'exalted'], [4, 'exalted']])
    // Prices only: no seller.
    expect(JSON.stringify(res.data)).not.toMatch(/seller0|Char0/)
    // Straight after: refused, AI apps get one search every 10 s.
    const again = await ask({ query: suggestion().query })
    expect(again.ok).toBe(false)
    expect(again.error).toMatch(/Wait \d+ s/)
  })

  it('refuses a body with no query', async () => {
    vi.useFakeTimers({ toFake: ['Date'] })
    vi.setSystemTime(Date.now() + 120_000)
    const bad = await ask({ query: { sort: {} } })
    vi.useRealTimers()
    expect(bad.error).toMatch(/query needs/)
  })

  it("a suggested search opens on trade2 in PoE 2's league, or the one Claude named", async () => {
    await apply(suggestion())
    expect(opened[0].startsWith(`https://www.pathofexile.com/trade2/search/poe2/${encodeURIComponent(LEAGUE)}?q=`)).toBe(true)
    const q = JSON.parse(decodeURIComponent(opened[0].split('?q=')[1]))
    expect(q.query.type).toBe('Gold Ring')
    await apply(suggestion({ league: 'Standard' }))
    expect(opened[1]).toMatch(/\/trade2\/search\/poe2\/Standard\?q=/)
  })

  it('PoE 1 opens /trade/search in its own league', () => {
    Data.useGameData('poe1')
    try {
      expect(tradeSearchUrl(suggestion(), config.leagueId, 'www.pathofexile.com')).toMatch(/^https:\/\/www\.pathofexile\.com\/trade\/search\/Mirage\?q=/)
    } finally {
      Data.useGameData('poe2')
    }
  })
})
