// The one map tracker: which Client.txt area lines are a new map run, a portal
// back into one, or a side area of one. Session story (map-log.ts), Net worth
// (play-time.ts), Drop counter and Death recap all feed it the area lines they
// read, so a map counts the same everywhere. Session story's night strip
// (story.ts) keeps its own side-area link in its saved draft, but counts a
// night's maps by instance too. Pure: no Vue or IO, and
// no imports past map-areas.ts (it's in startup JS with the Drop counter).
import { isFarmedMap, isMapArea, isMapSideArea } from './map-areas'

// Maps remembered by instance. Going back into any of the last 16 (map A, map
// B, back to A through a portal kept open) is the same run, not a new one.
export const RECENT_MAPS = 16

// One map instance: "MapWorldsStrand:3912385001".
export const mapKey = (areaId: string, seed: string | undefined): string => `${areaId}:${seed ?? ''}`

// Whether entering this instance starts a new map run. Without a seed (older
// clients) every entry counts: the instances can't be told apart.
export function isNewRun (recent: readonly string[], key: string, seed: string | undefined): boolean {
  return !seed || !recent.includes(key)
}

// The recent list with `key` as the newest.
export function rememberRun (recent: readonly string[], key: string): string[] {
  return [...recent.filter(k => k !== key), key].slice(-RECENT_MAPS)
}

// Reached from inside a map, on top of the side areas: they stay that map's
// run (Chayula's tower too). A side area entered from a hideout has no run.
export function staysInRun (areaId: string): boolean {
  return isMapSideArea(areaId) || /^ChayulaLeagueTower/i.test(areaId)
}

// What counts as a map and what stays part of one. Defaults to the game's own
// (shared/map-areas.ts, which follows PoE 2's area rules when they're set).
export interface MapRunRules {
  isMap: (areaId: string) => boolean
  staysInRun: (areaId: string) => boolean
  // A map counted as a run: not on Session story's skip list (the vaults).
  isFarmed?: (areaId: string) => boolean
}

export const GAME_RULES: MapRunRules = { isMap: isMapArea, staysInRun, isFarmed: isFarmedMap }

export type MapStep =
  // A map from the device. `isNew`: a new run (else a portal back into one of
  // the recent ones). `farmed`: false for an area on the skip list, which is
  // never a run of its own.
  | { kind: 'map', key: string, isNew: boolean, farmed: boolean }
  // A side area. `runKey`: the map run it belongs to (entered from inside that
  // map, or a portal back into a side area of it); null from a hideout.
  | { kind: 'side', key: string, runKey: string | null }
  | { kind: 'other', key: string }

// Where a tracker stopped, for a later read to carry on from.
export interface MapRunsAt { run: string | null, inRun: boolean, sides: Array<[string, string]> }

export class MapRuns {
  // The newest last.
  recent: string[]
  // The run you're in or were last in, and whether you're inside it now.
  run: string | null = null
  inRun = false
  // Side areas of that run ("areaId:seed" -> its map's key).
  private readonly sides: Map<string, string>

  constructor (recent: readonly string[] = [], private readonly rules: MapRunRules = GAME_RULES, from?: MapRunsAt) {
    this.recent = recent.slice(-RECENT_MAPS)
    this.run = from?.run ?? null
    this.inRun = from?.inRun ?? false
    this.sides = new Map(from?.sides)
  }

  get stoppedAt (): MapRunsAt { return { run: this.run, inRun: this.inRun, sides: [...this.sides] } }

  // An area line ("Generating level 83 area ... with seed ...").
  enter (areaId: string, seed: string | undefined): MapStep {
    const key = mapKey(areaId, seed)
    if (this.rules.staysInRun(areaId)) {
      if (this.inRun && this.run) this.sides.set(key, this.run)
      const runKey = this.sides.get(key) ?? null
      if (runKey) { this.run = runKey; this.inRun = true } else this.inRun = false
      return { kind: 'side', key, runKey }
    }
    if (this.rules.isMap(areaId)) {
      const farmed = this.rules.isFarmed?.(areaId) ?? true
      const isNew = isNewRun(this.recent, key, seed)
      if (farmed) this.recent = rememberRun(this.recent, key)
      if (this.run !== key) this.sides.clear()
      this.run = key
      this.inRun = true
      return { kind: 'map', key, isNew, farmed }
    }
    this.inRun = false
    return { kind: 'other', key }
  }
}

// A tally that counts maps as they're entered (the Drop counter): whether this
// entry is a new run, remembering it when it is. `lastMapInstance` is the
// single instance kept before the recent list: it seeds the list once.
export function countNewMap (s: { recentMaps?: string[], lastMapInstance?: string }, areaId: string, seed: string | undefined): boolean {
  if (!s.recentMaps) {
    s.recentMaps = s.lastMapInstance ? [s.lastMapInstance] : []
    delete s.lastMapInstance
  }
  const key = mapKey(areaId, seed)
  const isNew = isNewRun(s.recentMaps, key, seed)
  s.recentMaps = rememberRun(s.recentMaps, key)
  return isNew
}
