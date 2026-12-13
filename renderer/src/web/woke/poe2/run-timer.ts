// Run timer rules for PoE 2 (WOKEPOET-729 brief 13). Loaded only when the
// overlay runs for PoE 2 (web/woke/game.ts swaps them in). PB, sum of best,
// history and split rows come from campaign/run-timer.ts's runStats, shared
// with PoE 1; this file has what PoE 2's campaign does differently.
//
// PoE 2's campaign since 1.0: acts 1-6 (area ids G1_... to G6_...), then the
// endgame town, The Ziggurat Refuge (G_Endgame_Town), which ends the run. A new
// character starts on The Riverbank (G1_1). Acts 5 and 6 read by the id shape
// of the first four; 1.0's own ids weren't out when this was written.
//
// Early Access had acts 1-4, then interludes 1-3 (P1_... to P3_...), numbered
// 21-23 here as in the Campaign tool's PoE 2 route. A run from then still
// reads as a finished campaign in the history, but it's never the PB: that
// campaign was a different length.
//
// A chapter's split is the first entry into the next chapter. Acts come in
// order, so a jump of more than one act is another character (as in PoE 1).
// Interludes can be played in any order: each splits when the first area of
// one not yet played is entered, and a trip back into one already split (or
// to an act town) counts toward the one you're on. Splits keep the order
// they were reached in, and an act's time is from the split before it.
import type { LogEvent } from '../campaign/log-parse'
import {
  addMark, enterArea, finishRun, followLevel, headlineDelta, newCharacterRun, pauseRun, runElapsed, runStats,
  type CampaignRun, type EventHolder, type RunRules, type SubSplitDef
} from '../campaign/run-timer'
import type { TimelineRules } from '../campaign/run-timeline'

export const START_AREA_ID = 'G1_1' // The Riverbank
export const END_AREA_ID = 'G_Endgame_Town' // The Ziggurat Refuge
export const LAST_ACT = 6
const INTERLUDES_AFTER = 4 // Early Access played them after act 4
export const INTERLUDE = 20 // interlude n is chapter 20 + n
// Every chapter, in the order the campaign plays them.
export const CHAPTERS: readonly number[] = [1, 2, 3, 4, 5, 6]

export const isInterlude = (ch: number) => ch > INTERLUDE

// The chapter an area is in: G2_4_1 -> 2, P3_2 -> 23. Towns count too
// (G1_town, P1_Town). Maps, hideouts and the endgame town -> null.
export function chapterOf (areaId: string): number | null {
  let m = /^G(\d)_/.exec(areaId)
  if (m) { const act = Number(m[1]); return act >= 1 && act <= LAST_ACT ? act : null }
  m = /^P(\d)_/.exec(areaId)
  if (m) { const n = Number(m[1]); return n >= 1 && n <= 3 ? INTERLUDE + n : null }
  return null
}

export function chapterLabel (ch: number | null): string {
  if (ch == null) return ''
  return isInterlude(ch) ? `Interlude ${ch - INTERLUDE}` : `Act ${ch}`
}

// The last boss of each chapter, timed by the first entry into its area
// (boss names and areas from poe2wiki, data/poe2/bosses.json). Acts 5 and 6
// from poe2db's area pages: each is its act's last zone in data/poe2/areas.json.
export const SUB_SPLITS: SubSplitDef[] = [
  { id: 'geonor', act: 1, label: 'Count Geonor', areaId: 'G1_15' },
  { id: 'jamanra', act: 2, label: 'Jamanra', areaId: 'G2_12' },
  { id: 'doryani', act: 3, label: 'Doryani', areaId: 'G3_17' },
  { id: 'tavakai', act: 4, label: 'Tavakai', areaId: 'G4_11_2' },
  { id: 'lumerius', act: 5, label: 'Lumerius', areaId: 'G5_16' }, // Square of the Saviour
  { id: 'beast', act: 6, label: 'The Beast', areaId: 'G6_6_2' }, // Nexus of Nightmare
  { id: 'wulfric', act: 21, label: 'Thane Wulfric', areaId: 'P1_6' },
  { id: 'azmadi', act: 22, label: 'Azmadi', areaId: 'P2_7' },
  { id: 'zolin', act: 23, label: 'Zolin and Zelina', areaId: 'P3_7' }
]

export function splitAt (run: CampaignRun, ch: number) {
  return run.splits.find(s => s.act === ch)
}

// An Early Access run: it went into an interlude.
const EARLY_ACCESS: readonly number[] = [1, 2, 3, 4, 21, 22, 23]
const isEarlyAccess = (run: CampaignRun) => isInterlude(run.act) || run.splits.some(s => isInterlude(s.act))
// When Early Access ran, for a run given up before its interludes.
const EARLY_ACCESS_FROM = Date.UTC(2024, 11, 6)
const EARLY_ACCESS_TO = Date.UTC(2026, 11, 11, 19)
const chaptersOf = (run: CampaignRun | null) => run && isEarlyAccess(run) ? EARLY_ACCESS : CHAPTERS

// The chapters not split yet, current one included.
const openChapters = (run: CampaignRun) => chaptersOf(run).filter(ch => !splitAt(run, ch))

// Rows in the order this run played its chapters, then the rest in the
// comparison run's order, then the usual order.
function chapterOrder (run: CampaignRun | null, cmp: CampaignRun | null): number[] {
  const out: number[] = []
  const add = (ch: number) => { if (!out.includes(ch)) out.push(ch) }
  for (const s of run?.splits ?? []) add(s.act)
  if (run && !run.finished) add(run.act)
  const all = chaptersOf(run ?? cmp)
  // A picked Early Access run has no row for acts 5 and 6, nor a 1.0 run for
  // the interludes.
  for (const s of cmp?.splits ?? []) if (all.includes(s.act)) add(s.act)
  all.forEach(add)
  return out
}

const STATS = runStats({
  chapters: CHAPTERS,
  subSplits: SUB_SPLITS,
  // Reached The Ziggurat Refuge (or ended by hand in the last chapter).
  runTotal: run => {
    if (!run.finished) return null
    if (!chaptersOf(run).every(ch => splitAt(run, ch))) return null
    return run.splits[run.splits.length - 1].totalMs
  },
  // Time spent in one chapter: from the split before it, in the run's order.
  segmentMs: (run, ch) => {
    const i = run.splits.findIndex(s => s.act === ch)
    if (i < 0) return null
    return run.splits[i].totalMs - (i > 0 ? run.splits[i - 1].totalMs : 0)
  },
  // In the last chapter left, ending by hand counts as finishing the campaign
  // (for when the endgame town isn't seen in the log).
  endFinishesChapter: run => {
    const open = openChapters(run)
    return open.length === 1 && open[0] === run.act
  },
  canBePb: run => !isEarlyAccess(run) && !(run.startedAt >= EARLY_ACCESS_FROM && run.startedAt < EARLY_ACCESS_TO),
  currentStartMs: run => run.splits[run.splits.length - 1]?.totalMs ?? 0,
  rowOrder: chapterOrder
})

export const {
  runTotal, segmentMs, isComplete, isCleanRun, personalBest, comparisonRun, bestSegments, sumOfBest,
  endRun, startRun, splitRows
} = STATS
const saveToHistory = STATS.saveToHistory

// Whether entering chapter `ch` moves the run on from the one it's in. Acts
// one at a time; an Early Access interlude only from act 4; never back.
function isNext (run: CampaignRun, ch: number): boolean {
  if (ch === run.act || splitAt(run, ch)) return false
  if (!isInterlude(ch)) return !isInterlude(run.act) && ch === run.act + 1
  return run.act === INTERLUDES_AFTER || isInterlude(run.act)
}

// One Client.txt event. Returns true when anything changed.
export function applyRunEvent (w: EventHolder, ev: LogEvent, now: number): boolean {
  if (ev.kind === 'area') {
    // A new character starts on The Riverbank.
    const run = enterArea(w, ev.areaId, START_AREA_ID, startRun, now, ev.seed)
    if (run === true) return true
    if (!run) return false
    const ch = chapterOf(ev.areaId)
    // A run started by hand on a character already past act 1 begins where it is.
    if (run.areaId === undefined && run.splits.length === 0 && ch != null && ch !== 1) run.act = ch
    run.areaId = ev.areaId
    // The zone clock starts on entering the area: PoE 2 logs the scene name
    // again each time the world map closes, which isn't a new zone.
    run.zoneSinceMs = runElapsed(run, now)
    if (ev.areaId === END_AREA_ID && (run.act === LAST_ACT || isInterlude(run.act))) {
      // The endgame town: the campaign is over.
      if (!splitAt(run, run.act)) run.splits.push({ act: run.act, totalMs: runElapsed(run, now), level: run.level })
      finishRun(run, now)
      saveToHistory(w, run)
      return true
    }
    if (ch != null && isNext(run, ch)) {
      run.splits.push({ act: run.act, totalMs: runElapsed(run, now), level: run.level })
      run.act = ch
    }
    if (w.subSplits !== false) {
      const def = SUB_SPLITS.find(d => d.act === run.act && d.areaId === ev.areaId)
      if (def) addMark(run, def, now)
    }
    return true
  }

  const run = w.run
  if (!run || run.finished) return false

  if (ev.kind === 'zone') {
    // PoE 2 can log a scene name with a trailing space.
    run.zone = ev.name.trim()
    return true
  }
  if (ev.kind === 'level') {
    // A new character takes over before the first split.
    if (newCharacterRun(w, ev, startRun, now)) return followLevel(w, w.run!, ev)
    if (!followLevel(w, run, ev)) return false
    // Its own character levelling in a later act: lines were missed while the
    // app was closed. The skipped acts get no time of their own.
    const here = run.areaId ? chapterOf(run.areaId) : null
    if (here != null && !isInterlude(here) && !isInterlude(run.act) && here > run.act) {
      const at = runElapsed(run, now)
      for (let a = run.act; a < here; a++) run.splits.push({ act: a, totalMs: at, level: run.level })
      run.act = here
    } else if (here != null && isInterlude(here) && !isInterlude(run.act) && !splitAt(run, here)) {
      // In an interlude while the run is still on an act: acts up to 4 were
      // missed, then the interlude was entered.
      const at = runElapsed(run, now)
      for (let a = run.act; a <= INTERLUDES_AFTER; a++) run.splits.push({ act: a, totalMs: at, level: run.level })
      run.act = here
    }
    return true
  }
  return false
}

// PoE 2's bosses are timed by their area only.
export function applyBossSpeech (): boolean {
  return false
}

export { headlineDelta, pauseRun }

// The Timeline tab: chapters by area, interludes in the order played, and
// the endgame town ends the run.
export const POE2_TIMELINE: TimelineRules = {
  chapterOf,
  isEnd: areaId => areaId === END_AREA_ID,
  startAreaId: START_AREA_ID,
  short: ch => isInterlude(ch) ? `I${ch - INTERLUDE}` : String(ch),
  // The run's chapter stays the last one played when it finishes.
  afterLastSplit: run => run.act
}

export const POE2_RUN_RULES: RunRules = {
  game: 'poe2',
  label: chapterLabel,
  startZone: 'The Riverbank',
  endTitle: 'End run (in the last act, this counts as finished)',
  timeline: POE2_TIMELINE,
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
  sumOfBest,
  splitRows
}
