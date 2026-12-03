// Thin marks on the price charts at each game patch. The times come from the
// seed list (assets/data/patches.json, read from GGG's patch notes posts);
// a version Client.txt shows that the list doesn't know gets a mark at the
// time this PC first saw it, labelled "seen <version>" (it can be days late:
// only when the game was first started on that version). Loaded on demand by
// the charts, so the list stays out of startup JS.
import PATCHES from '@/assets/data/patches.json'
import type { Game } from '../game-profile'
import { readSeen } from './game-version'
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

export function seedList (game: Game): SeedPatch[] {
  return (PATCHES as unknown as Record<Game, SeedPatch[]>)[game] ?? []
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

const cache = new Map<Game, { rev: number, marks: PatchMark[] }>()

// This game's marks; `rev` (game-version.ts seenRev) changes when Client.txt
// shows a new version.
export function patchMarks (game: Game, from: number, to: number, rev = 0): PatchMark[] {
  let hit = cache.get(game)
  if (!hit || hit.rev !== rev) {
    hit = { rev, marks: mergePatchMarks(seedList(game), readSeen(game)) }
    cache.set(game, hit)
  }
  return marksIn(hit.marks, from, to)
}
