// Run timeline: every zone entered, level gained and death during one
// campaign run, from Client.txt. Saved per run in its own small file
// (<userData>/woke-docs/run-timeline/<run id>.json, 10-12 KB for a whole
// campaign), outside config.json, and only read while you look at a run.
// Pure functions here; WidgetRunTimer records and RunReview shows.

import type { CampaignRun } from './run-timer'
import { POE1_TIMELINE } from './run-timer'
import { isTownLike, parseLogLine } from './log-parse'
import { formatClock } from '../ui/format'

export const TIMELINE_COLLECTION = 'run-timeline'
// A campaign is about 400 steps (10-12 KB). A run left open into maps keeps
// growing, so stop well past that (about 100 KB).
export const MAX_STEPS = 4000

// One step of the run, at run time `t` (whole seconds, pauses left out, same
// clock as the splits).
//   [t, 'z', zone]  entered zones[zone]
//   [t, 'l', level] the run's character reached level
//   [t, 'd']        the run's character died
//   [t, 'a', 1 | 0] AFK mode on / off
export type TimelineEvent = [number, 'z', number] | [number, 'l', number] | [number, 'd'] | [number, 'a', 0 | 1]

export interface RunTimeline {
  v: 1
  runId: number
  // [area id, zone name] for each zone entered; the name is '' until the
  // "You have entered" line that follows the area line.
  zones: Array<[string, string]>
  ev: TimelineEvent[]
  // Log time (ms) of the last line recorded, so a replay after a restart
  // doesn't record a line twice.
  lastAt: number
  // Campaign card steps finished, in step order: [run time s, step index,
  // step text]. A step finished again after stepping back keeps the new time.
  steps?: Array<[number, number, string]>
  // Rebuilt from Client.txt after the run: run times are estimated between
  // the act splits, and there are no step times.
  rebuilt?: boolean
  // AFK on and off are recorded (timelines from before that have no 'a'
  // steps, so their AFK time is unknown).
  afk?: true
}

// What differs between the games' timelines: PoE 1's in run-timer.ts, PoE 2's
// in poe2/run-timer.ts (RunRules.timeline).
export interface TimelineRules {
  // The act (PoE 1) or chapter (PoE 2: 1-6, Early Access interludes 21-23) an area is in.
  chapterOf: (areaId: string) => number | null
  // The area whose entry ends the campaign (PoE 1's Epilogue, PoE 2's
  // Ziggurat Refuge): never counted toward a chapter.
  isEnd: (areaId: string) => boolean
  // Where a new character starts.
  startAreaId: string
  // A chapter's name in the narrow strip column: "3", "I2".
  short: (ch: number) => string
  // The chapter a moment after the run's last split counts toward.
  afterLastSplit: (run: CampaignRun) => number
}

export function newTimeline (runId: number): RunTimeline {
  return { v: 1, runId, zones: [], ev: [], lastAt: 0, afk: true }
}

// A timeline read back from disk, or null if it isn't one.
export function asTimeline (x: unknown, runId: number): RunTimeline | null {
  const t = x as RunTimeline | null
  if (!t || t.v !== 1 || t.runId !== runId || !Array.isArray(t.zones) || !Array.isArray(t.ev)) return null
  return t
}

function zoneIndex (tl: RunTimeline, areaId: string): number {
  // Zones repeat often (towns, backtracking): one entry each, matched by area.
  const i = tl.zones.findIndex(z => z[0] === areaId)
  if (i >= 0) return i
  tl.zones.push([areaId, ''])
  return tl.zones.length - 1
}

function sameAsLast (tl: RunTimeline, e: TimelineEvent): boolean {
  const last = tl.ev[tl.ev.length - 1]
  return last != null && last.length === e.length && last.every((v, i) => v === e[i])
}

export type TimelineInput =
  { kind: 'area', areaId: string } |
  { kind: 'zone', name: string } |
  { kind: 'level', level: number } |
  { kind: 'death' } |
  { kind: 'afk', on: boolean }

// Adds one step at run time `runMs`, from a log line written at `at`.
// Returns true when the timeline changed.
export function recordStep (tl: RunTimeline, input: TimelineInput, runMs: number, at: number): boolean {
  // Already recorded before a restart (the log replays from the last
  // config save, which can be older than the last timeline save).
  if (at < tl.lastAt) return false
  const t = Math.max(0, Math.round(runMs / 1000))
  let e: TimelineEvent | null = null
  if (input.kind === 'area') e = [t, 'z', zoneIndex(tl, input.areaId)]
  else if (input.kind === 'level') e = [t, 'l', input.level]
  else if (input.kind === 'death') e = [t, 'd']
  else if (input.kind === 'afk') {
    // Only a change: the game says ON again if you were already away.
    const last = [...tl.ev].reverse().find(x => x[1] === 'a')
    const on = input.on ? 1 : 0
    if ((last?.[2] ?? 0) === on) return false
    e = [t, 'a', on]
  } else {
    // The zone's name follows its area line.
    const last = [...tl.ev].reverse().find(x => x[1] === 'z') as [number, 'z', number] | undefined
    if (!last) return false
    const z = tl.zones[last[2]]
    const name = input.name.trim() // PoE 2 can log a trailing space
    if (z[1] === name) return false
    z[1] = name
    tl.lastAt = at
    return true
  }
  if (at === tl.lastAt && sameAsLast(tl, e)) return false
  if (tl.ev.length >= MAX_STEPS) return false
  tl.ev.push(e)
  tl.lastAt = at
  return true
}

const MAX_ROUTE_STEPS = 1000

// Campaign card step `index` was finished at run time `runMs`.
export function recordRouteStep (tl: RunTimeline, index: number, text: string, runMs: number): boolean {
  const t = Math.max(0, Math.round(runMs / 1000))
  const label = text.trim().slice(0, 80)
  const steps = tl.steps ?? (tl.steps = [])
  const i = steps.findIndex(x => x[1] === index)
  if (i >= 0) {
    if (steps[i][0] === t) return false
    steps.splice(i, 1)
  } else if (steps.length >= MAX_ROUTE_STEPS) return false
  steps.push([t, index, label])
  steps.sort((a, b) => a[1] - b[1])
  return true
}

// Stepped back to `index`: it and the steps after it aren't finished any more.
export function dropRouteStepsFrom (tl: RunTimeline, index: number): boolean {
  if (!tl.steps?.some(x => x[1] >= index)) return false
  tl.steps = tl.steps.filter(x => x[1] < index)
  return true
}

// ---- rebuilding a past run from Client.txt ----

// Run time (ms) of each log time: exact at the run's start and at each act
// split (the first entry into the chapter played next), straight lines in
// between, so pauses and breaks spread over the act they were in.
function wallToRun (run: CampaignRun, lines: Array<{ at: number, entered: number | null, end: boolean }>): (at: number) => number {
  const anchors: Array<[number, number]> = [[run.startedAt, 0]]
  // Acts missed while the app was closed get splits that all share the
  // time of the level-up that filled them in: they mark no act's entry.
  const shared = new Set(run.splits.filter(s => run.splits.filter(o => o.totalMs === s.totalMs).length > 1).map(s => s.act))
  let i = 0
  for (const [k, s] of run.splits.entries()) {
    if (shared.has(s.act)) continue
    // The chapter played after this one (PoE 2's interludes come in any
    // order), or the end area when this split finished the campaign.
    const next = run.splits[k + 1]?.act ?? (run.act !== s.act ? run.act : null)
    while (i < lines.length && !(next == null ? lines[i].end : lines[i].entered === next)) i++
    if (i >= lines.length) break
    const wall = lines[i].at
    if (wall > anchors[anchors.length - 1][0] && s.totalMs >= anchors[anchors.length - 1][1]) anchors.push([wall, s.totalMs])
  }
  const end = runEndSec(run)
  if (run.endedAt != null && end != null && run.endedAt > anchors[anchors.length - 1][0] && end * 1000 >= anchors[anchors.length - 1][1]) {
    anchors.push([run.endedAt, end * 1000])
  }
  return (at: number) => {
    let k = 0
    while (k + 1 < anchors.length && anchors[k + 1][0] <= at) k++
    const [w0, r0] = anchors[k]
    const next = anchors[k + 1]
    if (!next) return r0 + Math.max(0, at - w0)
    return r0 + (at - w0) / (next[0] - w0) * (next[1] - r0)
  }
}

// A past run's timeline from the Client.txt lines written during it.
export function rebuildTimeline (run: CampaignRun, raw: Array<{ line: string, at: number }>, rules: TimelineRules = POE1_TIMELINE): RunTimeline {
  const tl = newTimeline(run.id)
  tl.rebuilt = true
  const until = run.endedAt ?? Infinity
  const lines = raw
    // Log times are whole seconds; a run started live begins a moment after
    // its Twilight Strand line.
    .filter(l => l.at >= run.startedAt - 1000 && l.at <= until)
    .map(l => {
      const ev = parseLogLine(l.line)
      return { ...l, ev, entered: ev?.kind === 'area' ? rules.chapterOf(ev.areaId) : null, end: ev?.kind === 'area' && rules.isEnd(ev.areaId) }
    })
  const runMs = wallToRun(run, lines)
  let level: number | null = null
  let pastAct1 = false
  let lastAt: number | null = null
  for (const { at, ev, entered, end } of lines) {
    const prevAt = lastAt
    lastAt = at
    if (ev?.kind === 'area') {
      // The start area after act 1 is a new character (walking back to it
      // in act 1 isn't), the same rule as the live timer.
      if (ev.areaId === rules.startAreaId && pastAct1) break
      if (entered != null && entered !== 1) pastAct1 = true
      recordStep(tl, { kind: 'area', areaId: ev.areaId }, runMs(at), at)
      if (end) break // the Epilogue (PoE 2: the endgame town) ends the run
    } else if (ev?.kind === 'zone') recordStep(tl, { kind: 'zone', name: ev.name }, runMs(at), at)
    else if (ev?.kind === 'level') {
      if (run.charName && ev.charName === run.charName && ev.level !== level) {
        level = ev.level
        recordStep(tl, { kind: 'level', level: ev.level }, runMs(at), at)
      }
    } else if (ev?.kind === 'death') {
      if (run.charName && ev.charName === run.charName) recordStep(tl, { kind: 'death' }, runMs(at), at)
    } else if (ev?.kind === 'afk') recordStep(tl, { kind: 'afk', on: ev.on }, runMs(at), at)
    else if (ev?.kind === 'opening') {
      // AFK ends with the game, at its last line: the next start never says
      // it's off, and the time closed isn't AFK.
      const closed = Math.max(prevAt ?? at, tl.lastAt)
      recordStep(tl, { kind: 'afk', on: false }, runMs(closed), closed)
    }
  }
  return tl
}

// ---- review ----

export interface ZoneVisit {
  areaId: string
  name: string
  act: number | null
  // The area that ends the campaign (left out of every chapter).
  end: boolean
  town: boolean
  // Run time on entering, and time spent until the next zone (null for the
  // last zone of an unfinished run).
  t: number
  dur: number | null
  // Level on entering, levels gained and deaths in this visit.
  level: number | null
  levelsUp: number
  deaths: number
}

// Zone visits in order. `endSec`: run time the last visit ends at.
export function zoneVisits (tl: RunTimeline, endSec: number | null, rules: TimelineRules = POE1_TIMELINE): ZoneVisit[] {
  const out: ZoneVisit[] = []
  let level: number | null = null
  for (const e of tl.ev) {
    if (e[1] === 'z') {
      const [areaId, name] = tl.zones[e[2]] ?? ['', '']
      const prev = out[out.length - 1]
      if (prev) prev.dur = Math.max(0, e[0] - prev.t)
      out.push({ areaId, name: name || areaId, act: rules.chapterOf(areaId), end: rules.isEnd(areaId), town: isTownLike(areaId), t: e[0], dur: null, level, levelsUp: 0, deaths: 0 })
    } else if (e[1] === 'l') {
      level = e[2]
      const cur = out[out.length - 1]
      if (cur) cur.levelsUp++
    } else if (e[1] === 'd') {
      const cur = out[out.length - 1]
      if (cur) cur.deaths++
    }
  }
  const last = out[out.length - 1]
  if (last && endSec != null) last.dur = Math.max(0, endSec - last.t)
  return out
}

// Level steps [run time s, level], for the chart.
export function levelSteps (tl: RunTimeline): Array<[number, number]> {
  return tl.ev.filter((e): e is [number, 'l', number] => e[1] === 'l').map(e => [e[0], e[2]])
}

export function deathCount (tl: RunTimeline): number {
  return tl.ev.reduce((n, e) => n + (e[1] === 'd' ? 1 : 0), 0)
}

export interface ZoneSum {
  areaId: string
  name: string
  town: boolean
  visits: number
  sec: number
  deaths: number
  // The same zone's time in the other run (null: never went there in that act).
  cmpSec: number | null
}

export interface ActSum {
  act: number
  zones: ZoneSum[]
}

// The act a visit counts toward: the act you were in by the run's splits, so
// a trip back to an earlier town counts toward the act you were doing.
function actAt (run: CampaignRun, t: number, rules: TimelineRules): number {
  // Whole seconds on both sides: the area line that starts an act is stored
  // rounded, and must not fall back into the act before.
  for (const s of run.splits) if (t < Math.round(s.totalMs / 1000)) return s.act
  return rules.afterLastSplit(run)
}

// Zone visits of each act, in order (the Epilogue left out).
export function visitsByAct (run: CampaignRun, visits: ZoneVisit[], rules: TimelineRules = POE1_TIMELINE): Map<number, ZoneVisit[]> {
  const out = new Map<number, ZoneVisit[]>()
  for (const v of visits) {
    if (v.end) continue
    const act = actAt(run, v.t, rules)
    const list = out.get(act)
    if (list) list.push(v)
    else out.set(act, [v])
  }
  return out
}

export interface StepRow {
  index: number
  text: string
  act: number
  // Run time (s) it was finished, and how long it took since the step before.
  t: number
  took: number | null
  // The same step's time in the other run (matched by its text).
  cmpTook: number | null
}

function stepTimes (run: CampaignRun, tl: RunTimeline, rules: TimelineRules): StepRow[] {
  const out: StepRow[] = []
  let prev: [number, number, string] | null = null
  for (const s of tl.steps ?? []) {
    // Only right after the step before it: a skipped step has no time, and
    // nor do steps passed together in one jump (the same moment).
    const took: number | null = prev && prev[1] === s[1] - 1 && s[0] > prev[0] ? s[0] - prev[0] : null
    out.push({ index: s[1], text: s[2], act: actAt(run, s[0], rules), t: s[0], took, cmpTook: null })
    prev = s
  }
  return out
}

// Campaign card steps finished, with how long each took against the other run.
export function stepRows (run: CampaignRun, tl: RunTimeline, cmp: CampaignRun | null, cmpTl: RunTimeline | null, rules: TimelineRules = POE1_TIMELINE): StepRow[] {
  const mine = stepTimes(run, tl, rules)
  if (!cmp || !cmpTl?.steps?.length) return mine
  // Many steps share a text ("Logout", "Get waypoint"): match the nth one
  // with the nth one.
  const key = (rows: StepRow[]) => {
    const seen = new Map<string, number>()
    return rows.map(r => {
      const n = (seen.get(r.text) ?? 0) + 1
      seen.set(r.text, n)
      return `${n}|${r.text}`
    })
  }
  const theirRows = stepTimes(cmp, cmpTl, rules)
  const theirKeys = key(theirRows)
  const theirs = new Map<string, number | null>()
  theirRows.forEach((r, i) => theirs.set(theirKeys[i], r.took))
  const myKeys = key(mine)
  return mine.map((r, i) => ({ ...r, cmpTook: theirs.get(myKeys[i]) ?? null }))
}

function sumByAct (run: CampaignRun, visits: ZoneVisit[], rules: TimelineRules): Map<number, Map<string, ZoneSum>> {
  const acts = new Map<number, Map<string, ZoneSum>>()
  for (const v of visits) {
    if (v.end) continue // the Epilogue ends the run
    const act = actAt(run, v.t, rules)
    let zones = acts.get(act)
    if (!zones) acts.set(act, zones = new Map())
    const z = zones.get(v.areaId) ?? { areaId: v.areaId, name: v.name, town: v.town, visits: 0, sec: 0, deaths: 0, cmpSec: null }
    z.visits++
    z.sec += v.dur ?? 0
    z.deaths += v.deaths
    zones.set(v.areaId, z)
  }
  return acts
}

// Time per zone, grouped by act, in the order first entered, with the other
// run's time in the same zone and act.
export function zonesByAct (run: CampaignRun, tl: RunTimeline, cmp: CampaignRun | null, cmpTl: RunTimeline | null, endSec = runEndSec(run), rules: TimelineRules = POE1_TIMELINE): ActSum[] {
  const mine = sumByAct(run, zoneVisits(tl, endSec, rules), rules)
  const theirs = cmp && cmpTl ? sumByAct(cmp, zoneVisits(cmpTl, runEndSec(cmp), rules), rules) : null
  const out: ActSum[] = []
  // In the order played (PoE 2's interludes come in any order).
  for (const [act, zones] of mine) {
    const other = theirs?.get(act)
    out.push({
      act,
      zones: [...zones.values()].map(z => ({ ...z, cmpSec: other?.get(z.areaId)?.sec ?? null }))
    })
  }
  return out
}

// Run time (s) a saved run ended at.
export function runEndSec (run: CampaignRun): number | null {
  if (!run.finished) return null
  const last = run.splits[run.splits.length - 1]
  return Math.round(Math.max(run.elapsedMs, last?.totalMs ?? 0) / 1000)
}

export function townSec (visits: ZoneVisit[]): number {
  return visits.reduce((s, v) => s + (v.town ? v.dur ?? 0 : 0), 0)
}

// The line under the Timeline's bars when no block is pointed at (pick R3):
// the run's own totals, "22 zones · 3:10 in town · ☠ 2".
export function idleSummary (visits: ZoneVisit[] | null, deaths: number | null): string {
  if (!visits) return ''
  const zones = new Set(visits.filter(v => !v.town).map(v => v.areaId)).size
  const parts = [`${zones} ${zones === 1 ? 'zone' : 'zones'}`]
  const town = townSec(visits)
  if (town > 0) parts.push(`${formatClock(town * 1000)} in town`)
  if (deaths) parts.push(`☠ ${deaths}`)
  return parts.join(' · ')
}

// ---- leaving town and AFK time out ----

export type Span = [number, number]

function merge (spans: Span[]): Span[] {
  const out: Span[] = []
  for (const sp of [...spans].filter(x => x[1] > x[0]).sort((a, b) => a[0] - b[0])) {
    const last = out[out.length - 1]
    if (last && sp[0] <= last[1]) last[1] = Math.max(last[1], sp[1])
    else out.push([sp[0], sp[1]])
  }
  return out
}

// Run seconds spent in towns and hideouts (merged, in order).
export function townSpans (tl: RunTimeline, endSec: number | null, rules: TimelineRules = POE1_TIMELINE): Span[] {
  return merge(zoneVisits(tl, endSec, rules).filter(v => v.town && !v.end && v.dur).map(v => [v.t, v.t + (v.dur ?? 0)]))
}

// Run seconds AFK mode was on. An AFK still on runs to `endSec`.
export function afkSpans (tl: RunTimeline, endSec: number | null): Span[] {
  const out: Span[] = []
  let on: number | null = null
  for (const e of tl.ev) {
    if (e[1] !== 'a') continue
    if (e[2] && on == null) on = e[0]
    else if (!e[2] && on != null) { out.push([on, e[0]]); on = null }
  }
  if (on != null && endSec != null) out.push([on, endSec])
  return merge(out)
}

// Seconds of `spans` before run time `t`.
export function spanBefore (spans: Span[], t: number): number {
  let n = 0
  for (const [a, b] of spans) {
    if (a >= t) break
    n += Math.min(b, t) - a
  }
  return n
}

function overlap (a: Span[], b: Span[]): Span[] {
  const out: Span[] = []
  for (const x of a) for (const y of b) { const lo = Math.max(x[0], y[0]); const hi = Math.min(x[1], y[1]); if (hi > lo) out.push([lo, hi]) }
  return merge(out)
}

// What to leave out (the Splits tab's switches).
export interface LeaveSpans { town: boolean, afk: boolean }

export function leaveSpans (tl: RunTimeline, endSec: number | null, o: LeaveSpans, rules: TimelineRules = POE1_TIMELINE): Span[] {
  return merge([...(o.town ? townSpans(tl, endSec, rules) : []), ...(o.afk ? afkSpans(tl, endSec) : [])])
}

// A run and its timeline with the time in `spans` taken out: every step,
// split and the end move earlier by the time left out before them, so the
// bars, chart, zone times and act times all leave it out.
export function cutTimeline (run: CampaignRun, tl: RunTimeline, endSec: number | null, spans: Span[]): { run: CampaignRun, tl: RunTimeline, endSec: number | null } {
  if (!spans.length) return { run, tl, endSec }
  const f = (t: number) => t - spanBefore(spans, t)
  const fMs = (ms: number) => Math.round(f(ms / 1000) * 1000)
  return {
    tl: {
      ...tl,
      ev: tl.ev.map(e => [f(e[0]), ...e.slice(1)] as TimelineEvent),
      steps: tl.steps?.map(s => [f(s[0]), s[1], s[2]])
    },
    run: {
      ...run,
      elapsedMs: fMs(run.elapsedMs),
      splits: run.splits.map(s => ({ ...s, totalMs: fMs(s.totalMs) })),
      marks: run.marks?.map(m => ({ ...m, totalMs: fMs(m.totalMs) }))
    },
    endSec: endSec == null ? null : f(endSec)
  }
}

// Town and AFK time for a run timed before they were kept, from its
// timeline: each split and mark gets the time before it, as if kept live.
// AFK stays unknown (afkUnknown) when the timeline didn't record it.
// True when it changed the run.
export function backfillAway (run: CampaignRun, tl: RunTimeline, rules: TimelineRules = POE1_TIMELINE): boolean {
  if (!tl.ev.some(e => e[1] === 'z')) return false
  const end = runEndSec(run) ?? Math.round(run.elapsedMs / 1000)
  const town = townSpans(tl, end, rules)
  const afk = tl.afk ? afkSpans(tl, end) : []
  const both = overlap(town, afk)
  const at = (spans: Span[], ms: number) => Math.round(spanBefore(spans, ms / 1000) * 1000)
  let changed = false
  for (const s of run.splits) {
    if (s.townMs != null && s.afkMs != null) continue
    s.townMs = at(town, s.totalMs)
    s.afkMs = at(afk, s.totalMs)
    s.bothMs = at(both, s.totalMs)
    changed = true
  }
  for (const m of run.marks ?? []) {
    if (m.townMs != null) continue
    m.townMs = at(town, m.totalMs)
    m.afkMs = at(afk, m.totalMs)
    m.bothMs = at(both, m.totalMs)
    changed = true
  }
  if (run.finished) {
    // The clock's own totals (kept since before for town; AFK from here).
    if (run.afkMs == null || (!run.afkMs && afk.length)) { run.afkMs = at(afk, end * 1000); changed = true }
    if (run.bothMs == null || (!run.bothMs && both.length)) { run.bothMs = at(both, end * 1000); changed = true }
  }
  if (!tl.afk && !run.afkUnknown) { run.afkUnknown = true; changed = true }
  // A timeline rebuilt from Client.txt spreads breaks over the act they were
  // in (often onto a town), so its town time is an estimate: marked ~.
  if (tl.rebuilt && !run.awayEstimated) { run.awayEstimated = true; changed = true }
  return changed
}
