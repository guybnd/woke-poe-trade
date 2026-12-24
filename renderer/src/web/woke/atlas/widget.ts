import { shallowRef } from 'vue'
import { DEFAULT_ATLAS_DATA_URL, parseAtlasData } from './tree'
import type { AtlasNode } from './tree'
import type { AtlasTreeModel } from './atlas-tree'
import { perfTimeAsync, whenIdle } from '../shared/perf'

export * from './strategies'

// Atlas tree data (about 1.4 MB), cached in localStorage so the tree draws at
// once. The cache is checked against the download again once it's 6 hours
// old: GGG's export changes several times around a league launch (3.30's
// first preview said 138 points, the second 150, both on one night), and a
// week-old cache kept the wrong one. A download that matches the cache only
// stamps the check time; it isn't read or saved again.
const CACHE_KEY = 'woke-atlas-data'
const CHECKED_KEY = 'woke-atlas-data-checked'
export const CACHE_MAX_AGE_MS = 6 * 60 * 60 * 1000

// A cheap fingerprint of the downloaded text (FNV-1a and the length), to tell
// an unchanged download without parsing it.
export function textSig (text: string): string {
  let h = 0x811c9dc5
  for (let i = 0; i < text.length; i++) {
    h ^= text.charCodeAt(i)
    h = Math.imul(h, 0x01000193)
  }
  return `${text.length}:${(h >>> 0).toString(16)}`
}

// Whether the cache still counts as current: saved or last checked within
// the max age. A stamp from the future (the clock was ahead) doesn't count,
// so the next check stamps a real time instead of downloading every start.
export function cacheFresh (savedAt: number | undefined, checkedAt: number | undefined, now: number): boolean {
  const at = Math.max(...[savedAt ?? 0, checkedAt ?? 0].filter(t => t <= now))
  return at > 0 && now - at < CACHE_MAX_AGE_MS
}

function checkedAt (url: string): number | undefined {
  try {
    const raw = localStorage.getItem(CHECKED_KEY)
    if (!raw) return undefined
    const c = JSON.parse(raw) as { url?: string, at?: number }
    return c.url === url && typeof c.at === 'number' ? c.at : undefined
  } catch {
    return undefined
  }
}
const atlasData = shallowRef<Map<number, AtlasNode> | null>(null)
const atlasDataError = shallowRef('')
// The same data as a tree to draw and edit.
const atlasTree = shallowRef<AtlasTreeModel | null>(null)
// The data loaded but can't be drawn (its format changed): the editor says so.
const atlasTreeError = shallowRef('')
let loadingUrl: string | null = null
// When the shipped tree was put up for a download that failed (0: it isn't
// up). The next time the tree is asked for after a pause, the download is
// tried again: the shipped one may be a league behind.
let spareAt = 0
const SPARE_RETRY_MS = 60_000

// A tree that can't be drawn still leaves the notable list working. Its code
// loads with the data, off the startup path.
async function readTree (json: unknown, url: string): Promise<AtlasTreeModel | null> {
  try {
    const { readAtlasTree } = await import('./atlas-tree')
    atlasTreeError.value = ''
    return readAtlasTree(json, url)
  } catch (err) {
    atlasTreeError.value = `The atlas tree can't be drawn: ${(err as Error).message}`
    return null
  }
}

// `now`: someone waits for it, so it doesn't wait for an idle moment, which can
// be 5 s off. One that was still waiting for that starts too.
let queued: (() => void) | null = null
export function useAtlasData (url: string, now = false) {
  const target = url || DEFAULT_ATLAS_DATA_URL
  const again = loadingUrl === target && spareAt > 0 && Date.now() - spareAt >= SPARE_RETRY_MS
  if (loadingUrl !== target || again) {
    loadingUrl = target
    // Up while the download runs: not asked for twice.
    spareAt = again ? Date.now() : 0
    atlasDataError.value = ''
    const start = queued = () => {
      if (queued !== start) return
      queued = null
      perfTimeAsync('Atlas: load tree data', load(target)).catch(async (err: Error) => {
        if (target === DEFAULT_ATLAS_DATA_URL && await showSpare(target)) return
        if (loadingUrl === target) atlasDataError.value = err.message
      })
    }
    // Off the startup path: reading the cache parses a large JSON.
    if (!now) whenIdle(start)
  }
  if (now) queued?.()
  return { atlasData, atlasDataError, atlasTree, atlasTreeError }
}

// The same, for a key press that waits for the tree. With nothing cached the
// tree the app ships is up first: the download is 1.4 MB, and the first press
// waited for all of it. The download still replaces it once it's in.
export function atlasDataNow (url: string) {
  const target = url || DEFAULT_ATLAS_DATA_URL
  const state = useAtlasData(url, true)
  if (!atlasTree.value && target === DEFAULT_ATLAS_DATA_URL && !isCached(target)) showSpare(target, true).catch(() => {})
  return state
}

// Without parsing it: load() saves the address first.
function isCached (url: string): boolean {
  try {
    return localStorage.getItem(CACHE_KEY)?.startsWith(`{"url":${JSON.stringify(url)},`) ?? false
  } catch {
    return false
  }
}

// Nothing cached and the download failed: the tree the app ships. Not saved as
// the cache, so the next start downloads again. Only for GGG's own address: a
// mistyped one in the settings still says it failed.
// `early`: the download is still running, and wins if it's in first.
async function showSpare (target: string, early = false): Promise<boolean> {
  // Up already, and the download failed again: it stays.
  if (spareAt && loadingUrl === target) { spareAt = Date.now(); return true }
  try {
    const { nodes, tree } = await (await import('./atlas-tree')).loadSpareTree()
    if (loadingUrl !== target || (early && atlasTree.value)) return true
    atlasData.value = nodes
    atlasTree.value = tree
    spareAt = Date.now()
    return true
  } catch {
    return false
  }
}

// The loaded data, without starting a load.
export function atlasDataState () {
  return { atlasData, atlasDataError, atlasTree, atlasTreeError }
}

// Try again after a failure (the download, or a tree that couldn't be drawn):
// load the same URL again, downloading even when the cache is fresh, since a
// cached copy is what may have failed to draw.
let forceDownload = false
export function retryAtlasData (url: string, now = false) {
  loadingUrl = null
  spareAt = 0
  forceDownload = true
  atlasTreeError.value = ''
  return useAtlasData(url, now)
}

async function load (url: string) {
  const force = forceDownload
  forceDownload = false
  // The cache is on screen: a failed check keeps it, without an error.
  let shown = false
  let cachedSig: string | undefined
  try {
    const cached = localStorage.getItem(CACHE_KEY)
    if (cached) {
      const { url: cachedUrl, json, at, sig } = JSON.parse(cached) as { url: string, json: unknown, at?: number, sig?: string }
      if (cachedUrl === url && loadingUrl === url) {
        atlasData.value = parseAtlasData(json)
        const tree = await readTree(json, url)
        if (loadingUrl !== url) return
        atlasTree.value = tree
        shown = true
        cachedSig = sig
        if (!force && cacheFresh(at, checkedAt(url), Date.now())) return
      }
    }
  } catch {}

  let text: string
  try {
    const res = await fetch(url)
    if (!res.ok) throw new Error(`Atlas data download failed (${res.status})`)
    text = await res.text()
  } catch (err) {
    if (shown && loadingUrl === url) return
    throw err
  }
  // The data URL changed while this one downloaded: keep the newer data.
  if (loadingUrl !== url) return
  const sig = textSig(text)
  if (shown && sig === cachedSig) {
    try {
      localStorage.setItem(CHECKED_KEY, JSON.stringify({ url, at: Date.now() }))
    } catch {}
    return
  }
  let json: unknown
  let parsed: Map<number, AtlasNode>
  let tree: AtlasTreeModel | null
  try {
    json = JSON.parse(text)
    parsed = parseAtlasData(json)
    tree = await readTree(json, url)
  } catch (err) {
    if (shown && loadingUrl === url) return
    throw err
  }
  if (loadingUrl !== url) return
  // A download that can't be drawn (a changed format, a cut-off file) never
  // replaces a cached or shipped tree that can; it isn't saved either.
  if ((shown || spareAt) && !tree && atlasTree.value) {
    atlasTreeError.value = ''
    return
  }
  atlasData.value = parsed
  atlasTree.value = tree
  spareAt = 0
  try {
    localStorage.setItem(CACHE_KEY, JSON.stringify({ url, json, at: Date.now(), sig }))
    localStorage.removeItem(CHECKED_KEY)
  } catch {}
}
