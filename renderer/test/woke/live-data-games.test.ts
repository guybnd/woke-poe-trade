// Which downloaded files each game reads (app/live-data.ts). PoE 2 runs on its
// own item data, so from the live data it takes only the files both games use
// (the patch list), from main's 'all-games' folder: never PoE 1's items,
// stats, vaults, viscera or ninja icons, even when a PoE 1 download is there.
import { beforeEach, describe, expect, it, vi } from 'vitest'

const state = vi.hoisted(() => ({ poe2: false, asked: [] as Array<{ name: string, args: any }>, version: 7 as number | null }))

vi.mock('@/web/background/IPC', () => ({ MainProcess: { isElectron: true } }))
vi.mock('@/assets/data', () => ({ isPoe2Data: () => state.poe2, useLiveData: vi.fn() }))
vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async (name: string, args: any) => { state.asked.push({ name, args }); return state.version }
}))

const files: Record<string, unknown> = {
  '/data/data-version.json': { version: 5, shared: {} },
  '/live-data/all-games/shared.json': ['league/patches.json'],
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

const { dataFileUrl, onSharedDataChange, useDownloadedData } = await import('@/web/woke/app/live-data')
const { useLiveData } = await import('@/assets/data')

beforeEach(() => { state.asked = []; state.version = 7; vi.mocked(useLiveData).mockClear() })

describe('live data per game', () => {
  it('PoE 2: only the patch list comes from the download; items, stats and PoE 1 league files stay the app\'s own', async () => {
    state.poe2 = true
    let changed = 0
    const stop = onSharedDataChange(() => { changed++ })
    await useDownloadedData('en')
    stop()
    expect(state.asked).toEqual([{ name: 'live-data-cached', args: { language: 'en', bundled: 5, game: 'poe2' } }])
    expect(dataFileUrl('league/patches.json')).toBe('/live-data/all-games/league/patches.json')
    for (const file of ['league/vaults.json', 'league/viscera.json', 'league/ninja-icons.json', 'tips/uniques.json']) {
      expect(dataFileUrl(file)).toBe(`/data/${file}`)
    }
    expect(useLiveData).not.toHaveBeenCalled()
    // A chart that opened before the download hears about it.
    expect(changed).toBe(1)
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
})
