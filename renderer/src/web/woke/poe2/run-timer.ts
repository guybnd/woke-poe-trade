// Run timer rules for PoE 2 (WOKEPOET-729 brief 13). Loaded only when the
// overlay runs for PoE 2 (web/woke/game.ts swaps them in): PoE 1 keeps
// campaign/run-timer.ts as it is, and the same widget shows either.
//
// PoE 2's campaign: acts 1-4 (area ids G1_... to G4_...), then interludes 1-3
// (P1_... to P3_...), then the endgame town, The Ziggurat Refuge
// (G_Endgame_Town), which ends the run. A new character starts on The
// Riverbank (G1_1). Interludes are numbered 21-23 here, as in the Campaign
// tool's PoE 2 route, so they never pass for an act.
//
// A chapter's split is the first entry into the next chapter. Acts come in
// order, so a jump of more than one act is another character (as in PoE 1).
// Interludes can be played in any order: each splits when the first area of
// one not yet played is entered, and a trip back into one already split (or
// to an act town) counts toward the one you're on. Splits keep the order
// they were reached in, and an act's time is from the split before it.
import type { LogEvent } from '../campaign/log-parse'
import { isTownLike } from '../campaign/log-parse'
import {
  finishRun, headlineDelta, markAt, newRun, pauseRun, resumeRun, runElapsed,
  type CampaignRun, type MarkRow, type RunRules, type RunTimerWidget, type SplitRow, type SubSplitDef
} from '../campaign/run-timer'

export const START_AREA_ID = 'G1_1' // The Riverbank
export const END_AREA_ID = 'G_Endgame_Town' // The Ziggurat Refuge
export const LAST_ACT = 4
export const INTERLUDE = 20 // interlude n is chapter 20 + n
// Every chapter, in the order the campaign usually plays them.
export const CHAPTERS: readonly number[] = [1, 2, 3, 4, 21, 22, 23]
export const HISTORY_LIMIT = 30
const MIN_ACT_MS = 30_000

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
// (boss names and areas from poe2wiki, data/poe2/bosses.json).
export const SUB_SPLITS: SubSplitDef[] = [
  { id: 'geonor', act: 1, label: 'Count Geonor', areaId: 'G1_15' },
  { id: 'jamanra', act: 2, label: 'Jamanra', areaId: 'G2_12' },
  { id: 'doryani', act: 3, label: 'Doryani', areaId: 'G3_17' },
  { id: 'tavakai', act: 4, label: 'Tavakai', areaId: 'G4_11_2' },
  { id: 'wulfric', act: 21, label: 'Thane Wulfric', areaId: 'P1_6' },
  { id: 'azmadi', act: 22, label: 'Azmadi', areaId: 'P2_7' },
  { id: 'zolin', act: 23, label: 'Zolin and Zelina', areaId: 'P3_7' }
]

type HistoryHolder = Pick<RunTimerWidget, 'run' | 'history'> & { timelineTrash?: number[] }
type EventHolder = HistoryHolder & Pick<RunTimerWidget, 'autoStart' | 'charName'> & { subSplits?: boolean }

function trashTimelines (w: { timelineTrash?: number[] }, ids: number[]) {
  if (ids.length) w.timelineTrash = [...(w.timelineTrash ?? []), ...ids]
}

export function splitAt (run: CampaignRun, ch: number) {
  return run.splits.find(s => s.act === ch)
}

// Reached The Ziggurat Refuge (or ended by hand in the last chapter).
export function isComplete (run: CampaignRun): boolean {
  return runTotal(run) != null
}

export function runTotal (run: CampaignRun): number | null {
  if (!run.finished) return null
  if (!CHAPTERS.every(ch => splitAt(run, ch))) return null
  return run.splits[run.splits.length - 1].totalMs
}

// Time spent in one chapter: from the split before it, in the run's order.
export function segmentMs (run: CampaignRun, ch: number): number | null {
  const i = run.splits.findIndex(s => s.act === ch)
  if (i < 0) return null
  return run.splits[i].totalMs - (i > 0 ? run.splits[i - 1].totalMs : 0)
}

// False for a run saved with an impossibly short chapter (another character
// walked into a later one).
export function isCleanRun (run: CampaignRun): boolean {
  return run.splits.every(s => (segmentMs(run, s.act) ?? MIN_ACT_MS) >= MIN_ACT_MS)
}

export function personalBest (history: CampaignRun[]): CampaignRun | null {
  let best: CampaignRun | null = null
  for (const run of history) {
    if (!isCleanRun(run)) continue
    const total = runTotal(run)
    if (total != null && (best == null || total < runTotal(best)!)) best = run
  }
  return best
}

export function comparisonRun (w: Pick<RunTimerWidget, 'compareTo' | 'history' | 'run'>): CampaignRun | null {
  const others = w.run ? w.history.filter(r => r.id !== w.run!.id) : w.history
  if (w.compareTo != null) {
    const picked = others.find(r => r.id === w.compareTo)
    if (picked) return picked
  }
  return personalBest(others)
}

export function bestSegments (runs: CampaignRun[]): Map<number, number> {
  const best = new Map<number, number>()
  for (const run of runs) {
    if (!isCleanRun(run)) continue
    for (const s of run.splits) {
      const seg = segmentMs(run, s.act)
      if (seg == null) continue
      const cur = best.get(s.act)
      if (cur == null || seg < cur) best.set(s.act, seg)
    }
  }
  return best
}

export function sumOfBest (runs: CampaignRun[]): number | null {
  const best = bestSegments(runs)
  let total = 0
  for (const ch of CHAPTERS) {
    const seg = best.get(ch)
    if (seg == null) return null
    total += seg
  }
  return total
}

function saveToHistory (w: HistoryHolder, run: CampaignRun) {
  const all = [run, ...w.history.filter(r => r.id !== run.id)]
  const kept = all.slice(0, HISTORY_LIMIT)
  const pb = personalBest(all)
  if (pb && !kept.includes(pb)) kept[kept.length - 1] = pb
  trashTimelines(w, all.filter(r => !kept.includes(r)).map(r => r.id))
  w.history = kept
}

// The chapters not split yet, current one included.
const openChapters = (run: CampaignRun) => CHAPTERS.filter(ch => !splitAt(run, ch))

// Ends the run by hand. In the last chapter left, this counts as finishing
// the campaign (for when the endgame town isn't seen in the log).
export function endRun (w: HistoryHolder, now: number) {
  const run = w.run
  if (!run || run.finished) return
  const open = openChapters(run)
  if (open.length === 1 && open[0] === run.act) {
    run.splits.push({ act: run.act, totalMs: runElapsed(run, now), level: run.level })
  }
  finishRun(run, now)
  if (run.splits.length === 0 && run.elapsedMs < 60_000) {
    trashTimelines(w, [run.id])
    w.run = null
    return
  }
  saveToHistory(w, run)
}

export function startRun (w: HistoryHolder, now: number) {
  endRun(w, now)
  w.run = newRun(now)
}

// Whether entering chapter `ch` moves the run on from the one it's in. Acts
// one at a time; an interlude only once act 4 is reached; never back.
function isNext (run: CampaignRun, ch: number): boolean {
  if (ch === run.act || splitAt(run, ch)) return false
  if (!isInterlude(ch)) return !isInterlude(run.act) && ch === run.act + 1
  return run.act === LAST_ACT || isInterlude(run.act)
}

function addMark (run: CampaignRun, def: SubSplitDef, now: number) {
  if (markAt(run, def.id)) return
  run.marks = [...(run.marks ?? []), { id: def.id, totalMs: runElapsed(run, now) }]
}

// One Client.txt event. Returns true when anything changed.
export function applyRunEvent (w: EventHolder, ev: LogEvent, now: number): boolean {
  if (ev.kind === 'area') {
    // A new character starts on The Riverbank. Coming back to it in the same
    // run (before reaching act 2) keeps the run going.
    if (ev.areaId === START_AREA_ID && w.autoStart &&
      (!w.run || w.run.finished || w.run.splits.length > 0)) {
      startRun(w, now)
      w.run!.areaId = ev.areaId
      return true
    }
    const run = w.run
    if (!run || run.finished) return false
    if (run.pausedByClose) {
      run.pausedByClose = false
      resumeRun(run, now)
    }
    if (run.townSinceMs != null) {
      run.townMs = (run.townMs ?? 0) + Math.max(0, runElapsed(run, now) - run.townSinceMs)
      run.townSinceMs = null
    }
    if (isTownLike(ev.areaId)) run.townSinceMs = runElapsed(run, now)
    const ch = chapterOf(ev.areaId)
    // A run started by hand on a character already past act 1 begins where it is.
    if (run.areaId === undefined && run.splits.length === 0 && ch != null && ch !== 1) run.act = ch
    run.areaId = ev.areaId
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
    run.zoneSinceMs = runElapsed(run, now)
    return true
  }
  if (ev.kind === 'level') {
    const wanted = w.charName.trim()
    if (wanted && wanted !== ev.charName) return false
    if (!wanted && run.charName && run.charName !== ev.charName) return false
    run.charName = ev.charName
    run.className = ev.className
    run.level = ev.level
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
      for (let a = run.act; a <= LAST_ACT; a++) run.splits.push({ act: a, totalMs: at, level: run.level })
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

function markRows (run: CampaignRun | null, cmp: CampaignRun | null, ch: number): MarkRow[] {
  const rows: MarkRow[] = []
  for (const def of SUB_SPLITS) {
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

// Rows in the order this run played its chapters, then the rest in the
// comparison run's order, then the usual order.
function chapterOrder (run: CampaignRun | null, cmp: CampaignRun | null): number[] {
  const out: number[] = []
  const add = (ch: number) => { if (!out.includes(ch)) out.push(ch) }
  for (const s of run?.splits ?? []) add(s.act)
  if (run && !run.finished) add(run.act)
  for (const s of cmp?.splits ?? []) add(s.act)
  CHAPTERS.forEach(add)
  return out
}

export function splitRows (run: CampaignRun | null, cmp: CampaignRun | null, history: CampaignRun[], now: number): SplitRow[] {
  const others = run ? history.filter(r => r.id !== run.id) : history
  const best = bestSegments(others)
  const rows: SplitRow[] = []
  for (const ch of chapterOrder(run, cmp)) {
    const s = run ? splitAt(run, ch) : undefined
    const cmpSplit = cmp ? splitAt(cmp, ch) : undefined
    const cmpSeg = cmp ? segmentMs(cmp, ch) : null
    if (run && s) {
      const seg = segmentMs(run, ch)
      const prevBest = best.get(ch)
      rows.push({
        act: ch,
        state: 'done',
        segmentMs: seg,
        totalMs: s.totalMs,
        level: s.level,
        cmpTotalMs: cmpSplit?.totalMs ?? null,
        cmpSegmentMs: cmpSeg,
        deltaMs: cmpSplit ? s.totalMs - cmpSplit.totalMs : null,
        gold: seg != null && prevBest != null && seg < prevBest,
        marks: markRows(run, cmp, ch)
      })
    } else if (run && !run.finished && ch === run.act) {
      const total = runElapsed(run, now)
      const prev = run.splits[run.splits.length - 1]
      rows.push({
        act: ch,
        state: 'current',
        segmentMs: total - (prev?.totalMs ?? 0),
        totalMs: null,
        level: run.level,
        cmpTotalMs: cmpSplit?.totalMs ?? null,
        cmpSegmentMs: cmpSeg,
        deltaMs: cmpSplit && total > cmpSplit.totalMs ? total - cmpSplit.totalMs : null,
        gold: false,
        marks: markRows(run, cmp, ch)
      })
    } else {
      rows.push({
        act: ch,
        state: 'todo',
        segmentMs: null,
        totalMs: null,
        level: null,
        cmpTotalMs: cmpSplit?.totalMs ?? null,
        cmpSegmentMs: cmpSeg,
        deltaMs: null,
        gold: false,
        marks: markRows(null, cmp, ch)
      })
    }
  }
  return rows
}

export { headlineDelta, pauseRun }

export const POE2_RUN_RULES: RunRules = {
  game: 'poe2',
  label: chapterLabel,
  startZone: 'The Riverbank',
  endTitle: 'End run (in the last act or interlude left, this counts as finished)',
  timeline: false,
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
