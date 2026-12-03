// The game versions this PC has run, from Client.txt: when each was first
// seen. The chart patch marks (patch-marks.ts) fall back to these for a patch
// the seed list doesn't know. Each game start writes a line such as
//   [HTTP2] User agent: PoE release/tags/3.30.0e Windows x64            (PoE 1)
//   [HTTP2] User agent: PoE poe2_production/tags/0.5.5h Windows x64     (PoE 2)
// PoE 2 once wrote 4.x for its 0.x patches (4.5.5b = 0.5.5b).
import { shallowRef } from 'vue'
import type { Game } from '../game-profile'

export interface SeenVersion { v: string, at: number }

const UA_RE = /User agent: PoE (\S+)\/tags\/(\d+)\.(\d+\.\d+[a-z]?)\b/
const KEY = 'woke.seenVersions'
const MAX = 40

// Goes up each time a version is first seen, so charts redraw their marks.
export const seenRev = shallowRef(0)

export function clientVersion (line: string): { game: Game, v: string } | null {
  if (!line.includes('User agent: PoE ')) return null
  const m = UA_RE.exec(line)
  if (!m) return null
  const game: Game = m[1].startsWith('poe2') ? 'poe2' : 'poe1'
  const major = game === 'poe2' && m[2] === '4' ? '0' : m[2]
  return { game, v: `${major}.${m[3]}` }
}

export function readSeen (game: Game): SeenVersion[] {
  try {
    const all = JSON.parse(localStorage.getItem(KEY) ?? '{}')
    return Array.isArray(all[game]) ? all[game] : []
  } catch { return [] }
}

// Keeps the first time each version was seen. `at`: the line's own time.
export function addSeen (list: SeenVersion[], v: string, at: number): SeenVersion[] | null {
  const had = list.find(s => s.v === v)
  if (had && had.at <= at) return null
  const next = list.filter(s => s.v !== v).concat({ v, at }).sort((a, b) => a.at - b.at)
  return next.slice(-MAX)
}

export function noteVersionLine (line: string, at: number): void {
  const cv = clientVersion(line)
  if (!cv || !Number.isFinite(at)) return
  const next = addSeen(readSeen(cv.game), cv.v, at)
  if (!next) return
  try {
    const all = JSON.parse(localStorage.getItem(KEY) ?? '{}')
    all[cv.game] = next
    localStorage.setItem(KEY, JSON.stringify(all))
    seenRev.value++
  } catch {}
}
