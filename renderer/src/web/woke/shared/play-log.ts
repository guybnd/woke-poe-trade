// Where your time went, read from Client.txt line by line: in a map, playing
// elsewhere, in a hideout or town, or away. Session story's card (story.ts),
// Map history (map-log.ts) and Net worth (net-worth/play-time.ts) all add up
// these stretches, so a map takes the same minutes in each. Pure: no Vue or IO.
import { isTownLike, parseLogLine } from '../campaign/log-parse'
import type { LogEvent } from '../campaign/log-parse'
import { isMapSideArea } from './map-areas'
import { GAME_RULES, MapRuns } from './map-runs'
import type { MapRunRules, MapRunsAt, MapStep } from './map-runs'

// map: in a map (its side areas too); play: any other area (campaign, boss
// arenas); hub: hideout, town and the like; off: the game closed (between a
// log's last line and its next start) or nothing written for QUIET_GAP_MS.
export type PlayState = 'map' | 'play' | 'hub' | 'off'

// No Client.txt line for this long counts as away from that point on (the PC
// slept, or you walked off without the game's AFK).
export const QUIET_GAP_MS = 15 * 60_000

// The stretch you're in.
export interface OpenSegment {
  from: number
  state: PlayState
  // AFK: `state` is where you stood, but the time counts as away.
  afk: boolean
  // The map run it's part of ("areaId:seed", its side areas too).
  runKey: string | null
  areaId: string | null
}
export interface Segment extends OpenSegment { to: number }

// Where a saved read stopped.
export interface PlayLogResume {
  current: Omit<OpenSegment, 'areaId'> | null
  lastAt: number | null
  recent?: readonly string[]
  // The run you're in or were last in, and its side areas; without it, `current`'s run.
  runs?: MapRunsAt
}

export class PlayLog {
  // Replaced, never changed: the same object means the same stretch.
  current: OpenSegment | null
  // Time of the newest line.
  lastAt: number | null
  // What the last line entered; null when it wasn't an area line.
  entered: MapStep | null = null
  private readonly runs: MapRuns

  // `rules`: what counts as a map (Session story counts logbooks too).
  constructor (rules: MapRunRules = GAME_RULES, resume?: PlayLogResume) {
    const runKey = resume?.current?.runKey ?? null
    this.runs = new MapRuns(resume?.recent, rules, resume?.runs ?? { run: runKey, inRun: runKey != null, sides: [] })
    this.lastAt = resume?.lastAt ?? null
    this.current = resume?.current ? { ...resume.current, areaId: null } : null
  }

  // The last few maps, newest last (shared/map-runs.ts).
  get recent (): string[] { return this.runs.recent }
  get runsAt (): MapRunsAt { return this.runs.stoppedAt }

  // Reads one line; returns the stretches that ended with it.
  feed (line: string, at: number, ev: LogEvent | null = parseLogLine(line)): Segment[] {
    const ended: Segment[] = []
    const start = (next: OpenSegment) => {
      const was = this.current
      if (was && next.from > was.from) ended.push({ ...was, to: next.from })
      this.current = next
    }
    this.entered = null
    const last = this.lastAt
    if (ev?.kind !== 'opening' && last != null && at - last >= QUIET_GAP_MS) {
      const was = this.current ?? unknown(at)
      // Away since the quiet gap began; back with this line, as you were
      // (still AFK or closed if you were).
      if (was.state !== 'off' && !was.afk) {
        start({ from: last + QUIET_GAP_MS, state: 'off', afk: false, runKey: null, areaId: null })
        start({ ...was, from: at })
      }
    }
    const cur = this.current ?? unknown(at)
    if (ev?.kind === 'opening') {
      // The game was closed from its last line until now.
      start({ from: last != null ? Math.min(last, at) : at, state: 'off', afk: cur.afk, runKey: null, areaId: null })
      this.runs.inRun = false
    } else if (ev?.kind === 'afk') {
      if (ev.on !== cur.afk || !this.current) start({ ...cur, from: at, afk: ev.on })
    } else if (ev?.kind === 'area') {
      // A zone change ends AFK too.
      const step = this.entered = this.runs.enter(ev.areaId, ev.seed)
      const runKey = step.kind === 'map' ? step.key : step.kind === 'side' ? step.runKey : null
      start({ from: at, state: stateOf(ev.areaId, step), afk: false, runKey, areaId: ev.areaId })
    }
    this.lastAt = Math.max(last ?? at, at)
    return ended
  }
}

// Before the first area line.
const unknown = (from: number): OpenSegment => ({ from, state: 'play', afk: false, runKey: null, areaId: null })

function stateOf (areaId: string, step: MapStep): PlayState {
  if (isTownLike(areaId)) return 'hub'
  // A map on the skip list (a vault) is a run, but no map time.
  if (step.kind === 'map') return step.farmed ? 'map' : 'play'
  // A side area is map time even when its map isn't known (read from a later line on).
  return step.kind === 'side' && (step.runKey != null || isMapSideArea(areaId)) ? 'map' : 'play'
}

// Time in a run's stretches, AFK and away left out.
export function runMs (segments: readonly Segment[], runKey: string): number {
  return segments.reduce((n, s) => n + (s.runKey === runKey && !s.afk && s.state !== 'off' ? s.to - s.from : 0), 0)
}
