// The game versions this PC has run, from Client.txt: when each was first
// seen. The chart patch marks (patch-marks.ts) fall back to these for a patch
// the seed list doesn't know. Each game start writes a line such as
//   [HTTP2] User agent: PoE release/tags/3.30.0e Windows x64            (PoE 1)
//   [HTTP2] User agent: PoE poe2_production/tags/0.5.5h Windows x64     (PoE 2)
// PoE 2 once wrote 4.x for its 0.x patches (4.5.5b = 0.5.5b). The game is the
// one whose Client.txt is read, not the tag's branch name.
import { shallowRef } from 'vue'
import type { Game } from '../game-profile'

export interface SeenVersion { v: string, at: number }

const UA_RE = /User agent: PoE \S+\/tags\/(\d+)\.(\d+\.\d+[a-z]?)\b/
const KEY = 'woke.seenVersions'
const MAX = 40

// Goes up each time a version is first seen, so charts redraw their marks.
export const seenRev = shallowRef(0)

// `game`: the game whose Client.txt the line is from (the app follows the
// one it was started for). The tag's branch name isn't trusted for it: PoE 2
// 1.0 may well write "release/tags/1.0.0" like PoE 1.
export function clientVersion (line: string, game: Game): string | null {
  if (!line.includes('User agent: PoE ')) return null
  const m = UA_RE.exec(line)
  if (!m) return null
  // PoE 2's 0.x patches were tagged 4.x until 0.5.5h.
  const major = game === 'poe2' && m[1] === '4' ? '0' : m[1]
  const v = `${major}.${m[2]}`
  return fitsGame(v, game) ? v : null
}

// PoE 1's versions are 3.x (4.x one day); PoE 2's are 0.x, 1.x from 1.0
// (its old 4.x tags already read as 0.x). A version of the other game (a log
// read for the wrong game, or a Client.txt both games wrote to) is never this
// game's patch mark.
export function fitsGame (v: string, game: Game): boolean {
  const major = Number(v.split('.')[0])
  return game === 'poe1' ? major >= 3 : major < 3
}

export function readSeen (game: Game): SeenVersion[] {
  try {
    const all = JSON.parse(localStorage.getItem(KEY) ?? '{}')
    // Versions saved before fitsGame existed may be the other game's.
    return Array.isArray(all[game]) ? all[game].filter((s: SeenVersion) => typeof s?.v === 'string' && fitsGame(s.v, game)) : []
  } catch { return [] }
}

// Keeps the first time each version was seen. `at`: the line's own time.
// Null when nothing changes (seen before, or older than all of a full list).
export function addSeen (list: SeenVersion[], v: string, at: number): SeenVersion[] | null {
  const had = list.find(s => s.v === v)
  if (had && had.at <= at) return null
  const next = list.filter(s => s.v !== v).concat({ v, at }).sort((a, b) => a.at - b.at).slice(-MAX)
  return next.some(s => s.v === v && s.at === at) ? next : null
}

export function noteVersionLine (line: string, at: number, game: Game): void {
  const v = clientVersion(line, game)
  if (!v || !Number.isFinite(at)) return
  const next = addSeen(readSeen(game), v, at)
  if (!next) return
  try {
    const all = JSON.parse(localStorage.getItem(KEY) ?? '{}')
    all[game] = next
    localStorage.setItem(KEY, JSON.stringify(all))
    seenRev.value++
  } catch {}
}
