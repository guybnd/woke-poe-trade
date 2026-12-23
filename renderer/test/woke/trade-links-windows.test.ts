// The trade pages a window builds itself, from its own setup (nothing drawn):
// the Chronicle's rooms and the Watcher's Eye finder (PoE 1), the waystone
// Planner and Ctrl+Space's item cards (PoE 2).
import { createSSRApp, h, reactive, shallowRef } from 'vue'
import type { Component } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

const LEAGUE = 'My League (PL123)'
const { deps } = vi.hoisted(() => ({ deps: { last: null as null | { tradeUrl: (q: object) => string | null } } }))

vi.mock('@/web/background/IPC', () => ({
  MainProcess: { onEvent: () => ({ abort: () => {} }), sendEvent: () => {} },
  Host: { proxy: async () => new Response('{}'), isElectron: false, onEvent: () => ({ abort: () => {} }) }
}))
vi.mock('@/web/Config', () => ({
  AppConfig: (type?: string) => type ? { merchantOnly: true, builtinBrowser: false } : { language: 'en', accountName: '', apiLatencySeconds: 2, widgets: [], woke: { off: [] } },
  saveConfig: () => {},
  poeWebApi: () => 'www.pathofexile.com',
  beforeQuitSave: new Set()
}))
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => ({ selectedId: shallowRef('My League (PL123)'), startedAt: shallowRef(null), list: shallowRef([]) }) }))
vi.mock('@/web/background/Prices', () => ({
  usePoeninja: () => ({
    xchgRate: shallowRef(200),
    exaltRate: shallowRef(null),
    updatedAt: shallowRef(1),
    isLoading: shallowRef(false),
    queuePricesFetch: () => {},
    findPriceByQuery: () => null,
    findPricesByName: () => []
  })
}))
vi.mock('@/web/woke/search/poe2/cards', async (orig) => ({
  ...(await orig<object>()),
  poe2Lookup: (_: unknown, d: { tradeUrl: (q: object) => string | null }) => { deps.last = d; return () => [] }
}))

// The windows load the UI kit, which touches the page on load (vue is in by now: it
// checks for a real document as it loads).
const opened: string[] = []
vi.stubGlobal('document', { documentElement: { style: { setProperty () {} }, dataset: {}, setAttribute () {} }, addEventListener () {} })
vi.stubGlobal('window', { open: (url: string) => { opened.push(url) }, addEventListener () {}, innerWidth: 1920, innerHeight: 1080, matchMedia: () => ({ matches: false, addEventListener () {} }) })

const { createPresets } = await import('@/web/price-check/filters/create-presets')
const { default: TempleStrip } = await import('@/web/woke/special-items/TempleStrip.vue')
const { default: WatchersEyeWindow } = await import('@/web/woke/watchers-eye/WatchersEyeWindow.vue')
const { default: Poe2Planner } = await import('@/web/woke/map-mods/poe2/Poe2Planner.vue')
const { provider } = await import('@/web/woke/search/poe2/items')
const { openRooms } = await import('@/web/woke/special-items/temple')

const OPTS = { league: LEAGUE, merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: true }

beforeEach(() => { opened.length = 0 })
afterAll(() => { vi.unstubAllGlobals() })

// Runs a window's setup without drawing it, and hands back what it holds.
async function setupOf (comp: unknown, props: Record<string, unknown>): Promise<Record<string, any>> {
  let held: Record<string, any> = {}
  const base = comp as { setup: (p: unknown, c: unknown) => Record<string, any> }
  const bare = { ...base, setup: (p: unknown, c: unknown) => { held = base.setup(p, c); return () => null }, render: undefined, ssrRender: undefined }
  await renderToString(createSSRApp({ render: () => h(bare as Component, props) }))
  return held
}
// The address as the browser reads it. League and search are encoded once, whole.
function read (link: string) {
  const url = new URL(link)
  const [path, q] = link.split('?q=')
  expect(path.endsWith('/' + encodeURIComponent(LEAGUE))).toBe(true)
  expect(q).toBe(encodeURIComponent(decodeURIComponent(q)))
  return { at: url.origin + decodeURIComponent(url.pathname), body: JSON.parse(url.searchParams.get('q')!) }
}

describe('trade links from windows, PoE 1', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it("a Chronicle's room", async () => {
    const item = parseItem(fixture('items/chronicle-atzoatl.txt'))
    const preset = createPresets(item, OPTS).presets[0]
    const strip = await setupOf(TempleStrip, { item, filters: preset.filters, stats: preset.stats })
    strip.openTrade([openRooms(item)[0]])
    const { at, body } = read(opened[0])
    expect(at).toBe(`https://www.pathofexile.com/trade/search/${LEAGUE}`)
    expect(body.query.type).toBe('Chronicle of Atzoatl')
    expect(body.query.stats.flatMap((g: { filters: unknown[] }) => g.filters)).toHaveLength(1)
  })

  it("a Watcher's Eye with the picked mods", async () => {
    const win = await setupOf(WatchersEyeWindow, { config: reactive({ auras: ['Hatred'], offAuras: [], picks: [], atLeast: null }) })
    await vi.waitFor(() => { expect(win.mods.value.length).toBeGreaterThan(0) })
    win.toggle(win.mods.value.find((m: { aura: string }) => m.aura === 'Hatred'))
    win.openTrade()
    const { at, body } = read(opened[0])
    expect(at).toBe(`https://www.pathofexile.com/trade/search/${LEAGUE}`)
    expect(body.query).toMatchObject({ name: "Watcher's Eye", type: 'Prismatic Jewel' })
    expect(body.query.stats[0].filters[0].id).toMatch(/^explicit\.stat_/)
  })
})

describe('trade links from windows, PoE 2', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
  })
  afterAll(() => { Data.useGameData('poe1') })

  it('the waystone Planner', async () => {
    const { loadWaystoneData, waystoneData } = await import('@/web/woke/map-mods/poe2/state')
    loadWaystoneData()
    await vi.waitFor(() => { expect(waystoneData.value).toBeTruthy() })
    const win = await setupOf(Poe2Planner, { state: reactive({ waystone: { ratings: {} }, planner: undefined }) })
    win.openTrade()
    const { at, body } = read(opened[0])
    expect(at).toBe(`https://www.pathofexile.com/trade2/search/poe2/${LEAGUE}`)
    expect(body).toMatchObject({ query: { status: { option: 'securable' }, filters: expect.anything() }, sort: { price: 'asc' } })
    expect(body.query.stats.length).toBeGreaterThan(0)
  })

  it("Ctrl+Space's item cards", () => {
    provider.lookup()
    const { at, body } = read(deps.last!.tradeUrl({ name: 'Mageblood', type: 'Utility Belt' })!)
    expect(at).toBe(`https://www.pathofexile.com/trade2/search/poe2/${LEAGUE}`)
    expect(body).toEqual({ query: { status: { option: 'online' }, name: 'Mageblood', type: 'Utility Belt' }, sort: { price: 'asc' } })
  })
})
