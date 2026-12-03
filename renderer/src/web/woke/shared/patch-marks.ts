// Thin marks on the price charts at each game patch. The times come from the
// seed list (public/data/league/patches.json, read by hand from GGG's patch
// notes posts). That file is one of the live data's shared files
// (main/src/woke/live-data.ts, in PoE 2 too), so a patch added there with a
// data version bump shows without a release; a version Client.txt shows that
// the list doesn't know gets a mark at the time this PC first saw it,
// labelled "seen <version>" (it can be days late: only when the game was
// first started on that version). Loaded on demand by the charts, so the list
// stays out of startup JS.
import { shallowRef } from 'vue'
import PATCHES from '../../../../public/data/league/patches.json'
import type { Game } from '../game-profile'
import { dataFileUrl, onSharedDataChange } from '../app/live-data'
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
// A UTC or offset ISO time: Date.parse would take one without a zone as this
// PC's local time, and odd strings ("3") as a time at all.
const ISO_TIME = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d{1,3})?)?(Z|[+-]\d{2}:\d{2})$/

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
      if (typeof at !== 'string' || !ISO_TIME.test(at) || !Number.isFinite(Date.parse(at))) return []
      return [{ v, at, ...(typeof title === 'string' && title.length <= 120 ? { title } : {}) }]
    })
  }
  return Object.keys(out).length ? out : null
}

const BUNDLED = readPatchFile(PATCHES) ?? {}

// The shipped list, or the downloaded one for a game it has. A download is
// never older than the app's own data (main drops it once an update brings
// newer), so it replaces the list whole: a wrong entry taken out of the file
// goes from every chart too.
// A download with no usable entry for a game (all left out) keeps the
// shipped list: never a chart without its marks.
export function pickList (bundled: SeedPatch[], live: SeedPatch[] | undefined): SeedPatch[] {
  return live?.length ? live : bundled
}

let live: PatchFile | null = null
// Moves when the downloaded list changes: the charts draw again.
export const listRev = shallowRef(0)

export function seedList (game: Game): SeedPatch[] {
  return pickList(BUNDLED[game] ?? [], live?.[game])
}

type Loader = () => Promise<unknown>
const readFile: Loader = async () => {
  const res = await fetch(dataFileUrl('league/patches.json'))
  if (!res.ok) throw new Error(`patches.json: ${res.status}`)
  return await res.json()
}

let reading = 0

// The file the live data has in use (the download, or the app's own). An
// unusable one leaves the shipped list.
export async function readLivePatches (load: Loader = readFile): Promise<boolean> {
  const mine = ++reading
  let file: PatchFile | null = null
  try { file = readPatchFile(await load()) } catch {}
  if (mine !== reading) return false
  const changed = JSON.stringify(file) !== JSON.stringify(live)
  live = file
  if (changed) listRev.value++
  return changed
}

// On load, and each time the live data brings other files (whenever the
// first chart was opened).
readLivePatches().catch(() => {})
onSharedDataChange(() => { readLivePatches().catch(() => {}) })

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
