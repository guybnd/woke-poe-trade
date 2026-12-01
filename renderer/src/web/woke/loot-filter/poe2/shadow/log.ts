// Shadow mode's record, kept on the Loot filter widget beside PoE 2's filter
// settings (config.poe2Shadow): items you checked in game and how both
// filters judged them, your marks (ours right / NeverSink right), and the
// days you played, for the Switch checklist (Guy's pick A).
import type { Band, DiffKind } from './judge'
import { BANDS } from './judge'

export type Mark2 = 'ours' | 'ns'

export interface LiveRow {
  key: string
  label: string
  item: { name: string, type?: string }
  group: string
  ns: Band
  own: Band
  nsStep: string | null
  ownStep: string | null
  diff: DiffKind | null
  // poe.ninja's price when last seen (chaos), if it has one.
  chaos: number | null
  seen: number
  last: number
}

export interface ShadowState {
  live: LiveRow[]
  marks: Record<string, Mark2>
  // Days (local yyyy-mm-dd) with at least one item judged in game.
  days: string[]
  // Every item judged in game, and how many both filters agreed on.
  judged: number
  agreed: number
}

// Rows kept: the ones that disagree first, then the most recent.
export const LIVE_CAP = 400

export function defaultShadow (): ShadowState {
  return { live: [], marks: {}, days: [], judged: 0, agreed: 0 }
}

const isBand = (v: unknown): v is Band => typeof v === 'string' && (BANDS as string[]).includes(v)
const DIFFS = ['oursHides', 'oursShows', 'louder', 'quieter']

export function normalizeShadow (raw: unknown): ShadowState {
  const d = defaultShadow()
  if (!raw || typeof raw !== 'object') return d
  const r = raw as Partial<ShadowState>
  const live = Array.isArray(r.live)
    ? r.live.filter((x): x is LiveRow => !!x && typeof x.key === 'string' && typeof x.label === 'string' &&
      !!x.item && typeof x.item.name === 'string' && isBand(x.ns) && isBand(x.own) &&
      (x.diff === null || DIFFS.includes(x.diff as string)) && typeof x.seen === 'number' && typeof x.last === 'number')
    : []
  const marks: Record<string, Mark2> = {}
  if (r.marks && typeof r.marks === 'object') {
    for (const [k, v] of Object.entries(r.marks)) if (v === 'ours' || v === 'ns') marks[k] = v
  }
  const num = (v: unknown) => typeof v === 'number' && Number.isFinite(v) && v >= 0 ? Math.floor(v) : 0
  const judged = num(r.judged)
  return {
    live,
    marks,
    days: Array.isArray(r.days) ? r.days.filter((x): x is string => typeof x === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(x)) : [],
    judged,
    agreed: Math.min(judged, num(r.agreed))
  }
}

export function dayOf (ms: number): string {
  const d = new Date(ms)
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`
}

export interface Judged {
  key: string
  label: string
  item: { name: string, type?: string }
  group: string
  ns: Band
  own: Band
  nsStep: string | null
  ownStep: string | null
  diff: DiffKind | null
}

// One item judged in game (price check, Alt+F). Repeats of the same item
// count once a minute, so a held price check doesn't stack up.
export function recordLive (s: ShadowState, j: Judged, chaos: number | null, now: number): void {
  const at = s.live.findIndex(r => r.key === j.key)
  const old = at >= 0 ? s.live[at] : null
  if (old && now - old.last < 60_000 && old.diff === j.diff) return
  s.judged++
  if (!j.diff) s.agreed++
  const day = dayOf(now)
  if (!s.days.includes(day)) s.days = [...s.days, day].slice(-60)
  const row: LiveRow = { ...j, chaos, seen: (old?.seen ?? 0) + 1, last: now }
  const rest = s.live.filter((_, i) => i !== at)
  rest.unshift(row)
  if (rest.length > LIVE_CAP) {
    // Agreeing rows go first: the review needs the differences.
    const keep = rest.filter(r => r.diff)
    const same = rest.filter(r => !r.diff)
    s.live = [...keep, ...same].slice(0, LIVE_CAP).sort((a, b) => b.last - a.last)
  } else {
    s.live = rest
  }
}

export function setMark (s: ShadowState, key: string, mark: Mark2 | null): void {
  // The same mark again takes it off.
  const rest = Object.fromEntries(Object.entries(s.marks).filter(([k]) => k !== key))
  s.marks = mark && s.marks[key] !== mark ? { ...rest, [key]: mark } : rest
}

export interface Checklist {
  days: { have: number, need: number, ok: boolean }
  // Live items worth an exalt or more that ours hides and NeverSink shows,
  // unless you marked ours right.
  valuableHidden: { count: number, ok: boolean }
  // Rows you marked NeverSink right that still disagree.
  nsRightOpen: { count: number, ok: boolean }
  agreePct: number | null
  ready: boolean
}

export const DAYS_NEEDED = 7

// `stillDiffers`: whether a row's key disagrees in the latest judging (live
// or sweep); a row that agrees now is closed, whatever its mark.
export function checklist (s: ShadowState, exalt: number | null, stillDiffers: (key: string) => boolean): Checklist {
  const valuable = s.live.filter(r => r.diff === 'oursHides' && s.marks[r.key] !== 'ours' &&
    exalt != null && exalt > 0 && r.chaos != null && r.chaos >= exalt).length
  const open = Object.entries(s.marks).filter(([k, m]) => m === 'ns' && stillDiffers(k)).length
  const days = { have: s.days.length, need: DAYS_NEEDED, ok: s.days.length >= DAYS_NEEDED }
  const valuableHidden = { count: valuable, ok: valuable === 0 }
  const nsRightOpen = { count: open, ok: open === 0 }
  return {
    days,
    valuableHidden,
    nsRightOpen,
    agreePct: s.judged ? Math.round(s.agreed / s.judged * 100) : null,
    ready: days.ok && valuableHidden.ok && nsRightOpen.ok
  }
}
