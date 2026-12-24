// Run timer: times a run from the Twilight Strand to the Epilogue,
// with one split per act, driven by the Client.txt lines in log-parse.ts.
// Pure functions only, so the rules are easy to follow and to test.

import type { Widget, Anchor } from '@/web/overlay/widgets'
import type { LogEvent } from './log-parse'
import type { TimelineRules } from './run-timeline'
import { shallowRef } from 'vue'
import { actFromAreaId, actLabel, isTownLike, speakerOf } from './log-parse'
import { formatClock } from '../ui/format'
import { inNativeApp } from '../shared/native'

export const RUN_TIMER_TYPE = 'woke-run-timer'
/** A placed run timer that times: closing it turns it off. The native app starts with every window shut, so there it doesn't. */
export const isTiming = (w: Pick<Widget, 'wmType' | 'wmWants'>): boolean => w.wmType === RUN_TIMER_TYPE && (w.wmWants === 'show' || inNativeApp())

// Acts with a split. Entering act 11 (the Epilogue, after Kitava) ends the run.
export const LAST_ACT = 10
export const START_AREA_ID = '1_1_1' // The Twilight Strand
export const HISTORY_LIMIT = 30

// A boss inside an act, timed once. Boss arenas never write a line to
// Client.txt, so a boss that speaks is timed by its first line in its area,
// and one that doesn't by the first entry into its area.
export interface SubSplitDef {
  id: string
  act: number
  label: string
  // The area the boss is in ("Generating level ... area").
  areaId: string
  // The name the boss speaks under in Client.txt.
  speaker?: string
}

export const SUB_SPLITS: SubSplitDef[] = [
  { id: 'brutus', act: 1, label: 'Brutus', areaId: '1_1_7_2', speaker: 'Brutus, the Warden' },
  { id: 'merveil', act: 1, label: 'Merveil', areaId: '1_1_11_2', speaker: 'Merveil' },
  { id: 'weaver', act: 2, label: 'The Weaver', areaId: '1_2_10' },
  { id: 'oversoul', act: 2, label: 'Vaal Oversoul', areaId: '1_2_14_3' },
  { id: 'dominus', act: 3, label: 'Dominus', areaId: '1_3_18_2', speaker: 'Dominus' },
  { id: 'kaom', act: 4, label: 'Kaom', areaId: '1_4_4_3', speaker: 'King Kaom' },
  { id: 'daresso', act: 4, label: 'Daresso', areaId: '1_4_5_2', speaker: 'Daresso' },
  { id: 'malachai', act: 4, label: 'Malachai', areaId: '1_4_6_3', speaker: 'Malachai' },
  { id: 'avarius', act: 5, label: 'Avarius', areaId: '1_5_5', speaker: 'Avarius' },
  { id: 'kitava5', act: 5, label: 'Kitava', areaId: '1_5_8' },
  { id: 'tukohama', act: 6, label: 'Tukohama', areaId: '2_6_5', speaker: 'Tukohama' },
  { id: 'brine-king', act: 6, label: 'Brine King', areaId: '2_6_15' },
  { id: 'arakaali', act: 7, label: 'Arakaali', areaId: '2_7_12_2' },
  { id: 'doedre8', act: 8, label: 'Doedre', areaId: '2_8_2_2' },
  { id: 'shakari', act: 9, label: 'Shakari', areaId: '2_9_4' },
  { id: 'garukhan', act: 9, label: 'Garukhan', areaId: '2_9_8' },
  { id: 'trinity', act: 9, label: 'Depraved Trinity', areaId: '2_9_10_2' },
  { id: 'kitava10', act: 10, label: 'Kitava', areaId: '2_10_6' }
]

// No act can be finished this fast: a run with such an act had another
// character walk into a later act.
const MIN_ACT_MS = 30_000

// Run time spent in towns and hideouts, AFK, and both at once, up to a split
// or mark (missing on ones saved before these were kept). The Splits tab can
// leave town and AFK time out; time that was both comes off once.
export interface AwayMs {
  townMs?: number
  afkMs?: number
  bothMs?: number
}

export interface RunMark extends AwayMs {
  id: string
  totalMs: number
}

export interface RunSplit extends AwayMs {
  act: number
  // Run time when the act was finished (the first entry into the next act).
  totalMs: number
  level: number | null
}

export interface CampaignRun {
  id: number
  startedAt: number
  // Run time banked before the last resume; see runElapsed().
  elapsedMs: number
  runningSince: number | null
  act: number
  // The area you're in, so a boss's line only counts in the boss's area.
  areaId?: string
  zone: string
  // Run time when the current zone was entered.
  zoneSinceMs: number
  charName: string
  className: string
  level: number | null
  splits: RunSplit[]
  // Sub-splits reached so far (missing on runs saved before sub-splits).
  marks?: RunMark[]
  finished: boolean
  endedAt: number | null
  // Run time spent in towns and hideouts, closed segments only, and the
  // run time the current one started (null when not in one).
  townMs?: number
  townSinceMs?: number | null
  // The same for AFK (the game's "AFK mode is now ON/OFF" lines), and for
  // time that was town and AFK at once.
  afkMs?: number
  afkSinceMs?: number | null
  // Timed before AFK was kept, and its timeline didn't record AFK either:
  // its AFK time is unknown (town time was filled in from its timeline).
  afkUnknown?: boolean
  // Its town and AFK time came from a timeline rebuilt from Client.txt: an estimate.
  awayEstimated?: boolean
  bothMs?: number
  bothSinceMs?: number | null
  // Paused because the game closed; the next area entered resumes it.
  pausedByClose?: boolean
  // The start area's seed when the run began there. Before the first split,
  // the start area with another seed is a new character's (see enterArea).
  startSeed?: string
  // When the start area was entered with another seed while the run's
  // character had levelled: a new character's, if another one reaches level 2
  // (newCharacterRun); the run's own character levelling clears it.
  newStartAt?: number | null
  newStartSeed?: string
}

export interface RunTimerWidget extends Widget {
  anchor: Anchor
  // Start a run on entering the Twilight Strand.
  autoStart: boolean
  // Only follow this character's level-ups ('' = any).
  charName: string
  // PoE 2's (follow-char.ts).
  charNamePoe2?: string
  // Show the splits panel under the strip.
  expanded: boolean
  // The native app: its strip comes back where the campaign icon isn't.
  stripWaits?: boolean
  // Run to race against; null = personal best.
  compareTo: number | null
  // Time bosses and key zones inside each act.
  subSplits: boolean
  hotkeyPause: string | null
  hotkeySplits: string | null
  // Time of the last Client.txt line applied, to catch up after a restart.
  lastLogAt: number
  run: CampaignRun | null
  history: CampaignRun[]
  // Runs whose timeline file is to be deleted (removed from history). Kept
  // until the next start, so Undo on a deleted run still finds its timeline.
  timelineTrash?: number[]
  // Splits tab: leave town and hideout time, or AFK time, out of every time.
  skipTown?: boolean
  skipAfk?: boolean
  // PoE 2's own runs, PB and log position: the fields above are PoE 1's.
  poe2?: RunTimerStore
}

// The runs of one game: PoE 1's are on the widget itself, PoE 2's in `poe2`.
export interface RunTimerStore {
  run: CampaignRun | null
  history: CampaignRun[]
  compareTo: number | null
  lastLogAt: number
  timelineTrash?: number[]
  skipTown?: boolean
  skipAfk?: boolean
}

export type HistoryHolder = Pick<RunTimerWidget, 'run' | 'history'> & { timelineTrash?: number[] }
export type EventHolder = HistoryHolder & Pick<RunTimerWidget, 'autoStart' | 'charName'> & { subSplits?: boolean }

export function trashTimelines (w: { timelineTrash?: number[] }, ids: number[]) {
  if (ids.length) w.timelineTrash = [...(w.timelineTrash ?? []), ...ids]
}

export function newRun (now: number): CampaignRun {
  return {
    id: now,
    startedAt: now,
    elapsedMs: 0,
    runningSince: now,
    act: 1,
    zone: '',
    zoneSinceMs: 0,
    charName: '',
    className: '',
    level: null,
    splits: [],
    marks: [],
    finished: false,
    endedAt: null,
    townMs: 0,
    townSinceMs: null,
    afkMs: 0,
    afkSinceMs: null,
    bothMs: 0,
    bothSinceMs: null
  }
}

// Fills settings added after the widget was first placed.
export function migrateRunTimer (w: RunTimerWidget) {
  if (w.subSplits === undefined) w.subSplits = true
  if (w.hotkeyPause === undefined) w.hotkeyPause = null
  if (w.hotkeySplits === undefined) w.hotkeySplits = null
  if (w.timelineTrash === undefined) w.timelineTrash = []
}

export function hotkeyTarget (wmId: number, action: 'pause' | 'splits'): string {
  return `woke-run-timer:${wmId}:${action}`
}

export function parseHotkeyTarget (target: string): { wmId: number, action: 'pause' | 'splits' } | null {
  const m = /^woke-run-timer:(\d+):(pause|splits)$/.exec(target)
  return m ? { wmId: Number(m[1]), action: m[2] as 'pause' | 'splits' } : null
}

export function runElapsed (run: CampaignRun, now: number): number {
  return run.elapsedMs + (run.runningSince != null ? Math.max(0, now - run.runningSince) : 0)
}

// Run time spent in towns and hideouts so far.
export function townElapsed (run: CampaignRun, now: number): number {
  return (run.townMs ?? 0) + (run.townSinceMs != null ? Math.max(0, runElapsed(run, now) - run.townSinceMs) : 0)
}

// Town, AFK and both-at-once time so far, open segments included.
export function awayNow (run: CampaignRun, now: number): Required<AwayMs> {
  const t = runElapsed(run, now)
  const open = (since: number | null | undefined) => since != null ? Math.max(0, t - since) : 0
  return {
    townMs: (run.townMs ?? 0) + open(run.townSinceMs),
    afkMs: (run.afkMs ?? 0) + open(run.afkSinceMs),
    bothMs: (run.bothMs ?? 0) + open(run.bothSinceMs)
  }
}

// A split for `act` at the run's time now, with its town and AFK time.
export function makeSplit (run: CampaignRun, act: number, now: number, totalMs = runElapsed(run, now)): RunSplit {
  return { act, totalMs, level: run.level, ...awayNow(run, now) }
}

function closeAfk (run: CampaignRun, t: number) {
  if (run.afkSinceMs != null) run.afkMs = (run.afkMs ?? 0) + Math.max(0, t - run.afkSinceMs)
  if (run.bothSinceMs != null) run.bothMs = (run.bothMs ?? 0) + Math.max(0, t - run.bothSinceMs)
  run.afkSinceMs = null
  run.bothSinceMs = null
}

// The game's AFK lines: `: AFK mode is now ON. Autoreply "..."` / `: AFK mode is now OFF.`
// (both games). Null for any other line.
export function afkLine (line: string): boolean | null {
  if (line.includes('] : AFK mode is now ON')) return true
  if (line.includes('] : AFK mode is now OFF')) return false
  return null
}

// AFK on or off for the open run. True when that changed anything.
export function applyAfk (w: Pick<RunTimerWidget, 'run'>, on: boolean, now: number): boolean {
  const run = w.run
  if (!run || run.finished) return false
  const t = runElapsed(run, now)
  if (on) {
    if (run.afkSinceMs != null) return false
    run.afkSinceMs = t
    if (run.townSinceMs != null) run.bothSinceMs = t
    return true
  }
  if (run.afkSinceMs == null) return false
  closeAfk(run, t)
  return true
}

export function isRunning (run: CampaignRun | null): boolean {
  return run != null && !run.finished && run.runningSince != null
}

export function pauseRun (run: CampaignRun, now: number) {
  if (run.runningSince == null) return
  run.elapsedMs = runElapsed(run, now)
  run.runningSince = null
}

export function resumeRun (run: CampaignRun, now: number) {
  if (run.runningSince != null || run.finished) return
  run.runningSince = now
}

export function finishRun (run: CampaignRun, now: number) {
  pauseRun(run, now)
  run.pausedByClose = false
  run.finished = true
  run.endedAt = now
}

// The game started again (its log's "LOG FILE OPENING" line): a running run
// stops at `lastAt`, the last line before the game closed, so an evening
// between sessions isn't run time. The next area entered resumes it. AFK ends
// with the game (the next start never says it's off), also for a run paused by
// hand, which stays paused. True when anything changed.
export function gameRestarted (w: Pick<RunTimerWidget, 'run'>, lastAt: number | null): boolean {
  const run = w.run
  if (!run || run.finished || lastAt == null) return false
  if (run.runningSince == null) return applyAfk(w, false, lastAt)
  pauseRun(run, Math.max(run.runningSince, lastAt))
  run.pausedByClose = true
  closeAfk(run, run.elapsedMs)
  return true
}

// The start of every area event, both games: a new character on the start
// area starts a run (true), a run paused by the game closing resumes, and town
// time closes or opens. Returns the run to carry on with, or null for none.
export function enterArea (
  w: EventHolder, areaId: string, startAreaId: string,
  start: (w: HistoryHolder, now: number) => void, now: number, seed?: string
): CampaignRun | null | true {
  // Coming back to the start area in the same run (before the first split)
  // keeps the run going: its seed is the same instance's. Another seed there
  // before the first split may be a new character's start area (PoE 2 log
  // 2025/12/12 22:31: TwoWolvesContainer's run, then whekk on a new Riverbank),
  // or the same character in a fresh instance (a crash, an expired instance).
  // A run nobody has levelled in yet starts again; otherwise it waits for
  // another character to reach level 2 (newCharacterRun). Following a
  // character by name keeps that one's run.
  const newSeed = areaId === startAreaId && seed != null && w.run != null && !w.run.finished &&
    w.run.splits.length === 0 && w.run.startSeed != null && w.run.startSeed !== seed && !w.charName.trim()
  if (newSeed && w.run!.charName) { w.run!.newStartAt = now; w.run!.newStartSeed = seed }
  if (areaId === startAreaId && w.autoStart &&
    (!w.run || w.run.finished || w.run.splits.length > 0 || (newSeed && !w.run.charName))) {
    start(w, now)
    w.run!.areaId = areaId
    if (seed != null) w.run!.startSeed = seed
    return true
  }
  const run = w.run
  if (!run || run.finished) return null
  // A run started by hand, then its start area: that instance is the run's.
  if (areaId === startAreaId && seed != null && run.startSeed == null && run.splits.length === 0) run.startSeed = seed
  if (run.pausedByClose) {
    run.pausedByClose = false
    resumeRun(run, now)
  }
  // Town and hideout time: close the segment you're leaving, open the next.
  const t = runElapsed(run, now)
  if (run.townSinceMs != null) {
    run.townMs = (run.townMs ?? 0) + Math.max(0, t - run.townSinceMs)
    run.townSinceMs = null
  }
  if (run.bothSinceMs != null) {
    run.bothMs = (run.bothMs ?? 0) + Math.max(0, t - run.bothSinceMs)
    run.bothSinceMs = null
  }
  if (isTownLike(areaId)) {
    run.townSinceMs = t
    if (run.afkSinceMs != null) run.bothSinceMs = t
  }
  return run
}

// Before the run's first split, after the start area was entered with a new
// seed, another character reaching level 2 is a new character: its run starts
// from that start area entry. A party member levelling with no new start area
// seen never takes the run. Following one character by name keeps that one.
// True when it did.
export function newCharacterRun (
  w: EventHolder, ev: { charName: string, level: number },
  start: (w: HistoryHolder, now: number) => void, now: number
): boolean {
  const run = w.run
  if (!run || run.finished || run.splits.length > 0 || !w.autoStart || w.charName.trim()) return false
  if (!run.charName || run.charName === ev.charName || ev.level !== 2 || run.newStartAt == null) return false
  const { areaId, zone, newStartAt, newStartSeed } = run
  start(w, Math.min(newStartAt, now))
  w.run!.areaId = areaId
  w.run!.zone = zone
  if (newStartSeed != null) w.run!.startSeed = newStartSeed
  return true
}

// A level-up of the run's character: false when it's someone else's.
export function followLevel (w: Pick<RunTimerWidget, 'charName'>, run: CampaignRun, ev: { charName: string, className: string, level: number }): boolean {
  const wanted = w.charName.trim()
  if (wanted && wanted !== ev.charName) return false
  // Follow the first character that levels during this run.
  if (!wanted && run.charName && run.charName !== ev.charName) return false
  // Its own character levelling: a new start area seen was its own.
  if (run.charName === ev.charName) run.newStartAt = null
  run.charName = ev.charName
  run.className = ev.className
  run.level = ev.level
  return true
}

// Applies one Client.txt event. Returns true when anything changed.
export function applyRunEvent (w: EventHolder, ev: LogEvent, now: number): boolean {
  if (ev.kind === 'area') {
    // A new character starts on the Twilight Strand.
    const run = enterArea(w, ev.areaId, START_AREA_ID, startRun, now, ev.seed)
    if (run === true) return true
    if (!run) return false
    const act = actFromAreaId(ev.areaId)
    // A run started by hand on a character already past act 1 begins where it is.
    if (run.areaId === undefined && run.splits.length === 0 && act != null && act > 1 && act <= LAST_ACT) run.act = act
    run.areaId = ev.areaId
    // A character can't skip an act, so a bigger jump is another character:
    // the run stays where it is, until its own character levels up there.
    if (act === run.act + 1) {
      run.splits.push(makeSplit(run, run.act, now))
      if (act > LAST_ACT) {
        finishRun(run, now)
        saveToHistory(w, run)
        return true
      }
      run.act = act
    }
    if (w.subSplits !== false) {
      const def = SUB_SPLITS.find(d => d.act === run.act && d.areaId === ev.areaId && !d.speaker)
      if (def) addMark(run, def, now)
    }
    return true
  }

  const run = w.run
  if (!run || run.finished) return false

  if (ev.kind === 'zone') {
    run.zone = ev.name
    run.zoneSinceMs = runElapsed(run, now)
    return true
  }
  if (ev.kind === 'level') {
    if (newCharacterRun(w, ev, startRun, now)) return followLevel(w, w.run!, ev)
    if (!followLevel(w, run, ev)) return false
    // Its own character levelling in a later act means the run really is
    // there: lines were missed while the app was closed. The skipped acts get
    // no time of their own, which keeps this run out of PB and sum of best.
    const here = run.areaId ? actFromAreaId(run.areaId) : null
    if (here != null && here > run.act && here <= LAST_ACT) {
      const at = runElapsed(run, now)
      for (let a = run.act; a < here; a++) run.splits.push(makeSplit(run, a, now, at))
      run.act = here
    }
    return true
  }
  return false
}

export function addMark (run: CampaignRun, def: SubSplitDef, now: number) {
  if (markAt(run, def.id)) return
  run.marks = [...(run.marks ?? []), { id: def.id, totalMs: runElapsed(run, now), ...awayNow(run, now) }]
}

// A boss's first line in its own area marks reaching it. Returns true when
// that added a mark.
export function applyBossSpeech (w: Pick<RunTimerWidget, 'run'> & { subSplits?: boolean }, line: string, now: number): boolean {
  const run = w.run
  if (!run || run.finished || w.subSplits === false) return false
  const speaker = speakerOf(line)
  if (!speaker) return false
  const def = SUB_SPLITS.find(d => d.speaker === speaker && d.act === run.act && d.areaId === run.areaId)
  if (!def || markAt(run, def.id)) return false
  addMark(run, def, now)
  return true
}

// ---- comparisons ----

export function splitAt (run: CampaignRun, act: number): RunSplit | undefined {
  return run.splits.find(s => s.act === act)
}

export function markAt (run: CampaignRun, id: string): RunMark | undefined {
  return run.marks?.find(m => m.id === id)
}

export interface MarkRow {
  id: string
  label: string
  totalMs: number | null
  cmpTotalMs: number | null
  deltaMs: number | null
}

export interface SplitRow {
  act: number
  state: 'done' | 'current' | 'todo'
  segmentMs: number | null
  totalMs: number | null
  level: number | null
  // Comparison run's totals at the end of this act.
  cmpTotalMs: number | null
  cmpSegmentMs: number | null
  deltaMs: number | null
  // Faster than this act's best time in every earlier run.
  gold: boolean
  // Sub-splits in this act that this run or the comparison run reached.
  marks: MarkRow[]
}

// ---- the parts both games share ----

// What a game's campaign looks like to the timer.
export interface RunShape {
  // Every chapter with a split, in the usual order.
  chapters: readonly number[]
  subSplits: readonly SubSplitDef[]
  // Total time of a finished run that completed the campaign, else null.
  runTotal: (run: CampaignRun) => number | null
  // Time spent in one chapter, or null when it can't be told.
  segmentMs: (run: CampaignRun, ch: number) => number | null
  // Whether ending the run by hand finishes its current chapter.
  endFinishesChapter: (run: CampaignRun) => boolean
  // Whether a complete run counts for the PB and best chapters (default: yes).
  canBePb?: (run: CampaignRun) => boolean
  // Run time the current chapter started at.
  currentStartMs: (run: CampaignRun) => number
  // Split rows in order (default: `chapters`).
  rowOrder?: (run: CampaignRun | null, cmp: CampaignRun | null) => number[]
}

// PB, sum of best, history and split rows from a game's shape. PoE 1's are
// below; PoE 2's in poe2/run-timer.ts.
export function runStats (shape: RunShape) {
  const { chapters, subSplits, runTotal, segmentMs } = shape

  const isComplete = (run: CampaignRun): boolean => runTotal(run) != null

  // False for a run saved with an impossibly short chapter (another character
  // walked into a later one).
  const isCleanRun = (run: CampaignRun): boolean =>
    run.splits.every(s => (segmentMs(run, s.act) ?? MIN_ACT_MS) >= MIN_ACT_MS)

  const counts = (run: CampaignRun) => isCleanRun(run) && shape.canBePb?.(run) !== false

  const personalBest = (history: CampaignRun[]) => fastest(history.filter(counts))

  function fastest (runs: CampaignRun[]): CampaignRun | null {
    let best: CampaignRun | null = null
    for (const run of runs) {
      const total = runTotal(run)
      if (total != null && (best == null || total < runTotal(best)!)) best = run
    }
    return best
  }

  // The run to race: the picked one, else the PB. Never the current run itself.
  function comparisonRun (w: Pick<RunTimerWidget, 'compareTo' | 'history' | 'run'>): CampaignRun | null {
    const others = w.run ? w.history.filter(r => r.id !== w.run!.id) : w.history
    if (w.compareTo != null) {
      const picked = others.find(r => r.id === w.compareTo)
      if (picked) return picked
    }
    return personalBest(others)
  }

  // Fastest time for each chapter across the given runs.
  function bestSegments (runs: CampaignRun[]): Map<number, number> {
    const best = new Map<number, number>()
    for (const run of runs) {
      if (!counts(run)) continue
      for (const s of run.splits) {
        const seg = segmentMs(run, s.act)
        if (seg == null) continue
        const cur = best.get(s.act)
        if (cur == null || seg < cur) best.set(s.act, seg)
      }
    }
    return best
  }

  // Sum of the best chapter times; null until every chapter has been finished once.
  function sumOfBest (runs: CampaignRun[]): number | null {
    const best = bestSegments(runs)
    let total = 0
    for (const ch of chapters) {
      const seg = best.get(ch)
      if (seg == null) return null
      total += seg
    }
    return total
  }

  // The same with the running run's finished chapters in: a gold split counts at once.
  // An ended run is in the history already, or was deleted from it.
  const sumOfBestNow = (w: Pick<RunTimerWidget, 'history' | 'run'>): number | null =>
    sumOfBest(w.run && !w.run.finished ? [...w.history, w.run] : w.history)

  // The oldest runs drop off, but never the personal best, nor the best of the
  // runs that can't be it (PoE 2's Early Access).
  function saveToHistory (w: Pick<RunTimerWidget, 'history'> & { timelineTrash?: number[] }, run: CampaignRun) {
    const all = [run, ...w.history.filter(r => r.id !== run.id)]
    const keep = [personalBest(all), fastest(all.filter(r => isCleanRun(r) && !counts(r)))]
    const kept = all.slice(0, HISTORY_LIMIT)
    const late = keep.filter((r): r is CampaignRun => r != null && !kept.includes(r))
    for (let i = kept.length - 1; i > 0 && late.length; i--) if (!keep.includes(kept[i])) kept[i] = late.shift()!
    trashTimelines(w, all.filter(r => !kept.includes(r)).map(r => r.id))
    w.history = kept
  }

  // Ends the current run by hand. In the last chapter this counts as
  // finishing the campaign (for when its end isn't seen in the log).
  function endRun (w: HistoryHolder, now: number) {
    const run = w.run
    if (!run || run.finished) return
    if (shape.endFinishesChapter(run)) {
      run.splits.push(makeSplit(run, run.act, now))
    }
    finishRun(run, now)
    if (run.splits.length === 0 && run.elapsedMs < 60_000) {
      // A run that never left its first chapter in its first minute is noise.
      trashTimelines(w, [run.id])
      w.run = null
      return
    }
    saveToHistory(w, run)
  }

  // Ends the current run (if any) and clears it.
  function archiveRun (w: HistoryHolder, now: number) {
    endRun(w, now)
    w.run = null
  }

  function startRun (w: HistoryHolder, now: number) {
    archiveRun(w, now)
    w.run = newRun(now)
  }

  function markRows (run: CampaignRun | null, cmp: CampaignRun | null, ch: number): MarkRow[] {
    const rows: MarkRow[] = []
    for (const def of subSplits) {
      if (def.act !== ch) continue
      const mine = run ? markAt(run, def.id) : undefined
      const theirs = cmp ? markAt(cmp, def.id) : undefined
      if (!mine && !theirs) continue
      rows.push({
        id: def.id,
        label: def.label,
        totalMs: mine?.totalMs ?? null,
        cmpTotalMs: theirs?.totalMs ?? null,
        deltaMs: mine && theirs ? mine.totalMs - theirs.totalMs : null
      })
    }
    return rows
  }

  function splitRows (run: CampaignRun | null, cmp: CampaignRun | null, history: CampaignRun[], now: number): SplitRow[] {
    const others = run ? history.filter(r => r.id !== run.id) : history
    const best = bestSegments(others)
    const rows: SplitRow[] = []
    for (const act of shape.rowOrder ? shape.rowOrder(run, cmp) : chapters) {
      const s = run ? splitAt(run, act) : undefined
      const cmpSplit = cmp ? splitAt(cmp, act) : undefined
      const cmpSeg = cmp ? segmentMs(cmp, act) : null
      if (run && s) {
        const seg = segmentMs(run, act)
        const prevBest = best.get(act)
        rows.push({
          act,
          state: 'done',
          segmentMs: seg,
          totalMs: s.totalMs,
          level: s.level,
          cmpTotalMs: cmpSplit?.totalMs ?? null,
          cmpSegmentMs: cmpSeg,
          deltaMs: cmpSplit ? s.totalMs - cmpSplit.totalMs : null,
          gold: seg != null && prevBest != null && seg < prevBest,
          marks: markRows(run, cmp, act)
        })
      } else if (run && !run.finished && act === run.act) {
        const total = runElapsed(run, now)
        rows.push({
          act,
          state: 'current',
          segmentMs: total - shape.currentStartMs(run),
          totalMs: null,
          level: run.level,
          cmpTotalMs: cmpSplit?.totalMs ?? null,
          cmpSegmentMs: cmpSeg,
          // Only show a live delta once you're already behind the comparison.
          deltaMs: cmpSplit && total > cmpSplit.totalMs ? total - cmpSplit.totalMs : null,
          gold: false,
          marks: markRows(run, cmp, act)
        })
      } else {
        rows.push({
          act,
          state: 'todo',
          segmentMs: null,
          totalMs: null,
          level: null,
          cmpTotalMs: cmpSplit?.totalMs ?? null,
          cmpSegmentMs: cmpSeg,
          deltaMs: null,
          gold: false,
          marks: markRows(null, cmp, act)
        })
      }
    }
    return rows
  }

  return {
    runTotal,
    segmentMs,
    isComplete,
    isCleanRun,
    personalBest,
    comparisonRun,
    bestSegments,
    sumOfBest,
    sumOfBestNow,
    saveToHistory,
    endRun,
    archiveRun,
    startRun,
    splitRows
  }
}

// PoE 1: acts 1 to 10 in order; entering act 11 (the Epilogue) ends the run.
const POE1_STATS = runStats({
  chapters: Array.from({ length: LAST_ACT }, (_, i) => i + 1),
  subSplits: SUB_SPLITS,
  // Total run time of a finished run (the time of its last split).
  runTotal: run => {
    if (!run.finished) return null
    const last = run.splits[run.splits.length - 1]
    return last?.act === LAST_ACT ? last.totalMs : null
  },
  // Time spent in one act, or null if the run has no split for it or the act before.
  segmentMs: (run, act) => {
    const s = splitAt(run, act)
    if (!s) return null
    if (act === 1) return s.totalMs
    const prev = splitAt(run, act - 1)
    return prev ? s.totalMs - prev.totalMs : null
  },
  endFinishesChapter: run => run.act === LAST_ACT && !splitAt(run, LAST_ACT),
  currentStartMs: run => (run.act > 1 ? splitAt(run, run.act - 1)?.totalMs : undefined) ?? 0
})

export const {
  runTotal, segmentMs, isComplete, isCleanRun, personalBest, comparisonRun, bestSegments, sumOfBest, sumOfBestNow,
  endRun, archiveRun, startRun, splitRows
} = POE1_STATS
const saveToHistory = POE1_STATS.saveToHistory

// Delta shown on the strip: live when you're behind on the current act,
// then the last sub-split reached in this act, otherwise the delta at the
// last finished act.
export function headlineDelta (rows: SplitRow[]): number | null {
  const current = rows.find(r => r.state === 'current')
  if (current?.deltaMs != null) return current.deltaMs
  // The latest boss reached in this act is fresher than the last act split.
  const mark = current?.marks.filter(m => m.deltaMs != null).pop()
  if (mark) return mark.deltaMs
  const done = rows.filter(r => r.state === 'done' && r.deltaMs != null)
  return done.length ? done[done.length - 1].deltaMs : null
}

// ---- leaving town and AFK time out ----

export interface LeaveOut { town: boolean, afk: boolean }

export function leaveOutOf (st: Pick<RunTimerStore, 'skipTown' | 'skipAfk'>): LeaveOut {
  return { town: st.skipTown === true, afk: st.skipAfk === true }
}

const leaving = (o: LeaveOut) => o.town || o.afk

// Time to take off at a split or mark.
export function cutMs (a: AwayMs, o: LeaveOut): number {
  const town = o.town ? a.townMs ?? 0 : 0
  const afk = o.afk ? a.afkMs ?? 0 : 0
  return town + afk - (o.town && o.afk ? a.bothMs ?? 0 : 0)
}

// Whether a run's splits have their town and AFK time (runs saved before
// they were kept don't: their times stay whole, marked ~).
export function hasAway (run: CampaignRun): boolean {
  return run.splits.every(s => s.townMs != null && s.afkMs != null) && (run.marks ?? []).every(m => m.townMs != null)
}

// Whether a run's times shown with `o` still hold time that was to be left out.
export function isApprox (run: CampaignRun | null | undefined, o: LeaveOut): boolean {
  return run != null && leaving(o) && (!hasAway(run) || run.awayEstimated === true || (o.afk && run.afkUnknown === true))
}

// The run as the Splits tab shows it: every split, mark and the clock without
// the time left out. A live run comes back stopped at `now`, to read only.
export function adjustRun (run: CampaignRun, o: LeaveOut, now: number): CampaignRun {
  if (!leaving(o) || !hasAway(run)) return run
  const less = <T extends AwayMs & { totalMs: number }>(x: T): T =>
    x.townMs != null ? { ...x, totalMs: x.totalMs - cutMs(x, o) } : x
  const out: CampaignRun = { ...run, splits: run.splits.map(less), marks: run.marks?.map(less) }
  // A finished run's clock too: awayNow stops where the run stopped.
  const cut = cutMs(awayNow(run, now), o)
  out.elapsedMs = runElapsed(run, now) - cut
  out.runningSince = null
  // Zone time stays the real time in the zone.
  if (!run.finished) out.zoneSinceMs = run.zoneSinceMs - cut
  return out
}

// A game's runs as the Splits tab shows them (same ids, to compare by).
export function adjustedStore (st: RunTimerStore, now: number): Pick<RunTimerStore, 'run' | 'history' | 'compareTo'> {
  const o = leaveOutOf(st)
  if (!leaving(o)) return st
  return {
    run: st.run ? adjustRun(st.run, o, now) : null,
    history: st.history.map(r => adjustRun(r, o, now)),
    compareTo: st.compareTo
  }
}

// ---- formatting ----

// 1:12:04 over an hour, 14:31 under.

// −0:42 (ahead) / +1:05 (behind).
export function formatDelta (ms: number): string {
  const sign = ms < 0 ? '−' : '+'
  return sign + formatClock(Math.abs(ms))
}

// ---- per game ----

// What differs between the games' run timers. PoE 1's is this file as it
// always was; PoE 2's (poe2/run-timer.ts) is swapped in at start (game.ts).
export interface RunRules {
  game: 'poe1' | 'poe2'
  // "Act 3", "Interlude 1", "Epilogue".
  label: (act: number | null) => string
  // Where a new character starts, for "starts on ...".
  startZone: string
  // The End run button's hover.
  endTitle: string
  // The Timeline tab and past runs' timelines (null: none).
  timeline: TimelineRules | null
  // Time spent in one act or chapter.
  segmentMs: (run: CampaignRun, ch: number) => number | null
  subSplits: readonly SubSplitDef[]
  applyRunEvent: (w: EventHolder, ev: LogEvent, now: number) => boolean
  applyBossSpeech: (w: Pick<RunTimerWidget, 'run'> & { subSplits?: boolean }, line: string, now: number) => boolean
  startRun: (w: HistoryHolder, now: number) => void
  endRun: (w: HistoryHolder, now: number) => void
  runTotal: (run: CampaignRun) => number | null
  isComplete: (run: CampaignRun) => boolean
  personalBest: (history: CampaignRun[]) => CampaignRun | null
  comparisonRun: (w: Pick<RunTimerWidget, 'compareTo' | 'history' | 'run'>) => CampaignRun | null
  sumOfBestNow: (w: Pick<RunTimerWidget, 'history' | 'run'>) => number | null
  splitRows: (run: CampaignRun | null, cmp: CampaignRun | null, history: CampaignRun[], now: number) => SplitRow[]
}

export const POE1_TIMELINE: TimelineRules = {
  chapterOf: actFromAreaId,
  isEnd: areaId => actFromAreaId(areaId) === 11,
  startAreaId: START_AREA_ID,
  short: ch => String(ch),
  afterLastSplit: run => run.splits.length ? Math.min(run.splits[run.splits.length - 1].act + 1, LAST_ACT) : Math.min(run.act, LAST_ACT)
}

export const POE1_RUN_RULES: RunRules = {
  game: 'poe1',
  label: actLabel,
  startZone: 'the Twilight Strand',
  endTitle: 'End run (in act 10 this counts as finished)',
  timeline: POE1_TIMELINE,
  segmentMs,
  subSplits: SUB_SPLITS,
  applyRunEvent,
  applyBossSpeech,
  startRun,
  endRun,
  runTotal,
  isComplete,
  personalBest,
  comparisonRun,
  sumOfBestNow,
  splitRows
}

// This start's rules: PoE 1's unless the overlay runs for PoE 2.
export const runRules = shallowRef<RunRules>(POE1_RUN_RULES)
export function useRunRules (rules: RunRules | null) { runRules.value = rules ?? POE1_RUN_RULES }

// The runs of this start's game. PoE 2's store is made the first time the
// timer asks (create); readers elsewhere get null until then.
export function timerStore (w: RunTimerWidget, create: true): RunTimerStore
export function timerStore (w: RunTimerWidget, create?: boolean): RunTimerStore | null
export function timerStore (w: RunTimerWidget, create = false): RunTimerStore | null {
  if (runRules.value.game === 'poe1') return w
  if (!w.poe2 && create) w.poe2 = { run: null, history: [], compareTo: null, lastLogAt: Date.now(), timelineTrash: [] }
  return w.poe2 ?? null
}
