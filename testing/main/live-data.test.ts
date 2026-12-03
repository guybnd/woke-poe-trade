// main/src/woke/live-data.ts: only verified, newer data ever lands on disk.
import { describe, it, expect, beforeEach } from 'vitest'
import { createHash } from 'crypto'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { BOTH_GAMES_DIR, BOTH_GAMES_FILES, SHARED_FILES, cachedLiveData, checkLiveData, liveDataRoot } from '../../main/src/woke/live-data'

const sha = (text: string) => createHash('sha256').update(text).digest('hex')
const ITEMS = '{"name":"New"}\n'
const STATS = '{"ref":"new"}\n'

function site (over: { version?: number, format?: number, items?: string, itemsHash?: string, status?: number } = {}) {
  const manifest = {
    format: over.format ?? 1,
    version: over.version ?? 5,
    files: { en: { items: over.itemsHash ?? sha(ITEMS), stats: sha(STATS) } }
  }
  const asked: string[] = []
  const fetcher = async (url: string) => {
    asked.push(url)
    const body = url.endsWith('data-version.json') ? JSON.stringify(manifest)
      : url.endsWith('items.ndjson') ? (over.items ?? ITEMS)
        : STATS
    return { ok: (over.status ?? 200) === 200, status: over.status ?? 200, text: async () => body }
  }
  return { fetcher, asked }
}

const onDisk = (name: string) => fs.readFileSync(path.join(liveDataRoot(), 'en', name), 'utf8')
const hasData = () => fs.existsSync(path.join(liveDataRoot(), 'en'))

beforeEach(() => {
  process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-live-'))
})

describe('checkLiveData', () => {
  it('downloads newer data, and later runs find it', async () => {
    const { fetcher, asked } = site()
    expect(await checkLiveData({ language: 'en', bundled: 3 }, fetcher)).toBe(5)
    expect(onDisk('items.ndjson')).toBe(ITEMS)
    expect(onDisk('stats.ndjson')).toBe(STATS)
    expect(asked.every(u => u.startsWith('https://raw.githubusercontent.com/guybnd/woke-poe-trade/master/'))).toBe(true)
    expect(await cachedLiveData({ language: 'en', bundled: 3 })).toBe(5)
  })

  it('downloads nothing when the app\'s data is as new', async () => {
    const { fetcher, asked } = site({ version: 3 })
    expect(await checkLiveData({ language: 'en', bundled: 3 }, fetcher)).toBeNull()
    expect(asked).toHaveLength(1)
    expect(hasData()).toBe(false)
  })

  it('doesn\'t download the same version twice', async () => {
    await checkLiveData({ language: 'en', bundled: 3 }, site().fetcher)
    const again = site()
    expect(await checkLiveData({ language: 'en', bundled: 3 }, again.fetcher)).toBe(5)
    expect(again.asked).toHaveLength(1)
  })

  it('refuses a file that doesn\'t match its hash, and keeps what it had', async () => {
    await checkLiveData({ language: 'en', bundled: 3 }, site().fetcher)
    await expect(checkLiveData({ language: 'en', bundled: 3 }, site({ version: 6, items: 'tampered\n', itemsHash: sha('{"name":"Other"}\n') }).fetcher)).rejects.toThrow('hash')
    expect(onDisk('items.ndjson')).toBe(ITEMS)
    expect(await cachedLiveData({ language: 'en', bundled: 3 })).toBe(5)
  })

  it('leaves a format this app doesn\'t know for the next release', async () => {
    const { fetcher, asked } = site({ format: 2 })
    expect(await checkLiveData({ language: 'en', bundled: 3 }, fetcher)).toBeNull()
    expect(asked).toHaveLength(1)
  })

  it('refuses a version file it can\'t use', async () => {
    const asked: string[] = []
    const bad = (body: string) => async (url: string) => {
      asked.push(url)
      return { ok: true, status: 200, text: async () => body }
    }
    await expect(checkLiveData({ language: 'en', bundled: 3 }, bad('{"format":1,"version":"9","files":{"en":{"items":"a","stats":"b"}}}'))).rejects.toThrow('not usable')
    await expect(checkLiveData({ language: 'en', bundled: 3 }, bad('null'))).rejects.toThrow('not usable')
    await expect(checkLiveData({ language: 'ko', bundled: 3 }, bad('{"format":1,"version":9,"files":{"en":{"items":"a","stats":"b"}}}'))).rejects.toThrow('not usable')
    expect(asked).toHaveLength(3)
  })

  it('a check for one language doesn\'t answer for another', async () => {
    const hold = new Promise<void>(() => {})
    const stuck = async () => { await hold; throw new Error('never') }
    void checkLiveData({ language: 'ru', bundled: 3 }, stuck)
    expect(await checkLiveData({ language: 'en', bundled: 3 }, site().fetcher)).toBe(5)
  })

  it('a new version replaces the old set whole, leaving nothing behind', async () => {
    await checkLiveData({ language: 'en', bundled: 3 }, site().fetcher)
    expect(await checkLiveData({ language: 'en', bundled: 3 }, site({ version: 6 }).fetcher)).toBe(6)
    expect(fs.readdirSync(liveDataRoot())).toEqual(['en'])
    expect(await cachedLiveData({ language: 'en', bundled: 3 })).toBe(6)
  })

  it('reports a failed download without touching anything', async () => {
    await expect(checkLiveData({ language: 'en', bundled: 3 }, site({ status: 500 }).fetcher)).rejects.toThrow('500')
    expect(hasData()).toBe(false)
  })

  it.each([['../evil'], ['de'], [undefined]])('refuses the language %j', async (language) => {
    expect(() => checkLiveData({ language, bundled: 3 }, site().fetcher)).toThrow('Unknown language')
    await expect(cachedLiveData({ language, bundled: 3 })).rejects.toThrow('Unknown language')
  })
})

describe('cachedLiveData', () => {
  it('drops a download once an app update brings data as new', async () => {
    await checkLiveData({ language: 'en', bundled: 3 }, site().fetcher)
    expect(await cachedLiveData({ language: 'en', bundled: 5 })).toBeNull()
    expect(hasData()).toBe(false)
  })

  it('has nothing to offer on a fresh install', async () => {
    expect(await cachedLiveData({ language: 'en', bundled: 3 })).toBeNull()
  })
})

describe('tooltips and the passive tree', () => {
  const TIPS = '{"Mirror":"new"}'
  const TREE = '{"nodes":[]}'
  function sharedSite (over: { tree?: string, version?: number } = {}) {
    const manifest = {
      format: 1,
      version: over.version ?? 5,
      files: { en: { items: sha(ITEMS), stats: sha(STATS) } },
      shared: { 'tips/uniques.json': sha(TIPS), 'tree/passive-tree.json': sha(TREE), '../evil.json': sha('x') }
    }
    const asked: string[] = []
    const fetcher = async (url: string) => {
      asked.push(url)
      const body = url.endsWith('data-version.json') ? JSON.stringify(manifest)
        : url.endsWith('items.ndjson') ? ITEMS
          : url.endsWith('stats.ndjson') ? STATS
            : url.endsWith('uniques.json') ? TIPS
              : url.endsWith('passive-tree.json') ? (over.tree ?? TREE)
                : 'x'
      return { ok: true, status: 200, text: async () => body }
    }
    return { fetcher, asked }
  }

  it('downloads only those that differ from the app\'s own, and lists them', async () => {
    const { fetcher, asked } = sharedSite()
    expect(await checkLiveData({ language: 'en', bundled: 3, bundledShared: { 'tree/passive-tree.json': sha(TREE) } }, fetcher)).toBe(5)
    expect(onDisk('tips/uniques.json')).toBe(TIPS)
    expect(fs.existsSync(path.join(liveDataRoot(), 'en', 'tree'))).toBe(false)
    expect(JSON.parse(onDisk('shared.json'))).toEqual(['tips/uniques.json'])
    // A name outside the fixed list is never fetched.
    expect(asked.some(u => u.includes('evil'))).toBe(false)
  })

  it('reuses the last download\'s copy for the next version', async () => {
    await checkLiveData({ language: 'en', bundled: 3 }, sharedSite().fetcher)
    const next = sharedSite({ version: 6 })
    expect(await checkLiveData({ language: 'en', bundled: 3 }, next.fetcher)).toBe(6)
    expect(next.asked.some(u => u.endsWith('.json') && !u.endsWith('data-version.json'))).toBe(false)
    expect(onDisk('tree/passive-tree.json')).toBe(TREE)
  })

  it('refuses a tree that doesn\'t match its hash, and keeps what it had', async () => {
    await checkLiveData({ language: 'en', bundled: 3 }, site().fetcher)
    await expect(checkLiveData({ language: 'en', bundled: 3 }, sharedSite({ version: 6, tree: 'tampered' }).fetcher)).rejects.toThrow('hash')
    expect(await cachedLiveData({ language: 'en', bundled: 3 })).toBe(5)
  })
})

// PoE 2 runs on its own item data (WOKEPOET-731): it takes only the files both
// games use (the patch list), never PoE 1's items, stats or league files.
describe('PoE 2: only the files both games use', () => {
  const PATCHES = '{"poe1":[],"poe2":[{"v":"0.5.8","at":"2026-12-04T18:00:00Z"}]}'
  const VAULTS = '{"vaults":[]}'
  function bothSite (over: { version?: number, patches?: string } = {}) {
    const manifest = {
      format: 1,
      version: over.version ?? 5,
      files: { en: { items: sha(ITEMS), stats: sha(STATS) } },
      shared: { 'league/patches.json': sha(PATCHES), 'league/vaults.json': sha(VAULTS), 'tips/uniques.json': sha('{}') }
    }
    const asked: string[] = []
    const fetcher = async (url: string) => {
      asked.push(url)
      const body = url.endsWith('data-version.json') ? JSON.stringify(manifest)
        : url.endsWith('patches.json') ? (over.patches ?? PATCHES)
          : url.endsWith('vaults.json') ? VAULTS
            : url.endsWith('items.ndjson') ? ITEMS : url.endsWith('stats.ndjson') ? STATS : '{}'
      return { ok: true, status: 200, text: async () => body }
    }
    return { fetcher, asked }
  }
  const both = (name: string) => fs.readFileSync(path.join(liveDataRoot(), BOTH_GAMES_DIR, name), 'utf8')

  it('the patch list is shared, and the only file PoE 2 takes', () => {
    expect(SHARED_FILES).toContain('league/patches.json')
    expect(BOTH_GAMES_FILES).toEqual(['league/patches.json'])
  })

  it('downloads the patch list alone into its own folder, and later runs find it', async () => {
    const { fetcher, asked } = bothSite()
    expect(await checkLiveData({ language: 'en', bundled: 3, game: 'poe2' }, fetcher)).toBe(5)
    expect(both('league/patches.json')).toBe(PATCHES)
    expect(JSON.parse(both('shared.json'))).toEqual(['league/patches.json'])
    expect(asked.filter(u => !u.endsWith('data-version.json')).map(u => u.split('/data/')[1])).toEqual(['league/patches.json'])
    // PoE 1's own download is untouched: no items, stats, vaults.
    expect(fs.readdirSync(liveDataRoot())).toEqual([BOTH_GAMES_DIR])
    expect(await cachedLiveData({ language: 'en', bundled: 3, game: 'poe2' })).toBe(5)
    expect(await cachedLiveData({ language: 'en', bundled: 3 })).toBeNull()
  })

  it('a PoE 1 app takes the patch list with its other shared files', async () => {
    expect(await checkLiveData({ language: 'en', bundled: 3 }, bothSite().fetcher)).toBe(5)
    expect(JSON.parse(onDisk('shared.json')).sort()).toEqual(['league/patches.json', 'league/vaults.json', 'tips/uniques.json'])
  })

  it('nothing when the app\'s list is the same; a tampered list is refused', async () => {
    const same = bothSite()
    expect(await checkLiveData({ language: 'en', bundled: 3, game: 'poe2', bundledShared: { 'league/patches.json': sha(PATCHES) } }, same.fetcher)).toBe(5)
    expect(JSON.parse(both('shared.json'))).toEqual([])
    await expect(checkLiveData({ language: 'en', bundled: 3, game: 'poe2' }, bothSite({ version: 6, patches: 'tampered' }).fetcher)).rejects.toThrow('hash')
    expect(await cachedLiveData({ language: 'en', bundled: 3, game: 'poe2' })).toBe(5)
  })

  it('an app update with data as new drops the download', async () => {
    await checkLiveData({ language: 'en', bundled: 3, game: 'poe2' }, bothSite().fetcher)
    expect(await cachedLiveData({ language: 'en', bundled: 5, game: 'poe2' })).toBeNull()
    expect(fs.existsSync(path.join(liveDataRoot(), BOTH_GAMES_DIR))).toBe(false)
  })
})

// A data version bump for the patch list (or a tooltip) alone: the item data
// is the app's own, so none is downloaded and the page rebuilds nothing.
describe("items and stats the same as the app's own", () => {
  const PATCHES = '{"poe1":[{"v":"3.30.0f","at":"2026-12-04T18:00:00Z"}],"poe2":[]}'
  function patchSite (over: { version?: number, items?: string } = {}) {
    const items = over.items ?? ITEMS
    const manifest = {
      format: 1,
      version: over.version ?? 5,
      files: { en: { items: sha(items), stats: sha(STATS) } },
      shared: { 'league/patches.json': sha(PATCHES) }
    }
    const asked: string[] = []
    const fetcher = async (url: string) => {
      asked.push(url)
      const body = url.endsWith('data-version.json') ? JSON.stringify(manifest)
        : url.endsWith('patches.json') ? PATCHES
          : url.endsWith('items.ndjson') ? items : STATS
      return { ok: true, status: 200, text: async () => body }
    }
    return { fetcher, asked }
  }
  const own = { items: sha(ITEMS), stats: sha(STATS) }

  it('a bump that only changes patches.json downloads no items or stats', async () => {
    const { fetcher, asked } = patchSite()
    expect(await checkLiveData({ language: 'en', bundled: 3, bundledFiles: own }, fetcher)).toBe(5)
    expect(asked.some(u => u.endsWith('.ndjson'))).toBe(false)
    expect(hasData()).toBe(true)
    expect(fs.existsSync(path.join(liveDataRoot(), 'en', 'items.ndjson'))).toBe(false)
    expect(JSON.parse(onDisk('files.json'))).toEqual({})
    expect(onDisk('league/patches.json')).toBe(PATCHES)
  })

  it("only the file that differs, and the last download's copy reused for the next version", async () => {
    const NEWER = '{"name":"Newer"}\n'
    const first = patchSite({ items: NEWER })
    await checkLiveData({ language: 'en', bundled: 3, bundledFiles: own }, first.fetcher)
    expect(first.asked.filter(u => u.endsWith('.ndjson'))).toEqual([expect.stringContaining('/en/items.ndjson')])
    expect(JSON.parse(onDisk('files.json'))).toEqual({ items: sha(NEWER) })
    const next = patchSite({ version: 6, items: NEWER })
    expect(await checkLiveData({ language: 'en', bundled: 3, bundledFiles: own }, next.fetcher)).toBe(6)
    expect(next.asked.some(u => u.endsWith('.ndjson'))).toBe(false)
    expect(onDisk('items.ndjson')).toBe(NEWER)
  })

  it("an app that doesn't say its own hashes still gets both, as before", async () => {
    const { fetcher, asked } = patchSite()
    await checkLiveData({ language: 'en', bundled: 3 }, fetcher)
    expect(asked.filter(u => u.endsWith('.ndjson'))).toHaveLength(2)
    expect(Object.keys(JSON.parse(onDisk('files.json'))).sort()).toEqual(['items', 'stats'])
  })
})
