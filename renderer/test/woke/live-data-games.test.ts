// Which downloaded files each game reads (app/live-data.ts). PoE 2 reads its
// own items, stats and tables and the patch list, from main's 'poe2' folder:
// never PoE 1's items, stats, vaults, viscera or ninja icons, even when a
// PoE 1 download is there.
import { beforeEach, describe, expect, it, vi } from 'vitest'

const state = vi.hoisted(() => ({ poe2: false, asked: [] as Array<{ name: string, args: any }>, version: 7 as number | null }))

vi.mock('@/web/background/IPC', () => ({ MainProcess: { isElectron: true } }))
vi.mock('@/assets/data', () => ({ isPoe2Data: () => state.poe2, useLiveData: vi.fn() }))
vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async (name: string, args: any) => { state.asked.push({ name, args }); return state.version }
}))

const files: Record<string, unknown> = {
  '/data/data-version.json': { version: 5, shared: {}, files: { en: { items: 'own-items', stats: 'own-stats' }, 'poe2/en': { items: 'own-items2', stats: 'own-stats2' } } },
  '/live-data/poe2/shared.json': ['league/patches.json', 'poe2/areas.json'],
  '/live-data/poe2/files.json': { items: 'h2' },
  '/live-data/poe2/items.ndjson': 'new PoE 2 items',
  '/data/poe2/en/stats.ndjson': 'own PoE 2 stats',
  '/live-data/en/shared.json': ['league/patches.json', 'league/vaults.json', 'league/viscera.json', 'league/ninja-icons.json'],
  '/live-data/en/items.ndjson': '',
  '/live-data/en/stats.ndjson': ''
}
globalThis.fetch = (async (url: string) => {
  const body = files[url]
  return body === undefined
    ? new Response('', { status: 404 })
    : new Response(typeof body === 'string' ? body : JSON.stringify(body))
}) as typeof fetch

const { checkLiveDataNow, dataFileUrl, onSharedDataChange, startLiveDataChecks, useDownloadedData } = await import('@/web/woke/app/live-data')
const { useLiveData } = await import('@/assets/data')

beforeEach(() => { state.asked = []; state.version = 7; vi.mocked(useLiveData).mockClear(); delete files['/live-data/en/files.json'] })

describe('live data per game', () => {
  it('PoE 2: its items and tables come from its own download; PoE 1 files stay the app\'s own', async () => {
    state.poe2 = true
    let changed = 0
    const stop = onSharedDataChange(() => { changed++ })
    await useDownloadedData('en')
    stop()
    expect(state.asked).toEqual([{ name: 'live-data-cached', args: { language: 'en', bundled: 5, game: 'poe2' } }])
    expect(dataFileUrl('league/patches.json')).toBe('/live-data/poe2/league/patches.json')
    expect(dataFileUrl('poe2/areas.json')).toBe('/live-data/poe2/poe2/areas.json')
    expect(dataFileUrl('poe2/maps.json')).toBe('/data/poe2/maps.json')
    for (const file of ['league/vaults.json', 'league/viscera.json', 'league/ninja-icons.json', 'tips/uniques.json']) {
      expect(dataFileUrl(file)).toBe(`/data/${file}`)
    }
    // The file the download doesn't have is the app's own PoE 2 one.
    expect(vi.mocked(useLiveData).mock.calls).toEqual([['en', 'new PoE 2 items', 'own PoE 2 stats']])
    // A chart that opened before the download hears about it.
    expect(changed).toBe(1)
  })

  it.each([true, false])('new items alone are told to the lists made from them (PoE 2: %s)', async (poe2) => {
    state.poe2 = poe2
    const dir = poe2 ? 'poe2' : 'en'
    const shared = files[`/live-data/${dir}/shared.json`]
    files[`/live-data/${dir}/shared.json`] = []
    files[`/live-data/${dir}/files.json`] = { items: 'h3' }
    files['/data/en/stats.ndjson'] = ''
    state.version = null
    await useDownloadedData('en')
    let changed = 0
    const stop = onSharedDataChange(() => { changed++ })
    state.version = 7
    try {
      await useDownloadedData('en')
      expect(changed).toBe(1)
    } finally {
      stop()
      files[`/live-data/${dir}/shared.json`] = shared
      files['/live-data/poe2/files.json'] = { items: 'h2' }
    }
  })

  it('PoE 1: the patch list comes with its other shared files and items', async () => {
    state.poe2 = false
    await useDownloadedData('en')
    expect(state.asked).toEqual([{ name: 'live-data-cached', args: { language: 'en', bundled: 5 } }])
    expect(dataFileUrl('league/patches.json')).toBe('/live-data/en/league/patches.json')
    expect(dataFileUrl('league/vaults.json')).toBe('/live-data/en/league/vaults.json')
    expect(useLiveData).toHaveBeenCalledTimes(1)
  })

  it('no download: both games read the app\'s own list', async () => {
    for (const poe2 of [true, false]) {
      state.poe2 = poe2
      state.version = null
      await useDownloadedData('en')
      expect(dataFileUrl('league/patches.json')).toBe('/data/league/patches.json')
    }
  })

  it('PoE 1: a version bump for the patch list alone rebuilds no item data', async () => {
    state.poe2 = false
    files['/live-data/en/files.json'] = {}
    await useDownloadedData('en')
    expect(useLiveData).not.toHaveBeenCalled()
    expect(dataFileUrl('league/patches.json')).toBe('/live-data/en/league/patches.json')
  })

  it('PoE 1: new item data is rebuilt once; a later bump with the same item data rebuilds nothing', async () => {
    state.poe2 = false
    files['/live-data/en/files.json'] = { items: 'h1' }
    files['/data/en/stats.ndjson'] = ''
    await useDownloadedData('en')
    expect(useLiveData).toHaveBeenCalledTimes(1)
    // The periodic check finds version 8, a patch list bump: same items.
    startLiveDataChecks(() => 'en')
    state.version = 8
    checkLiveDataNow()
    await vi.waitFor(() => { expect(state.asked.some(a => a.name === 'live-data-check')).toBe(true) })
    await new Promise(resolve => setTimeout(resolve, 20))
    expect(state.asked.find(a => a.name === 'live-data-check')!.args.bundledFiles).toEqual({ items: 'own-items', stats: 'own-stats' })
    expect(useLiveData).toHaveBeenCalledTimes(1)
  })

  it('PoE 1: a damaged files.json with no item files downloaded still applies the patch list, on the app\'s own item data', async () => {
    state.poe2 = false
    files['/live-data/en/files.json'] = 'not json'
    const saved = { items: files['/live-data/en/items.ndjson'], stats: files['/live-data/en/stats.ndjson'] }
    delete files['/live-data/en/items.ndjson']
    delete files['/live-data/en/stats.ndjson']
    files['/data/en/items.ndjson'] = ''
    files['/data/en/stats.ndjson'] = ''
    try {
      await useDownloadedData('en')
      expect(dataFileUrl('league/patches.json')).toBe('/live-data/en/league/patches.json')
      expect(useLiveData).not.toHaveBeenCalled()
    } finally {
      files['/live-data/en/items.ndjson'] = saved.items
      files['/live-data/en/stats.ndjson'] = saved.stats
    }
  })
})

