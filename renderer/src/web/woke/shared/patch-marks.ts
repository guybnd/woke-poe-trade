// Thin marks on the price charts at each game patch. The times come from the
// seed list (public/data/league/patches.json, read by hand from GGG's patch
// notes posts). The app ships that file and also reads master's copy from
// GitHub every few hours, so a patch added there shows without a release;
// a version Client.txt shows that the list doesn't know gets a mark at the
// time this PC first saw it, labelled "seen <version>" (it can be days late:
// only when the game was first started on that version). Loaded on demand by
// the charts, so the list stays out of startup JS.
import { shallowRef } from 'vue'
import PATCHES from '../../../../public/data/league/patches.json'
import type { Game } from '../game-profile'
import { fitsGame, readSeen } from './game-version'
import type { SeenVersion } from './game-version'

export interface PatchMark {
  at: number
  // "3.30.0e", or "seen 3.30.0f" for one only Client.txt knows.
  label: string
  // The hover text: the patch notes title and the day.
  title: string
  seen: boolean
}

// `title`: the patch notes thread's title.
export interface SeedPatch { v: string, at: string, title?: string }

const day = (ms: number) => new Date(ms).toLocaleDateString(undefined, { day: 'numeric', month: 'short', year: 'numeric' })

export type PatchFile = Partial<Record<Game, SeedPatch[]>>

const GAMES: Game[] = ['poe1', 'poe2']
const VERSION = /^\d{1,2}\.\d{1,3}(\.\d{1,3}[a-z]?)?$/i

// A patch file's entries that can be used: a version of that game (a PoE 1
// 3.x never under poe2, and the other way), a real time, a short title.
// Anything else in the file is left out, entry by entry.
export function readPatchFile (value: unknown): PatchFile | null {
  if (!value || typeof value !== 'object') return null
  const out: PatchFile = {}
  for (const game of GAMES) {
    const list = (value as Record<string, unknown>)[game]
    if (!Array.isArray(list)) continue
    out[game] = list.slice(0, 500).flatMap((p: unknown): SeedPatch[] => {
      if (!p || typeof p !== 'object') return []
      const { v, at, title } = p as Record<string, unknown>
      if (typeof v !== 'string' || !VERSION.test(v) || !fitsGame(v, game)) return []
      if (typeof at !== 'string' || at.length > 40 || !Number.isFinite(Date.parse(at))) return []
      return [{ v, at, ...(typeof title === 'string' && title.length <= 120 ? { title } : {}) }]
    })
  }
  return Object.keys(out).length ? out : null
}

const BUNDLED = readPatchFile(PATCHES) ?? {}

// The shipped list and the downloaded one: every version in either, the
// download's time and title where both have it (a fixed time wins). An app
// update with a newer list than the last download keeps its extra patches.
export function mergeLists (bundled: SeedPatch[], live: SeedPatch[] | undefined): SeedPatch[] {
  const byV = new Map<string, SeedPatch>()
  for (const p of bundled) byV.set(p.v.toLowerCase(), p)
  for (const p of live ?? []) byV.set(p.v.toLowerCase(), p)
  return [...byV.values()]
}

// master's copy of the file, as players' apps read it.
export const LIVE_URL = 'https://raw.githubusercontent.com/guybnd/woke-poe-trade/master/renderer/public/data/league/patches.json'
const LIVE_KEY = 'woke.patchesLive'
export const LIVE_EVERY_MS = 3 * 3600e3
const LIVE_TIMEOUT_MS = 15_000

function storedLive (): { at: number, file: PatchFile } | null {
  try {
    const saved = JSON.parse(localStorage.getItem(LIVE_KEY) ?? 'null') as { at?: unknown, file?: unknown } | null
    const file = readPatchFile(saved?.file)
    return file && typeof saved?.at === 'number' ? { at: saved.at, file } : null
  } catch {
    return null
  }
}

let live: { at: number, file: PatchFile } | null | undefined
// Moves when a download brings a new list: the charts draw again.
export const listRev = shallowRef(0)

function liveFile (): PatchFile | null {
  if (live === undefined) live = storedLive()
  return live?.file ?? null
}

export function seedList (game: Game): SeedPatch[] {
  return mergeLists(BUNDLED[game] ?? [], liveFile()?.[game])
}

type Fetcher = (url: string, init: { signal: AbortSignal, cache: RequestCache }) => Promise<{ ok: boolean, json: () => Promise<unknown> }>

let lastTry = 0

// Reads master's list when the saved one is older than LIVE_EVERY_MS. A
// failed or unusable answer keeps what was there (the saved download, or the
// shipped list), and the next try waits as long.
export async function refreshLivePatches (fetcher: Fetcher = fetch, now = Date.now()): Promise<boolean> {
  liveFile()
  if ((live && now - live.at < LIVE_EVERY_MS) || now - lastTry < LIVE_EVERY_MS) return false
  lastTry = now
  try {
    const res = await fetcher(LIVE_URL, { signal: AbortSignal.timeout(LIVE_TIMEOUT_MS), cache: 'no-store' })
    if (!res.ok) return false
    const file = readPatchFile(await res.json())
    if (!file) return false
    const changed = JSON.stringify(file) !== JSON.stringify(live?.file ?? null)
    live = { at: now, file }
    try { localStorage.setItem(LIVE_KEY, JSON.stringify(live)) } catch {}
    if (changed) listRev.value++
    return changed
  } catch {
    return false
  }
}

let started = false

// From the first chart that draws marks: now, then every LIVE_EVERY_MS.
export function startLivePatches () {
  if (started) return
  started = true
  refreshLivePatches().catch(() => {})
  setInterval(() => { refreshLivePatches().catch(() => {}) }, LIVE_EVERY_MS)
}

// Tests: forget the download and the last try.
export function resetLivePatches () {
  live = undefined
  lastTry = 0
}

export function mergePatchMarks (seed: SeedPatch[], seen: SeenVersion[]): PatchMark[] {
  const out: PatchMark[] = []
  const known = new Set<string>()
  for (const p of seed) {
    const at = Date.parse(p.at)
    if (!Number.isFinite(at)) continue
    known.add(p.v.toLowerCase())
    out.push({ at, label: p.v, title: `${p.title || `${p.v} Patch Notes`} · ${day(at)}`, seen: false })
  }
  for (const s of seen) {
    if (known.has(s.v.toLowerCase()) || !Number.isFinite(s.at)) continue
    known.add(s.v.toLowerCase())
    out.push({ at: s.at, label: `seen ${s.v}`, title: `Patch ${s.v}, seen ${day(s.at)} (first game start on it; the patch can be older)`, seen: true })
  }
  return out.sort((a, b) => a.at - b.at)
}

// Only marks inside the chart's own time range (the very start left out: a
// mark on the axis says nothing).
export function marksIn (marks: PatchMark[], from: number, to: number): PatchMark[] {
  if (!(to > from)) return []
  return marks.filter(m => m.at > from && m.at <= to)
}

const cache = new Map<Game, { rev: number, list: number, marks: PatchMark[] }>()

// This game's marks; `rev` (game-version.ts seenRev) changes when Client.txt
// shows a new version, listRev when a download brings a new list.
export function patchMarks (game: Game, from: number, to: number, rev = 0): PatchMark[] {
  let hit = cache.get(game)
  const list = listRev.value
  if (!hit || hit.rev !== rev || hit.list !== list) {
    hit = { rev, list, marks: mergePatchMarks(seedList(game), readSeen(game)) }
    cache.set(game, hit)
  }
  return marksIn(hit.marks, from, to)
}
