// Newer item and stat data, without a release or a restart. Main downloads it
// and checks its hashes; here it goes through the same checks as bundled data,
// and is only used if it passes. Anything going wrong leaves the data as it was.
import { MainProcess } from '@/web/background/IPC'
import { isPoe2Data, useLiveData } from '@/assets/data'
import { hostRequest } from '../shared/host'

const CHECK_EVERY_MS = 6 * 60 * 60 * 1000
// A league's first two weeks bring a data update every day or two.
const LEAGUE_START_CHECK_MS = 30 * 60 * 1000
const LEAGUE_START_DAYS = 14
const FIRST_CHECK_AFTER_MS = 60 * 1000

export function checkDelay (leagueStartedAt: number | null, now = Date.now()): number {
  if (leagueStartedAt == null || leagueStartedAt > now) return CHECK_EVERY_MS
  return (now - leagueStartedAt) < LEAGUE_START_DAYS * 24 * 3600e3 ? LEAGUE_START_CHECK_MS : CHECK_EVERY_MS
}

// Tooltips and the tree, when a download has newer ones than the app's own.
// `language` is the download's folder: a language, or BOTH_GAMES_DIR in PoE 2.
let sharedInUse: { language: string, version: number, files: Set<string> } | null = null
// PoE 2 takes only the files both games use (main's BOTH_GAMES_FILES), from
// a folder of its own: never PoE 1's items, stats or league files.
const BOTH_GAMES_DIR = 'all-games'
const changeListeners = new Set<() => void>()

// Where to read a file of public/data from: the download, or the app's own.
export function dataFileUrl (file: string): string {
  return sharedInUse?.files.has(file)
    ? `/live-data/${sharedInUse.language}/${file}`
    : `${import.meta.env.BASE_URL}data/${file}`
}

// For loaders that keep a file once read: drop it when the data changes.
export function onSharedDataChange (fn: () => void): () => void {
  changeListeners.add(fn)
  return () => { changeListeners.delete(fn) }
}

// A newer download can change a file under the same name, so the version
// counts too.
const sharedKey = (s: typeof sharedInUse) => s && s.files.size ? `${s.language}@${s.version}:${[...s.files].join()}` : ''

function setShared (next: typeof sharedInUse) {
  const before = sharedKey(sharedInUse)
  sharedInUse = next
  if (sharedKey(next) !== before) for (const fn of changeListeners) fn()
}

let inUse: { language: string, version: number } | null = null
// A newer request, or a language change, makes one still fetching stand down.
let latestRequest = 0
let currentLanguage: (() => string) | null = null

interface BundledManifest { version: number, shared?: Record<string, string>, files?: Record<string, Record<string, string>> }

async function bundledManifest (): Promise<BundledManifest> {
  const res = await fetch(`${import.meta.env.BASE_URL}data/data-version.json`)
  return await res.json() as BundledManifest
}

// The item data in use: '' for the app's own, else the download's items and
// stats hashes. A download that brings the same (a bump for the patch list
// alone) rebuilds nothing.
let itemsInUse = ''

const ITEM_FILES = ['items', 'stats'] as const

// Which item files the download has, by hash; null when its list is missing
// or unreadable (downloads from before the list, or a damaged one).
async function itemList (language: string): Promise<Partial<Record<typeof ITEM_FILES[number], string>> | null> {
  try {
    const res = await fetch(`/live-data/${language}/files.json`)
    if (!res.ok) return null
    const list = await res.json() as unknown
    if (!list || typeof list !== 'object' || Array.isArray(list)) return null
    const out: Partial<Record<typeof ITEM_FILES[number], string>> = {}
    for (const name of ITEM_FILES) {
      const hash = (list as Record<string, unknown>)[name]
      if (typeof hash === 'string') out[name] = hash
    }
    return out
  } catch {
    return null
  }
}

async function bundledVersion (): Promise<number> {
  return (await bundledManifest()).version
}

// Which tooltip and tree files the download has. None from older downloads.
async function sharedList (language: string): Promise<string[]> {
  try {
    const res = await fetch(`/live-data/${language}/shared.json`)
    if (!res.ok) return []
    const list = await res.json() as unknown
    return Array.isArray(list) ? list.filter((f): f is string => typeof f === 'string') : []
  } catch {
    return []
  }
}

async function applyBothGames (version: number) {
  const mine = ++latestRequest
  const shared = await sharedList(BOTH_GAMES_DIR)
  if (mine !== latestRequest) return
  inUse = { language: BOTH_GAMES_DIR, version }
  setShared({ language: BOTH_GAMES_DIR, version, files: new Set(shared) })
}

async function apply (language: string, version: number) {
  if (isPoe2Data()) { await applyBothGames(version); return }
  const mine = ++latestRequest
  const [files, shared] = await Promise.all([itemList(language), sharedList(language)])
  const own = (name: typeof ITEM_FILES[number]) => `${import.meta.env.BASE_URL}data/${language}/${name}.ndjson`
  const read = async (url: string, name: string) => {
    const res = await fetch(url)
    if (!res.ok) throw new Error(`Couldn't read ${name}: ${res.status}`)
    return await res.text()
  }
  if (files) {
    const key = Object.keys(files).length ? JSON.stringify(files) : ''
    if (key !== itemsInUse) {
      // A file the download doesn't have is the same as the app's own.
      const get = async (name: typeof ITEM_FILES[number]) => await read(files[name] ? `/live-data/${language}/${name}.ndjson` : own(name), name)
      const [items, stats] = await Promise.all([get('items'), get('stats')])
      if (mine !== latestRequest) return
      useLiveData(language, items, stats)
      itemsInUse = key
    }
  } else {
    // No usable list: a file counts as downloaded only if it's there,
    // else the app's own is used.
    const live: string[] = []
    const get = async (name: typeof ITEM_FILES[number]) => {
      const res = await fetch(`/live-data/${language}/${name}.ndjson`).catch(() => null)
      if (res?.ok) { live.push(name); return await res.text() }
      return await read(own(name), name)
    }
    const [items, stats] = await Promise.all([get('items'), get('stats')])
    if (mine !== latestRequest) return
    const key = live.length ? JSON.stringify(Object.fromEntries(live.sort().map(name => [name, `v${version}`]))) : ''
    if (key !== itemsInUse) {
      useLiveData(language, items, stats)
      itemsInUse = key
    }
  }
  if (mine !== latestRequest) return
  inUse = { language, version }
  setShared({ language, version, files: new Set(shared) })
}

// Data downloaded on an earlier run. Before anything needs it, at startup and
// after a language change (which goes back to the bundled data).
export async function useDownloadedData (language: string) {
  if (!MainProcess.isElectron) return
  inUse = null
  // The language's own data was just loaded (startup, or a language change).
  itemsInUse = ''
  setShared(null)
  latestRequest++
  try {
    // Short: the overlay waits for this at startup. PoE 2's item data ships
    // with the app only (WOKEPOET-731): it takes the both-games files alone.
    const version = await hostRequest('live-data-cached', { language, bundled: await bundledVersion(), ...gameArg() }, 3000)
    if (version != null) await apply(language, version)
  } catch (e) {
    console.warn('[live data] Staying on the bundled data', e)
  }
}

const gameArg = () => isPoe2Data() ? { game: 'poe2' } : {}

async function check (getLanguage: () => string) {
  const language = getLanguage()
  try {
    const bundled = await bundledManifest()
    const version = await hostRequest('live-data-check', { language, bundled: bundled.version, bundledShared: bundled.shared ?? {}, bundledFiles: bundled.files?.[language] ?? {}, ...gameArg() }, 120_000)
    if (version == null || language !== getLanguage()) return
    if (inUse?.language === (isPoe2Data() ? BOTH_GAMES_DIR : language) && inUse.version === version) return
    await apply(language, version)
    console.info(isPoe2Data() ? `[live data] Shared files (patch list) are now version ${version}` : `[live data] Data is now version ${version}`)
  } catch (e) {
    console.warn('[live data] Update failed', e)
  }
}

// After a language change: it may have no download yet.
export function checkLiveDataNow () {
  if (currentLanguage) check(currentLanguage).catch(() => {})
}

let timer: ReturnType<typeof setTimeout> | undefined
let lastCheckAt = 0
let startedAtOf: () => number | null = () => null
let tick: (() => void) | null = null

function leagueStart (): number | null {
  try { return startedAtOf() } catch { return null }
}

// Every 6 hours, or every 30 minutes in the picked league's first two weeks.
export function startLiveDataChecks (getLanguage: () => string, leagueStartedAt: () => number | null = () => null) {
  if (!MainProcess.isElectron) return
  currentLanguage = getLanguage
  startedAtOf = leagueStartedAt
  tick = () => {
    lastCheckAt = Date.now()
    check(getLanguage).catch(() => {})
    timer = setTimeout(tick!, checkDelay(leagueStart()))
  }
  timer = setTimeout(tick, FIRST_CHECK_AFTER_MS)
}

// After another league is picked: a new league's 30 minutes start now, not
// after the 6 hours already waiting.
export function rescheduleLiveDataChecks () {
  if (!tick || !lastCheckAt) return
  clearTimeout(timer)
  timer = setTimeout(tick, Math.max(0, lastCheckAt + checkDelay(leagueStart()) - Date.now()))
}
