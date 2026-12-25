// The data files the woke modules read (public/data, some updated live between
// releases), one table for all of them: one read for every caller, a failed
// read (HTTP 500) told the way each module tells it and tried again next time,
// and newer data read in place of the old. PoE 1 and PoE 2, on the real files.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const live = vi.hoisted(() => ({ listeners: new Set<() => void>(), root: '/data/' }))
vi.mock('@/web/woke/app/live-data', () => ({
  dataFileUrl: (file: string) => live.root + file,
  onSharedDataChange: (fn: () => void) => { live.listeners.add(fn); return () => { live.listeners.delete(fn) } }
}))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { onEvent: () => {}, sendEvent: () => {}, connected: true }, Host: {} }))
vi.mock('@/web/Config', () => ({ poeWebApi: () => '', AppConfig: () => ({ widgets: [] }) }))
vi.mock('@/web/background/Prices', () => ({
  usePoeninja: () => ({ queuePricesFetch: () => {}, updatedAt: { value: null }, isLoading: { value: false }, xchgRate: { value: null }, findPricesByName: () => [], findPriceByQuery: () => null })
}))
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => ({ selectedId: { value: null } }) }))
vi.mock('@/web/woke/ui/tooltip/item-price-check', () => ({ canPriceCheck: () => true }))

type Game = 'poe1' | 'poe2'
interface Case {
  file: string
  game: Game
  // Imports the module and gives its load, and the ref it fills (if any).
  open: () => Promise<{ load: () => unknown, value?: () => unknown }>
  // What a failed read gives its caller.
  fails: 'null' | 'throws' | 'quiet'
  // After newer data: read at once ('now'), or on the next ask ('next').
  // Left out: a file no download brings, whose module keeps what it has.
  newer?: 'now' | 'next'
}

const CASES: Case[] = [
  { file: 'card-drops.json', game: 'poe1', fails: 'null', open: async () => ({ load: (await import('@/web/woke/card-drops/card-drops')).loadCardDrops }) },
  { file: 'affix-tiers.json', game: 'poe1', fails: 'quiet', open: async () => { const m = await import('@/web/woke/loot-filter/id-mods'); return { load: m.loadAffixTable, value: () => m.affixTable.value } } },
  { file: 'poe2/filter-names.json', game: 'poe2', fails: 'quiet', newer: 'now', open: async () => { const m = await import('@/web/woke/loot-filter/poe2/filter-names'); return { load: m.loadFilterNames, value: () => m.filterNames.value } } },
  { file: 'map-bonuses.json', game: 'poe1', fails: 'null', newer: 'now', open: async () => { const m = await import('@/web/woke/map-mods/bonuses'); return { load: m.loadMapBonuses, value: () => m.mapBonusData.value } } },
  { file: 'poe2/expedition-mods.json', game: 'poe2', fails: 'null', newer: 'now', open: async () => { const m = await import('@/web/woke/map-mods/poe2/expedition'); return { load: m.loadExpeditionData, value: () => m.expeditionData.value } } },
  { file: 'poe2/waystone-mods.json', game: 'poe2', fails: 'null', newer: 'now', open: async () => { const m = await import('@/web/woke/map-mods/poe2/state'); return { load: m.loadWaystoneData, value: () => m.waystoneData.value } } },
  { file: 'implicit-sources.json', game: 'poe1', fails: 'null', open: async () => { const m = await import('@/web/woke/price-insight/eldritch-listing'); return { load: m.loadImplicitTable, value: () => m.implicitTable.value } } },
  { file: 'poe2/explicit-pools.json', game: 'poe2', fails: 'throws', newer: 'next', open: async () => ({ load: (await import('@/web/woke/price-insight/explicit-pools')).loadExplicitPools }) },
  { file: 'poe2/forgemarks.json', game: 'poe2', fails: 'throws', newer: 'next', open: async () => ({ load: (await import('@/web/woke/price-insight/explicit-pools')).loadForgedMods }) },
  { file: 'quest-items.json', game: 'poe1', fails: 'throws', newer: 'next', open: async () => { const m = await import('@/web/woke/quest-items/quest-items'); return { load: m.loadQuestItems, value: () => m.questTables.poe1.value } } },
  { file: 'poe2/quest-items.json', game: 'poe2', fails: 'throws', newer: 'next', open: async () => { const m = await import('@/web/woke/quest-items/quest-items'); return { load: m.loadQuestItems, value: () => m.questTables.poe2.value } } },
  { file: 'runeshape-combinations.json', game: 'poe2', fails: 'quiet', newer: 'now', open: async () => ({ load: (await import('@/web/woke/runeshape/runes')).loadCombinations }) },
  { file: 'bestiary-data.json', game: 'poe1', fails: 'quiet', open: async () => { const m = await import('@/web/woke/search/lookups/bestiary-load'); return { load: m.loadBestiary, value: () => m.bestiaryData.value } } },
  { file: 'poe2/trials.json', game: 'poe2', fails: 'throws', newer: 'now', open: async () => { const m = await import('@/web/woke/search/poe2/trials-data'); return { load: m.loadTrialsFile, value: () => m.trialsFile.value } } },
  { file: 'soul-cores.json', game: 'poe1', fails: 'throws', open: async () => { const m = await import('@/web/woke/soul-cores/useImbue'); return { load: m.loadSoulCoreData, value: () => m.soulCoreData.value } } },
  { file: 'mod-tiers.json', game: 'poe1', fails: 'null', newer: 'next', open: async () => ({ load: (await import('@/web/woke/ui/tooltip/mod-tiers')).loadModTiers }) },
  { file: 'league/vaults.json', game: 'poe1', fails: 'null', newer: 'next', open: async () => ({ load: (await import('@/web/woke/vaults/vaults')).loadVaults }) },
  { file: 'league/viscera.json', game: 'poe1', fails: 'null', newer: 'next', open: async () => ({ load: (await import('@/web/woke/wickerman/viscera')).loadViscera }) }
]

const realFetch = globalThis.fetch
let asked: string[] = []
let failing = 0
// Reads held back until let through, by request number.
let hold: Promise<void> | null = null

beforeEach(() => {
  vi.resetModules()
  live.listeners.clear()
  live.root = '/data/'
  asked = []
  failing = 0
  hold = null
  vi.spyOn(console, 'warn').mockImplementation(() => {})
  vi.stubGlobal('fetch', async (url: string) => {
    asked.push(url)
    const wait = hold
    if (failing > 0) { failing--; return new Response('', { status: 500 }) }
    const res = await realFetch(url.replace(/^\/new\//, '/data/'))
    await wait
    return res
  })
})
afterEach(() => { vi.unstubAllGlobals(); vi.restoreAllMocks() })

const newerData = () => { live.root = '/new/'; for (const fn of [...live.listeners]) fn() }
const settle = async () => { for (let i = 0; i < 5; i++) await new Promise(resolve => setTimeout(resolve, 0)) }
const useGame = async (game: Game) => { (await import('@/assets/data')).useGameData(game) }

describe.each(CASES)('$game $file', ({ file, game, open, fails, newer }) => {
  beforeEach(async () => { await useGame(game) })

  it('is read once for every caller', async () => {
    const { load, value } = await open()
    const [a, b] = await Promise.all([load(), load()])
    await load()
    expect(asked).toEqual([`/data/${file}`])
    expect(b).toBe(a)
    if (fails !== 'quiet' && file !== 'soul-cores.json') expect(a).toBeTruthy()
    if (value) expect(value()).toBeTruthy()
  })

  it(`a failed read (${fails}) is tried again on the next ask`, async () => {
    failing = 1
    const { load, value } = await open()
    if (fails === 'throws') await expect(load()).rejects.toThrow()
    else expect(await load()).toBe(fails === 'null' ? null : undefined)
    if (value) expect(value()).toBeNull()
    await load()
    expect(asked).toHaveLength(2)
    if (value) expect(value()).toBeTruthy()
  })

  it.runIf(newer)(`newer data is read ${newer === 'now' ? 'at once' : 'on the next ask'}`, async () => {
    const { load, value } = await open()
    await load()
    const old = value?.()
    newerData()
    await settle()
    expect(asked).toHaveLength(newer === 'now' ? 2 : 1)
    await load()
    expect(asked).toEqual([`/data/${file}`, `/new/${file}`])
    if (value) { expect(value()).toBeTruthy(); expect(value()).not.toBe(old) }
  })

  it.runIf(newer)('newer data before anything asked reads nothing', async () => {
    await open()
    newerData()
    await settle()
    expect(asked).toEqual([])
  })
})

// Files no download brings: a read running when other data changes still counts.
describe.each(CASES.filter(c => !c.newer))('$game $file', ({ game, open }) => {
  it('is kept when other data changes, a read still running too', async () => {
    await useGame(game)
    const { load, value } = await open()
    const first = load() as Promise<unknown>
    newerData()
    await first
    if (value) expect(value()).toBeTruthy()
    await load()
    expect(asked).toHaveLength(1)
  })
})

// These fill a ref only from the newest read: one overtaken by newer data must
// not put the old file back.
describe.each(CASES.filter(c => ['map-bonuses.json', 'poe2/expedition-mods.json', 'poe2/waystone-mods.json', 'quest-items.json', 'poe2/quest-items.json', 'poe2/trials.json'].includes(c.file)))('$game $file', ({ game, open }) => {
  it('a read newer data overtook does not put its old file back', async () => {
    await useGame(game)
    const { load, value } = await open()
    let release = () => {}
    hold = new Promise(resolve => { release = resolve })
    const old = load() as Promise<unknown>
    hold = null
    newerData()
    await load()
    const now = value!()
    expect(now).toBeTruthy()
    release()
    await old
    expect(value!()).toBe(now)
  })
})

// A save or a list waiting for the first read finds the ref filled after it.
describe.each(CASES.filter(c => c.newer === 'now' && c.file !== 'runeshape-combinations.json' && c.file !== 'poe2/trials.json'))('$game $file', ({ game, open }) => {
  it('a first read an update overtook is done only once the newer one is', async () => {
    await useGame(game)
    const { load, value } = await open()
    const wait = (ms: number) => new Promise<void>(resolve => { setTimeout(resolve, ms) })
    hold = wait(5)
    const first = load() as Promise<unknown>
    hold = wait(60)
    newerData()
    await first
    expect(value!()).toBeTruthy()
  })
})

describe('what a module gives instead of reading', () => {
  it('PoE 2 has no vault table, and PoE 1 no PoE 2 filter names', async () => {
    await useGame('poe2')
    expect(await (await import('@/web/woke/vaults/vaults')).loadVaults()).toBeNull()
    await useGame('poe1')
    await (await import('@/web/woke/loot-filter/poe2/filter-names')).loadFilterNames()
    expect(asked).toEqual([])
  })

  it('PoE 1 item art: a failed read waits for newer data, not the next redraw', async () => {
    const { ninjaArt } = await import('@/web/woke/market/ninja-icons')
    failing = 1
    ninjaArt('Viscera', 'x')
    await settle()
    ninjaArt('Viscera', 'x')
    await settle()
    expect(asked).toEqual(['/data/league/ninja-icons.json'])
    newerData()
    ninjaArt('Viscera', 'x')
    await settle()
    ninjaArt('Viscera', 'x')
    expect(asked).toEqual(['/data/league/ninja-icons.json', '/new/league/ninja-icons.json'])
    const file = await (await realFetch('/data/league/ninja-icons.json')).json() as Record<string, Record<string, string>>
    const [name, path] = Object.entries(file.Viscera)[0]
    expect(ninjaArt('Viscera', name)).toBe(`https://web.poecdn.com/gen/image/${path}`)
  })

  it('PoE 2 compare data: read once, again after a failure and with newer data', async () => {
    await useGame('poe2')
    const { loadCompareData } = await import('@/web/woke/search/lookups/compare-data')
    failing = 1
    expect(loadCompareData()).toBeNull()
    await settle()
    expect(loadCompareData()).toBeNull()
    expect(loadCompareData()).toBeNull()
    await vi.waitFor(() => { expect(loadCompareData()).toBeTruthy() })
    expect(asked).toHaveLength(2)
    newerData()
    expect(loadCompareData()).toBeNull()
    await vi.waitFor(() => { expect(loadCompareData()).toBeTruthy() })
    expect(asked[2]).toBe('/new/poe2/uniques.json')
  })
})

// Ctrl+Space asks on every key: a failed file waits a minute.
describe.each([
  { file: 'poe2/corruption.json', query: 'vaal', open: async () => (await import('@/web/woke/search/poe2/corruption')).provider },
  { file: 'poe2/maps.json', query: 'savannah', open: async () => (await import('@/web/woke/search/poe2/maps')).provider },
  { file: 'poe2/gem-levels.json', query: 'spark', open: async () => (await import('@/web/woke/search/poe2/items')).provider }
])('poe2 $file in Ctrl+Space', ({ file, query, open }) => {
  const reads = () => asked.filter(u => u.endsWith(file))
  it('one read; a failed one again after a minute; newer data at the next search', async () => {
    await useGame('poe2')
    const provider = await open()
    const search = async () => { provider.lookup()(query, { price: () => null } as never); await settle() }
    const clock = vi.spyOn(Date, 'now')
    const start = 1_800_000_000_000
    clock.mockReturnValue(start)
    failing = 99
    await search()
    failing = 0
    await search()
    expect(reads()).toHaveLength(1)
    clock.mockReturnValue(start + 61_000)
    await search()
    await search()
    await vi.waitFor(async () => { await search(); expect(reads()).toHaveLength(2) })
    clock.mockReturnValue(start + 200_000)
    await search()
    expect(reads()).toHaveLength(2)
    newerData()
    await search()
    expect(reads()).toEqual([`/data/${file}`, `/data/${file}`, `/new/${file}`])
  })
})

it('PoE 2 gem tooltip levels: one read; a failed one again after a minute; newer data at the next hover', async () => {
  await useGame('poe2')
  const { loadPoe2Tip } = await import('@/web/woke/ui/tooltip/poe2/tip')
  const reads = () => asked.filter(u => u.endsWith('gem-levels.json'))
  const clock = vi.spyOn(Date, 'now')
  const start = 1_800_000_000_000
  clock.mockReturnValue(start)
  // The item text first, so the failure is the levels' own.
  await (await import('@/assets/data/poe2/wiki')).loadPoe2ItemText()
  failing = 1
  expect(await loadPoe2Tip('Spark', 'gem' as never)).toBeTruthy()
  await loadPoe2Tip('Spark', 'gem' as never)
  expect(reads()).toHaveLength(1)
  clock.mockReturnValue(start + 61_000)
  await loadPoe2Tip('Spark', 'gem' as never)
  await loadPoe2Tip('Spark', 'gem' as never)
  expect(reads()).toHaveLength(2)
  newerData()
  await loadPoe2Tip('Spark', 'gem' as never)
  expect(reads()).toEqual(['/data/poe2/gem-levels.json', '/data/poe2/gem-levels.json', '/new/poe2/gem-levels.json'])
})

describe('a failed read with a readable body (an error page as JSON) is a failure', () => {
  const errorOnce = () => {
    const file = globalThis.fetch
    let first = true
    vi.stubGlobal('fetch', async (url: string) => {
      if (first) { first = false; return new Response('{"message":"Not found"}', { status: 404 }) }
      return await file(url)
    })
  }
  it('PoE 1 eldritch implicits', async () => {
    errorOnce()
    const { loadImplicitTable, implicitTable } = await import('@/web/woke/price-insight/eldritch-listing')
    expect(await loadImplicitTable()).toBeNull()
    expect(implicitTable.value).toBeNull()
    expect((await loadImplicitTable())?.eldritch).toBeTruthy()
  })
  it('PoE 1 Blood Altar recipes', async () => {
    errorOnce()
    const { loadBestiary, bestiaryData } = await import('@/web/woke/search/lookups/bestiary-load')
    await loadBestiary()
    expect(bestiaryData.value).toBeNull()
    await loadBestiary()
    expect(bestiaryData.value).toBeTruthy()
  })
})

describe('readers that kept the old file when newer data arrived', () => {
  // The app's own file, and the download's changed copy of it.
  const download = (file: string, change: (data: { k: Record<string, [string, string]>, p: Array<[string, string]>, items: Array<[string, string, string, number]> }) => void) => {
    const own = globalThis.fetch
    vi.stubGlobal('fetch', async (url: string) => {
      const res = await own(url)
      if (url !== `/new/${file}`) return res
      const data = await res.json()
      change(data)
      return new Response(JSON.stringify(data))
    })
  }

  it.each([['poe1', 'tips/keywords.json'], ['poe2', 'poe2/keywords.json']] as const)('%s tooltip keywords', async (game, file) => {
    await useGame(game)
    download(file, d => { d.k.WokeNew = ['Woke New', 'A new keyword']; d.p.push(['Woke New', 'WokeNew']) })
    const { gameKeywords, keywords, loadKeywords } = await import('@/web/woke/ui/tooltip/keywords')
    expect(gameKeywords()).toBeNull()
    await vi.waitFor(() => { expect(gameKeywords()).toBeTruthy() })
    loadKeywords()
    expect(asked).toEqual([`/data/${file}`])
    expect(keywords.value.entry('WokeNew')).toBeNull()
    // A tooltip already open follows, and never loses its underlines meanwhile.
    newerData()
    expect(keywords.value.all().length).toBeGreaterThan(40)
    await vi.waitFor(() => { expect(keywords.value.entry('WokeNew')?.term).toBe('Woke New') })
    expect(asked).toEqual([`/data/${file}`, `/new/${file}`])
  })

  it('tooltip keywords after a game switch are the new game\'s, and back', async () => {
    await useGame('poe1')
    const { gameKeywords, loadKeywords } = await import('@/web/woke/ui/tooltip/keywords')
    const ready = async () => await vi.waitFor(() => { const k = gameKeywords(); expect(k).toBeTruthy(); return k! })
    const one = (await ready()).all()
    await useGame('poe2')
    expect(gameKeywords()).toBeNull()
    expect((await ready()).all()).not.toEqual(one)
    await useGame('poe1')
    expect(gameKeywords()).toBeNull()
    expect((await ready()).all()).toEqual(one)
    failing = 1
    await useGame('poe2')
    loadKeywords()
    await settle()
    await ready()
  })

  it('PoE 2 loot filter day-one prices', async () => {
    await useGame('poe2')
    await (await import('@/assets/data')).init()
    download('poe2/day1-prices.json', d => { for (const row of d.items) row[3] *= 2 })
    ;(await import('@/web/woke/loot-filter/loot-game')).lootGame.value = 'poe2'
    const { loadOwnTables, ownTables } = await import('@/web/woke/loot-filter/own-lists')
    const reads = () => asked.filter(u => u.endsWith('day1-prices.json'))
    newerData()
    live.root = '/data/'
    await settle()
    expect(reads()).toEqual([])
    await loadOwnTables()
    await loadOwnTables()
    expect(reads()).toEqual(['/data/poe2/day1-prices.json'])
    const old = ownTables.value!
    const [name, price] = [...old.guesses].find(([, v]) => v > 1)!
    newerData()
    await vi.waitFor(() => { expect(ownTables.value).not.toBe(old) }, 5000)
    expect(ownTables.value!.guesses.get(name)).toBeCloseTo(price * 2, 5)
    expect(reads()).toEqual(['/data/poe2/day1-prices.json', '/new/poe2/day1-prices.json'])
  })

  it('PoE 2 day-one prices stay when the newer file fails to read, and it is tried again', async () => {
    await useGame('poe2')
    await (await import('@/assets/data')).init()
    ;(await import('@/web/woke/loot-filter/loot-game')).lootGame.value = 'poe2'
    const { loadOwnTables, ownTables } = await import('@/web/woke/loot-filter/own-lists')
    await loadOwnTables()
    const old = ownTables.value!
    expect(old.guesses.size).toBeGreaterThan(50)
    const own = globalThis.fetch
    let broken = true
    vi.stubGlobal('fetch', async (url: string) => {
      const res = await own(url)
      return broken && url === '/new/poe2/day1-prices.json' ? new Response('', { status: 500 }) : res
    })
    newerData()
    await loadOwnTables()
    expect(ownTables.value!.guesses.size).toBe(old.guesses.size)
    broken = false
    await vi.waitFor(async () => { await loadOwnTables(); expect(ownTables.value).not.toBe(old) }, 5000)
    expect(ownTables.value!.guesses).toEqual(old.guesses)
    expect(asked.filter(u => u === '/new/poe2/day1-prices.json')).toHaveLength(2)
  })

  it('PoE 1 loot filter lists come with the app: newer data reads nothing', async () => {
    await useGame('poe1')
    const { loadOwnTables, ownTables } = await import('@/web/woke/loot-filter/own-lists')
    await loadOwnTables()
    const had = ownTables.value
    expect(had).toBeTruthy()
    newerData()
    await settle()
    expect(ownTables.value).toBe(had)
    expect(asked).toEqual([])
  })
})
