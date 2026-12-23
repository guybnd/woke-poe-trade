/* eslint-disable @typescript-eslint/no-explicit-any -- the palette's own setup state */
// Ctrl+Space as a player has it, in one game: the real item data, a price for
// most items, every tool switched on, saved lists, sales and a session. The
// test file mocks shared/host with `hostAnswers` and item-price-check with
// `checked`, and fakes Date.
import { createHash } from 'crypto'
import fs from 'fs'
import path from 'path'
import { computed, ref } from 'vue'
import { vi } from 'vitest'
import { mountSetup, settle, stubPage } from './mount-setup'
import { sampleRows } from './ninja-rows'

export type Game = 'poe1' | 'poe2'
export const NOW = Date.UTC(2026, 11, 14, 20)
const LEAGUE: Record<Game, string> = { poe1: 'Covens of Umbra', poe2: 'Conquerors of Wraeclast' }
const FIXTURES = path.resolve(__dirname, '../../../testing/fixtures')
const HOUR = 3_600_000

// What the palette did: windows shown, pages opened, price checks asked for.
export const did: string[] = []
export const checked = async (ref: unknown) => { did.push(`price check ${JSON.stringify(ref)}`); return true }

const map = (name: string, ago: number) => ({ key: `${name}:1`, name, areaLevel: 83, enteredAt: NOW - ago * HOUR, leftAt: NOW - ago * HOUR + 300_000, mapMs: 300_000, deaths: 1, npcs: ['Einhar'], char: 'Tester', className: 'Deadeye', charLevel: 92, levelsGained: 0 })
const sale = (id: string, name: string, typeLine: string, amount: number, ago: number) => ({ id, at: NOW - ago * HOUR, name, typeLine, baseType: typeLine, frameType: name ? 3 : 5, icon: '', stack: 1, price: { amount, currency: 'divine' } })
const rate = { perHour: 300, playMs: 2 * HOUR, hubMs: 0, offMs: 0 }

function docs (league: string): Record<string, unknown> {
  return {
    [`${league}-glance`]: { league, at: NOW - HOUR, chaos: 40_000, netChaos: 900, divine: 180, perHourChaos: 300, todayChaos: 2000, rates: { '1h': rate, '2h': rate, '3h': rate, 'today': rate, 'fromLog': true }, selling: [{ name: 'Orb of Fusing', count: 900, chaos: 400, d1: 420, d7: 500, lostChaos: 100 }] },
    [`${league}-run-glance`]: { league, name: 'Breach farm', startAt: NOW - 3 * HOUR, at: NOW - HOUR, profitChaos: 1500, maps: 12, perHourChaos: 500, costPerMapChaos: 20 },
    [`${league}-run-board`]: { league, rows: [{ name: 'Breach farm', count: 3, maps: 40, fights: 0, profitChaos: 5000, perMapChaos: 125, perHour: { play: 500, clock: 400 }, costPerMapChaos: 20, perMapNoTopChaos: 100, small: false }] },
    [`${league}-run-last`]: { league, id: 'r1', name: 'Essence farm', startAt: NOW - 30 * HOUR, stoppedAt: NOW - 27 * HOUR, profitChaos: 900, maps: 9, perMapChaos: 100, usualPerMapChaos: 90, tips: [] },
    [`${league}-pending`]: { league, readAt: NOW - HOUR, listings: [sale('l1', '', 'Divine Orb', 1, 50), sale('l2', 'Headhunter', 'Leather Belt', 40, 90)], firstSeen: { l1: NOW - 50 * HOUR, l2: NOW - 90 * HOUR } },
    [`${league}-cheapest`]: { league, checks: {} },
    [`line-out:${league}`]: { league, sale: ['s3'], listed: [] },
    nights: [{ id: 'n1', startedAt: NOW - 30 * HOUR, endedAt: NOW - 27 * HOUR, maps: [{ name: 'Strand', count: 4, ms: 1_200_000, deaths: 1 }], strip: [], mapMs: 2 * HOUR, otherMs: HOUR, deathsAt: [NOW - 28 * HOUR], profitChaos: 900, divine: 180, best: { name: 'Divine Orb', chaos: 180 } }],
    recent: [map('Strand', 2), map('Dunes', 3)]
  }
}
let league = ''
export async function hostAnswers (op: string, args: any): Promise<unknown> {
  if (op === 'doc-get' || op === 'doc-get-strict') return docs(league)[args.key] ?? (/recent/.test(args.key) ? docs(league).recent : null)
  if (op === 'trade-history') return { league, sales: [sale('s1', 'Headhunter', 'Leather Belt', 41, 2), sale('s2', '', 'Mageblood', 2, 26), sale('s3', '', 'Divine Orb', 9, 3)] }
  if (op === 'pob-list') return { dir: '', builds: [{ relPath: '3.30/Breach farmer LA.xml', name: 'Breach farmer LA', folder: '3.30', mtime: 0, className: 'Ranger', ascendClassName: 'Deadeye', level: 92, mainSkill: 'Lightning Arrow' }] }
  if (op === 'market-import-status') return { imported: true }
  if (op === 'market-latest' || op === 'doc-list') return []
  if (op === 'market-series') return { times: [], rows: {} }
  if (op === 'game-files') return { log: 'Client.txt', config: 'poe2_production_Config.ini' }
  return null
}

// A price for most items, the same every run: every ninth has none.
function poe1Prices (): string {
  const byType = new Map<string, unknown[]>()
  sampleRows().forEach((r, i) => {
    if (i % 9 === 4 && !/^(Chaos|Divine|Exalted) Orb$/.test(r.name)) return
    const chaos = r.name === 'Divine Orb' ? 180 : r.name === 'Chaos Orb' ? 1 : r.name === 'Exalted Orb' ? 12 : Math.round(10 ** ((i * 7919 % 1000) / 250) * 10) / 100
    const list = byType.get(r.type) ?? []
    list.push({ name: r.name, ...(r.variant ? { variant: r.variant } : {}), chaos, graph: [0, 2, i % 40, 5, null, 3, 4] })
    byType.set(r.type, list)
  })
  return JSON.stringify({ overviews: [...byType].map(([type, lines]) => ({ type, lines })) })
}
function reply (url: string): Response {
  if (url.includes('/api/trade2/data/leagues')) return new Response(JSON.stringify({ result: [{ id: LEAGUE.poe2, realm: 'poe2', text: LEAGUE.poe2 }, { id: 'Standard', realm: 'poe2', text: 'Standard' }] }))
  if (url.includes('/api/leagues')) return new Response(JSON.stringify([{ id: 'Standard', rules: [] }, { id: LEAGUE.poe1, rules: [], startAt: '2026-11-13T19:00:00Z' }]))
  if (url.includes('/dense/overviews')) return new Response(poe1Prices())
  const file = path.join(FIXTURES, 'poe2-ninja', `${/type=(\w+)/.exec(url)?.[1]}.json`)
  return fs.existsSync(file) ? new Response(fs.readFileSync(file)) : new Response('', { status: 503 })
}

// Saved and Recent: a search, an item with a price, one with none.
const LISTS: Record<Game, () => object> = {
  poe1: () => ({ saved: [{ q: 'item rarity' }, { type: 'UniqueAccessory', name: 'Headhunter' }, { type: 'UniqueAccessory', name: 'Gone' }], queries: ['kaom', 'item rarity'], recent: [{ type: 'Currency', name: 'Divine Orb' }, { type: 'Currency', name: 'Gone' }] }),
  poe2: () => ({ saved: [{ q: 'item rarity' }, { type: 'UNIQUE', name: 'Headhunter' }, { type: 'UNIQUE', name: 'Gone' }], queries: ['kaom', 'item rarity'], recent: [{ type: 'ITEM', name: 'Exalted Orb' }, { type: 'ITEM', name: 'Gone' }] })
}
export async function setLists (widget: object) {
  const { searchLists } = await import('@/web/woke/search/widget')
  const { isPoe2Data } = await import('@/assets/data')
  Object.assign(searchLists(widget as any, isPoe2Data()), LISTS[isPoe2Data() ? 'poe2' : 'poe1']())
}

/** Call once per test file: the modules keep their game. */
export async function openPalette (game: Game) {
  league = LEAGUE[game]
  stubPage()
  vi.stubGlobal('requestAnimationFrame', (fn: () => void) => setTimeout(fn, 0))
  Object.assign(window, { screenX: 0, screenY: 0, open: (url: string) => { did.push(`open ${url}`) } })
  const g = await import('@/web/woke/game')
  g.activeGame.value = game
  g.hideForGame(game)
  const Data = await import('@/assets/data')
  Data.useGameData(game)
  await Data.init('en')
  if (game === 'poe2') await (await import('@/web/woke/poe2/start')).startPoe2()
  const { Host } = await import('@/web/background/IPC')
  Host.proxy = (async (url: string) => reply(url)) as any
  Host.sendEvent = (e: any) => { if (e.name === 'CLIENT->MAIN::user-action') did.push(JSON.stringify(e.payload)) }
  Host.onEvent('MAIN->CLIENT::widget-action', e => { did.push(`action ${e.target}`) })
  Host.onEvent('MAIN->CLIENT::item-text', e => { did.push(`item text ${e.clipboard}`) })

  const C = await import('@/web/Config')
  const { MODULES, addModule } = await import('@/web/woke/modules')
  // As with the stash reader on (net-worth/enable.ts).
  addModule({ id: 'net-worth', name: 'Net worth', description: 'Your stash value from your own tabs', group: 'economy', widgetTypes: ['woke-net-worth'], icon: { fa: 'fas fa-scale-balanced' }, needs: [], optIn: true, games: ['poe1', 'poe2'] })
  const own: Record<string, object> = {
    'woke-regex-library': { entries: [{ id: 3, name: 'Breach no reflect', text: '"!eflec|t regen"', category: 'Atlas/Breach juice', tags: [], notes: '', hotkey: null }] },
    'woke-trade-searches': { entries: [{ id: 7, name: 'Splinters bulk', url: 'https://www.pathofexile.com/trade/search/Standard/abc', category: 'Breach', tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null, openCount: 2 }] },
    'woke-atlas-strategies': { strategies: [{ id: 1, name: 'Essence farm', folder: 'Juicing', league, tags: ['breach'], treeUrl: '', threads: [], scarabs: '', device: '', regex: '', notes: '' }] },
    'woke-market-tracker': { view: 'prices', watchlist: [{ type: 'Currency', name: 'Divine Orb', variant: '' }] },
    'woke-loot-filter': { reloadViaChat: true, reloadHotkey: 'Ctrl + F9', profiles: [] },
    'woke-map-mods': { scanHotkey: 'Alt + S' }
  }
  if (game === 'poe2') for (const w of [own['woke-regex-library'], own['woke-trade-searches'], own['woke-market-tracker']] as any[]) w.poe2 = { ...w }
  const config = C.defaultConfig()
  const types = [...new Set([...MODULES.flatMap(m => m.widgetTypes), 'settings', 'woke-search'])]
  config.widgets = types.map((wmType, i) => ({
    wmId: i + 1, wmType, wmTitle: '', wmWants: 'hide', wmZorder: wmType === 'woke-search' ? 'exclusive' : null, wmFlags: [], anchor: { pos: 'tc', x: 50, y: 16 }, ...own[wmType]
  })) as any
  Object.assign(config, { leagueId: league, realm: 'pc-ggg', language: 'en', woke: { ...config.woke, off: [], poe2: { leagueId: league } } })
  C.updateConfig(config)
  await (await import('@/web/background/Leagues')).useLeagues().load()
  const ninja = (await import('@/web/background/Prices')).usePoeninja()

  const wmLog = (name: string) => (id: number, ...rest: unknown[]) => { did.push([name, C.AppConfig().widgets.find(w => w.wmId === id)?.wmType, ...rest].join(' ')) }
  const wm = {
    active: ref(true),
    widgets: computed(() => C.AppConfig().widgets),
    setFlag: wmLog('flag'),
    hide: wmLog('hide'),
    show: (id: number) => { wmLog('show')(id); if (id === widget.wmId) widget.wmWants = 'show' }
  }
  const widget = C.AppConfig().widgets.find(w => w.wmType === 'woke-search') as any
  const { searchRequest } = await import('@/web/woke/search/widget')
  const WidgetSearch = (await import('@/web/woke/search/WidgetSearch.vue')).default
  // Asked for before the palette is there: it opens on it as it mounts.
  searchRequest.value = { query: 'divine orb' }
  const { state, unmount } = mountSetup(WidgetSearch, { config: widget }, { wm })
  const tookRequest = state.open && state.query === 'divine orb' && searchRequest.value == null
  for (let i = 0; i < 200 && ninja.updatedAt.value == null; i++) await settle(5)
  await vi.waitFor(() => { if (!state.snapshot) throw new Error('no prices') }, { timeout: 10_000, interval: 20 })
  await setLists(widget)
  return { state, widget, unmount, tookRequest }
}

const hash = (v: unknown) => createHash('sha1').update(JSON.stringify(v, (_k, x) => typeof x === 'function' ? undefined : x) ?? '').digest('hex').slice(0, 10)
const label = (s: any) => `${s.label}${s.note ? ` · ${s.note}` : ''}${s.capped ? ' (capped)' : ''}`

/** A row in full: what it says, its card or prices, its pane, and what Enter, Alt+Enter and Ctrl+F do. */
async function rowOf (state: any, e: any): Promise<string> {
  state.selected = e
  const pane = [state.enterHint, state.details, state.baseUniques, state.beastBox, state.cardDropName, state.cardGroup, state.craftKind, state.unidName, state.pinTarget(), state.tipOf(e), e.kind === 'item' ? state.noPriceNote(e) : null]
  did.length = 0
  for (const key of [{ key: 'Enter' }, { key: 'Enter', altKey: true }, { code: 'KeyF', key: 'f', ctrlKey: true }]) {
    state.onKey({ preventDefault () {}, stopPropagation () {}, ...key })
    state.selected = e
  }
  await Promise.resolve()
  const { card, ...rest } = { ...e, action: undefined }
  return `    ${e.kind} ${e.id} | ${e.name} | ${e.sub} | ${[...(card?.actions ?? []).map((a: any) => a.label), e.verb].filter(Boolean).join(', ')} | row ${hash([rest, card])} pane ${hash(pane)} does ${hash(did)}`
}

/** Every group and row of a search, in order, as `rowOf` has them. */
export async function searchInFull (palette: { state: any, widget: any }, query: string): Promise<string> {
  const { state, widget } = palette
  const reset = async () => {
    widget.wmWants = 'show'
    await setLists(widget)
    state.query = query
    await settle(2)
  }
  await reset()
  const out = [`"${query}"`, `  chips ${state.chips.map((c: any) => `${c.label} ${c.count}`).join(', ')}`, `  folded ${state.sections.map((s: any) => `${label(s)}: ${s.entries.map((e: any) => e.name).join(' / ')}`).join(' // ')}`]
  const raw = state.rawSections as any[]
  for (const s of raw) {
    out.push(`  ${label(s)}`)
    for (const e of s.entries) out.push(await rowOf(state, e))
  }
  return out.join('\n')
}

/** The same, short enough to keep in a file: each group's first rows, and what Enter says. */
export async function searchInShort ({ state }: { state: any }, query: string): Promise<string> {
  state.query = query
  await settle(2)
  return [`"${query}"`, ...(state.rawSections as any[]).map(s => {
    return `  ${label(s)}: ${s.entries.slice(0, 3).map((e: any) => { state.selected = e; return `${e.under ? '> ' : ''}${e.name} [${e.kind === 'lookup' ? e.card.actions[0]?.label ?? '' : e.verb ?? state.enterHint}]` }).join(' / ')}`
  })].join('\n')
}
