// The atlas tree data cache: drawn at once, checked again after 6 hours, so a
// changed export (3.30's preview went from 138 to 150 points) shows up.
import fs from 'fs'
import path from 'path'
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { DEFAULT_ATLAS_DATA_URL } from '@/web/woke/atlas/tree'

let idleIn = 0
vi.mock('@/web/woke/shared/perf', () => ({
  perfTimeAsync: async <T>(_name: string, p: Promise<T>) => await p,
  whenIdle: (fn: () => void) => { setTimeout(fn, idleIn) }
}))

const URL_A = 'https://example.test/atlas/data.json'
const atlas = (points: number) => ({
  nodes: { root: { out: ['1'] }, 1: { skill: 1, name: 'Start', group: 1, orbit: 0, orbitIndex: 0, out: ['2'] }, 2: { skill: 2, name: 'Small', group: 1, orbit: 1, orbitIndex: 0, stats: ['1% more'] } },
  groups: { 1: { x: 0, y: 0 } },
  points: { totalPoints: points }
})
const HOUR = 60 * 60 * 1000

async function loadWidget () {
  vi.resetModules()
  return await import('@/web/woke/atlas/widget')
}

function respond (body: string) {
  const calls: string[] = []
  vi.stubGlobal('fetch', async (u: string) => { calls.push(u); return new Response(body, { status: 200 }) })
  return calls
}

async function settle (check: () => boolean) {
  for (let i = 0; i < 100 && !check(); i++) await new Promise(resolve => setTimeout(resolve, 10))
}

describe('atlas data cache', () => {
  beforeEach(() => { localStorage.clear() })
  afterEach(() => { vi.unstubAllGlobals() })

  it('replaces a cache older than 6 hours with the changed export', async () => {
    localStorage.setItem('woke-atlas-data', JSON.stringify({ url: URL_A, json: atlas(138), at: Date.now() - 2 * 24 * HOUR }))
    const calls = respond(JSON.stringify(atlas(150)))
    const w = await loadWidget()
    const { atlasTree } = w.useAtlasData(URL_A)
    await settle(() => atlasTree.value?.points === 150)
    expect(atlasTree.value?.points).toBe(150)
    expect(calls).toEqual([URL_A])
    const saved = JSON.parse(localStorage.getItem('woke-atlas-data')!) as { json: { points: { totalPoints: number } }, sig: string }
    expect(saved.json.points.totalPoints).toBe(150)
    expect(saved.sig).toBe(w.textSig(JSON.stringify(atlas(150))))
  })

  it('keeps a fresh cache without downloading', async () => {
    localStorage.setItem('woke-atlas-data', JSON.stringify({ url: URL_A, json: atlas(150), at: Date.now() - HOUR }))
    const calls = respond('never read')
    const w = await loadWidget()
    const { atlasTree } = w.useAtlasData(URL_A)
    await settle(() => atlasTree.value != null)
    await new Promise(resolve => setTimeout(resolve, 100))
    expect(atlasTree.value?.points).toBe(150)
    expect(calls).toEqual([])
  })

  it("a key press doesn't wait for an idle moment, not even one already waited for", async () => {
    localStorage.setItem('woke-atlas-data', JSON.stringify({ url: URL_A, json: atlas(150), at: Date.now() - HOUR }))
    idleIn = 300
    try {
      const w = await loadWidget()
      const { atlasTree } = w.useAtlasData(URL_A)
      await new Promise(resolve => setTimeout(resolve, 50))
      expect(atlasTree.value).toBeNull()
      w.atlasDataNow(URL_A)
      await new Promise(resolve => setTimeout(resolve, 100))
      const tree = atlasTree.value
      expect(tree?.points).toBe(150)
      // The idle moment comes: not read a second time.
      await new Promise(resolve => setTimeout(resolve, 300))
      expect(atlasTree.value).toBe(tree)
    } finally { idleIn = 0 }
  })

  it('an unchanged download only stamps the check time', async () => {
    const body = JSON.stringify(atlas(150))
    const old = Date.now() - 7 * HOUR
    const w0 = await loadWidget()
    localStorage.setItem('woke-atlas-data', JSON.stringify({ url: URL_A, json: atlas(150), at: old, sig: w0.textSig(body) }))
    const calls = respond(body)
    const w = await loadWidget()
    w.useAtlasData(URL_A)
    await settle(() => localStorage.getItem('woke-atlas-data-checked') != null)
    expect(calls).toEqual([URL_A])
    expect((JSON.parse(localStorage.getItem('woke-atlas-data')!) as { at: number }).at).toBe(old)
    const checked = JSON.parse(localStorage.getItem('woke-atlas-data-checked')!) as { url: string, at: number }
    expect(checked.url).toBe(URL_A)
    expect(w.cacheFresh(old, checked.at, Date.now())).toBe(true)
  })

  it('a failed check keeps the cached tree without an error', async () => {
    localStorage.setItem('woke-atlas-data', JSON.stringify({ url: URL_A, json: atlas(138), at: Date.now() - 2 * 24 * HOUR }))
    vi.stubGlobal('fetch', async () => { throw new TypeError('Failed to fetch') })
    const w = await loadWidget()
    const { atlasTree, atlasDataError } = w.useAtlasData(URL_A)
    await settle(() => atlasTree.value != null)
    await new Promise(resolve => setTimeout(resolve, 100))
    expect(atlasTree.value?.points).toBe(138)
    expect(atlasDataError.value).toBe('')
  })

  it('counts a cache as fresh only within 6 hours of its last save or check', async () => {
    const { cacheFresh } = await loadWidget()
    const now = 1_000_000_000_000
    expect(cacheFresh(now - HOUR, undefined, now)).toBe(true)
    expect(cacheFresh(now - 7 * HOUR, undefined, now)).toBe(false)
    expect(cacheFresh(now - 7 * 24 * HOUR, now - HOUR, now)).toBe(true)
    expect(cacheFresh(undefined, undefined, now)).toBe(false)
    expect(cacheFresh(now + HOUR, undefined, now)).toBe(false)
    expect(cacheFresh(now + HOUR, now - HOUR, now)).toBe(true)
  })

  for (const [name, reply] of [
    ['an error status', () => new Response('', { status: 503 })],
    ["a page that isn't JSON", () => new Response('<html>sign in</html>', { status: 200 })],
    ["an export in a format it can't read", () => new Response(JSON.stringify({ nodes: {} }), { status: 200 })]
  ] as Array<[string, () => Response]>) {
    it(`keeps the cached tree and its cache over ${name}`, async () => {
      const at = Date.now() - 2 * 24 * HOUR
      localStorage.setItem('woke-atlas-data', JSON.stringify({ url: URL_A, json: atlas(138), at }))
      let calls = 0
      vi.stubGlobal('fetch', async () => { calls++; return reply() })
      const w = await loadWidget()
      const { atlasTree, atlasDataError, atlasTreeError } = w.useAtlasData(URL_A)
      await settle(() => calls > 0)
      await new Promise(resolve => setTimeout(resolve, 100))
      expect(atlasTree.value?.points).toBe(138)
      expect(atlasDataError.value).toBe('')
      expect(atlasTreeError.value).toBe('')
      expect((JSON.parse(localStorage.getItem('woke-atlas-data')!) as { at: number }).at).toBe(at)
    })
  }

  describe('with GGG\'s own address', () => {
    const SPARE = '/spare-tree/data.json'
    const spareFile = () => fs.readFileSync(path.join(__dirname, '../../public/spare-tree/data.json'), 'utf8')
    // Everything but the app's own files fails, like a repository that's gone.
    function gone () {
      const calls: string[] = []
      vi.stubGlobal('fetch', async (u: string) => {
        calls.push(u)
        return u === SPARE ? new Response(spareFile()) : new Response('', { status: 404 })
      })
      return calls
    }

    it('the next look at the tree after a pause downloads it again', async () => {
      let calls = gone()
      const w = await loadWidget()
      const { atlasTree, atlasTreeError } = w.useAtlasData('')
      await settle(() => atlasTree.value != null)
      const spare = atlasTree.value
      // Right away it isn't asked for again.
      w.useAtlasData('')
      await new Promise(resolve => setTimeout(resolve, 50))
      expect(calls).toHaveLength(2)
      const now = Date.now()
      const clock = vi.spyOn(Date, 'now')
      const later = async (minutes: number) => {
        clock.mockReturnValue(now + minutes * 60_000)
        const had = calls.length
        w.useAtlasData('')
        await settle(() => calls.length > had)
        await new Promise(resolve => setTimeout(resolve, 50))
      }
      // Still offline: the same tree stays up.
      await later(2)
      expect(calls).toEqual([DEFAULT_ATLAS_DATA_URL, SPARE, DEFAULT_ATLAS_DATA_URL])
      expect(atlasTree.value).toBe(spare)
      // One that can't be drawn doesn't take it down either.
      calls = respond(JSON.stringify({ nodes: { 1: { name: 'x' } } }))
      await later(4)
      expect(atlasTree.value).toBe(spare)
      expect(atlasTreeError.value).toBe('')
      calls = respond(JSON.stringify(atlas(151)))
      await later(6)
      expect(atlasTree.value?.points).toBe(151)
      expect(localStorage.getItem('woke-atlas-data')).not.toBeNull()
      clock.mockRestore()
    })

    it('a first download that fails shows the tree the app ships, and saves nothing', async () => {
      const calls = gone()
      const w = await loadWidget()
      const { atlasTree, atlasData, atlasDataError } = w.useAtlasData('')
      await settle(() => atlasTree.value != null)
      expect(calls).toEqual([DEFAULT_ATLAS_DATA_URL, SPARE])
      expect(atlasDataError.value).toBe('')
      expect(atlasTree.value?.points).toBe(150)
      expect(atlasTree.value?.mechanics).toContain('Breach')
      expect(atlasData.value!.size).toBeGreaterThan(500)
      // Its art is the app's own too.
      const urls = Object.values(atlasTree.value!.art.sprites).map(s => s.url)
      expect(urls.length).toBe(12)
      for (const u of urls) expect(fs.existsSync(path.join(__dirname, '../../public', u))).toBe(true)
      expect(localStorage.getItem('woke-atlas-data')).toBeNull()
    })

    it('a key press with nothing cached gets the shipped tree while the download runs, then the download', async () => {
      let arrive!: (r: Response) => void
      const calls: string[] = []
      vi.stubGlobal('fetch', async (u: string) => {
        calls.push(u)
        return u === SPARE ? new Response(spareFile()) : await new Promise<Response>(resolve => { arrive = resolve })
      })
      const w = await loadWidget()
      const { atlasTree } = w.atlasDataNow('')
      await settle(() => atlasTree.value != null)
      expect(calls.sort()).toEqual([SPARE, DEFAULT_ATLAS_DATA_URL].sort())
      expect(atlasTree.value?.points).toBe(150)
      expect(atlasTree.value!.nodes.size).toBeGreaterThan(500)
      expect(localStorage.getItem('woke-atlas-data')).toBeNull()
      arrive(new Response(JSON.stringify(atlas(151))))
      await settle(() => atlasTree.value?.points === 151)
      expect(atlasTree.value?.points).toBe(151)
      expect(localStorage.getItem('woke-atlas-data')).not.toBeNull()
    })

    it('a shipped tree that comes in after the download leaves the download up', async () => {
      let arrive!: (r: Response) => void
      vi.stubGlobal('fetch', async (u: string) => u === SPARE
        ? await new Promise<Response>(resolve => { arrive = resolve })
        : new Response(JSON.stringify(atlas(151))))
      const w = await loadWidget()
      const { atlasTree } = w.atlasDataNow('')
      await settle(() => atlasTree.value != null && arrive != null)
      arrive(new Response(spareFile()))
      await new Promise(resolve => setTimeout(resolve, 100))
      expect(atlasTree.value?.points).toBe(151)
    })

    it('a key press with a cached tree, or an address of your own, never asks for the shipped one', async () => {
      localStorage.setItem('woke-atlas-data', JSON.stringify({ url: DEFAULT_ATLAS_DATA_URL, json: atlas(138), at: Date.now() - HOUR }))
      const calls = respond('never read')
      const w = await loadWidget()
      const { atlasTree } = w.atlasDataNow('')
      await settle(() => atlasTree.value != null)
      expect(atlasTree.value?.points).toBe(138)
      expect(calls).toEqual([])
      const own = respond(JSON.stringify(atlas(140)))
      const fresh = await loadWidget()
      const mine = fresh.atlasDataNow(URL_A)
      await settle(() => mine.atlasTree.value != null)
      expect(own).toEqual([URL_A])
    })

    it('a download that works never touches the spare', async () => {
      const calls = respond(JSON.stringify(atlas(150)))
      const w = await loadWidget()
      const { atlasTree } = w.useAtlasData('')
      await settle(() => atlasTree.value != null)
      expect(calls).toEqual([DEFAULT_ATLAS_DATA_URL])
      expect(atlasTree.value!.nodes.size).toBe(2)
    })

    it('a cached tree is kept over the spare', async () => {
      localStorage.setItem('woke-atlas-data', JSON.stringify({ url: DEFAULT_ATLAS_DATA_URL, json: atlas(138), at: Date.now() - 2 * 24 * HOUR }))
      const calls = gone()
      const w = await loadWidget()
      const { atlasTree } = w.useAtlasData('')
      await settle(() => calls.length > 0)
      await new Promise(resolve => setTimeout(resolve, 100))
      expect(calls).toEqual([DEFAULT_ATLAS_DATA_URL])
      expect(atlasTree.value?.points).toBe(138)
    })

    it('an address of your own that fails still says so', async () => {
      const calls = gone()
      const w = await loadWidget()
      const { atlasTree, atlasDataError } = w.useAtlasData(URL_A)
      await settle(() => atlasDataError.value !== '')
      expect(calls).toEqual([URL_A])
      expect(atlasTree.value).toBeNull()
    })
  })

  // Pick atlstates A: Try again in the tree window re-runs the load.
  it('Try again after a failed download loads the tree', async () => {
    vi.stubGlobal('fetch', async () => { throw new TypeError('Failed to fetch') })
    const w = await loadWidget()
    const { atlasTree, atlasDataError } = w.useAtlasData(URL_A)
    await settle(() => atlasDataError.value !== '')
    expect(atlasDataError.value).toBe('Failed to fetch')
    expect(atlasTree.value).toBeNull()
    const calls = respond(JSON.stringify(atlas(150)))
    w.retryAtlasData(URL_A)
    expect(atlasDataError.value).toBe('')
    await settle(() => atlasTree.value != null)
    expect(atlasTree.value?.points).toBe(150)
    expect(calls).toEqual([URL_A])
  })

  it('Try again downloads even over a fresh cache that cannot be drawn', async () => {
    // Readable as notables, but no groups: the tree can't be drawn.
    localStorage.setItem('woke-atlas-data', JSON.stringify({ url: URL_A, json: { nodes: { 1: { skill: 1, name: 'Start' } } }, at: Date.now() - HOUR }))
    const none = respond('never read')
    const w = await loadWidget()
    const { atlasTree, atlasTreeError } = w.useAtlasData(URL_A)
    await settle(() => atlasTreeError.value !== '')
    await new Promise(resolve => setTimeout(resolve, 50))
    expect(atlasTreeError.value).toMatch(/can't be drawn/)
    expect(none).toEqual([])
    const calls = respond(JSON.stringify(atlas(150)))
    w.retryAtlasData(URL_A)
    await settle(() => atlasTree.value != null)
    expect(calls).toEqual([URL_A])
    expect(atlasTree.value?.points).toBe(150)
    expect(atlasTreeError.value).toBe('')
  })
})
