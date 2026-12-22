// The Price updates tab's log of price moves (Guy's picks, 2026-12-22): every
// item the filter moved to another step by its price, by itself or because
// you pressed Apply, and every move you kept where it was. One small file per
// day, read only when you open that day, and one index of how many moved each
// day, kept for the whole league.
//
// <userData>/woke-docs/loot-filter/move-log.json        the index
// <userData>/woke-docs/loot-filter/move-log-<day>.json  one day, by league
// (PoE 2's under loot-filter-poe2.)
import { shallowRef } from 'vue'

export type MoveWho = 'auto' | 'you' | 'kept'

// One logged move. Prices are what the filter counts in (chaos each, before
// your bias), the same numbers as the Loot tab's rows.
export interface LoggedMove {
  // holdKey, name, Loot tab section.
  k: string
  n: string
  c: string
  // The step one of it showed at, and the one it moved to (or would have,
  // on a Keep). 0 Hidden .. 5 Tink.
  f: number
  t: number
  // The price it counted at, and the new one.
  a: number
  b: number
  w: MoveWho
  // When (ms).
  at: number
}

// A day's counts: up, down, kept.
export type DayCount = [number, number, number]
export interface MoveIndex { v: 1, leagues: Record<string, Record<string, DayCount>> }

export const MOVE_LOG_KEY = 'move-log'
// Days kept in the index per league: a long league and some.
export const LOG_DAYS = 200

// The local day a time falls on: 2026-12-22.
export function dayOf (at: number): string {
  const d = new Date(at)
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`
}
export const dayKey = (day: string) => `${MOVE_LOG_KEY}-${day}`

export function normalizeIndex (x: unknown): MoveIndex {
  const out: MoveIndex = { v: 1, leagues: {} }
  const leagues = (x as { leagues?: unknown } | null)?.leagues
  if (!leagues || typeof leagues !== 'object') return out
  for (const [league, days] of Object.entries(leagues)) {
    if (!days || typeof days !== 'object') continue
    const keep: Record<string, DayCount> = {}
    for (const [day, n] of Object.entries(days)) {
      if (/^\d{4}-\d\d-\d\d$/.test(day) && Array.isArray(n) && n.length === 3 && n.every(v => Number.isInteger(v) && v >= 0)) keep[day] = n as DayCount
    }
    out.leagues[league] = keep
  }
  return out
}

export function isLogged (x: unknown): x is LoggedMove {
  const m = x as LoggedMove
  return m != null && typeof m === 'object' && typeof m.k === 'string' && typeof m.n === 'string' && typeof m.c === 'string' &&
    Number.isFinite(m.f) && Number.isFinite(m.t) && Number.isFinite(m.a) && Number.isFinite(m.b) && Number.isFinite(m.at) &&
    (m.w === 'auto' || m.w === 'you' || m.w === 'kept')
}

export function countOf (moves: readonly LoggedMove[]): DayCount {
  let up = 0
  let down = 0
  let kept = 0
  for (const m of moves) {
    if (m.w === 'kept') kept++
    else if (m.t > m.f) up++
    else down++
  }
  return [up, down, kept]
}

// The index with a day's new counts; the oldest days past LOG_DAYS go.
export function withDay (index: MoveIndex, league: string, day: string, count: DayCount): MoveIndex {
  const all = Object.entries({ ...index.leagues[league], [day]: count }).sort((a, b) => a[0].localeCompare(b[0]))
  const days = Object.fromEntries(all.slice(Math.max(0, all.length - LOG_DAYS)))
  return { v: 1, leagues: { ...index.leagues, [league]: days } }
}

type Request = (op: string, args: Record<string, unknown>) => Promise<unknown>

// The log for one game's filter (`collection`). Nothing is read until the tab
// asks for the days, or a move is logged.
export function useMoveLog (collection: () => string, request: Request) {
  const index = shallowRef<MoveIndex | null>(null)
  let indexRead: Promise<void> | null = null
  // Days read this run, by collection and day: { league: moves }.
  const days = new Map<string, Record<string, LoggedMove[]>>()
  let queue: Promise<unknown> = Promise.resolve()
  const run = <T>(fn: () => Promise<T>): Promise<T> => { const p = queue.catch(() => {}).then(fn); queue = p; return p }
  let readFor = ''
  // The index as last written (or read): which days still have files.
  let saved: MoveIndex = { v: 1, leagues: {} }

  // A read that fails (not a missing file: that reads as null) is tried
  // again next time, and nothing is written over a file not read: the strict
  // read throws on a locked or broken file where doc-get reads it as empty.
  function loadIndex (): Promise<void> {
    // Another game's filter: its own files.
    if (readFor !== collection()) { readFor = collection(); indexRead = null; index.value = null }
    indexRead ??= (request('doc-get-strict', { collection: readFor, key: MOVE_LOG_KEY }) as Promise<unknown>)
      .then(v => { index.value = normalizeIndex(v); saved = index.value }, e => { indexRead = null; throw e })
    return indexRead
  }

  // One read per day at a time, shared.
  const reading = new Map<string, Promise<Record<string, LoggedMove[]>>>()
  function readDay (day: string): Promise<Record<string, LoggedMove[]>> {
    const id = `${collection()}|${day}`
    const had = days.get(id)
    if (had) return Promise.resolve(had)
    let p = reading.get(id)
    if (!p) {
      p = (request('doc-get-strict', { collection: collection(), key: dayKey(day) }) as Promise<unknown>).then(raw => {
        const out: Record<string, LoggedMove[]> = {}
        if (raw && typeof raw === 'object') {
          for (const [league, list] of Object.entries(raw)) if (Array.isArray(list)) out[league] = list.filter(isLogged)
        }
        if (!days.has(id)) days.set(id, out)
        return days.get(id)!
      }).finally(() => { reading.delete(id) })
      reading.set(id, p)
    }
    return p
  }

  // A day's moves in a league, newest first. Read in turn with the writes.
  function loadDay (league: string, day: string): Promise<LoggedMove[]> {
    return run(async () => [...((await readDay(day))[league] ?? [])].reverse()).catch(() => [])
  }

  // Adds moves to their days' files and the index, one write at a time.
  function append (league: string, moves: readonly LoggedMove[]): Promise<void> {
    if (!moves.length) return Promise.resolve()
    return run(async () => {
      await loadIndex()
      const byDay = new Map<string, LoggedMove[]>()
      for (const m of moves) {
        const day = dayOf(m.at)
        byDay.set(day, [...(byDay.get(day) ?? []), m])
      }
      for (const [day, list] of byDay) {
        const d = { ...await readDay(day) }
        const had = d[league] ?? []
        // A move made again after a quit before its hold was saved: logged once.
        const last = new Map(had.map(m => [m.k, m]))
        const fresh = list.filter(m => { const l = last.get(m.k); return !(m.w === 'auto' && l?.w === 'auto' && l.f === m.f && l.t === m.t) })
        if (!fresh.length) continue
        d[league] = [...had, ...fresh]
        days.set(`${collection()}|${day}`, d)
        await request('doc-put', { collection: collection(), key: dayKey(day), value: d })
        index.value = withDay(index.value ?? { v: 1, leagues: {} }, league, day, countOf(d[league]))
      }
      await commit(league)
    }).catch(() => {})
  }

  // Days past LOG_DAYS (Guy picked Fix, 22 Dec): this league's moves leave
  // that day's file, and a file no league lists any more is deleted. Then the
  // index is written. Judged against the index as last written, so a prune
  // that failed is tried again next time.
  async function commit (league: string) {
    const now = index.value ?? { v: 1, leagues: {} }
    const kept = now.leagues[league] ?? {}
    for (const day of Object.keys(saved.leagues[league] ?? {}).filter(d => !(d in kept))) {
      const id = `${collection()}|${day}`
      if (!Object.values(now.leagues).some(l => day in l)) {
        days.delete(id)
        await request('doc-delete', { collection: collection(), key: dayKey(day) })
        continue
      }
      const d = Object.fromEntries(Object.entries(await readDay(day)).filter(([l]) => l !== league))
      await request('doc-put', { collection: collection(), key: dayKey(day), value: d })
      days.set(id, d)
    }
    await request('doc-put', { collection: collection(), key: MOVE_LOG_KEY, value: now })
    saved = now
  }

  // Takes moves back out (Undo of an answer): by item and time.
  function remove (league: string, moves: readonly LoggedMove[]): Promise<void> {
    if (!moves.length) return Promise.resolve()
    return run(async () => {
      await loadIndex()
      const drop = new Set(moves.map(m => `${m.k}|${m.at}|${m.w}`))
      for (const day of new Set(moves.map(m => dayOf(m.at)))) {
        const d = { ...await readDay(day) }
        d[league] = (d[league] ?? []).filter(m => !drop.has(`${m.k}|${m.at}|${m.w}`))
        days.set(`${collection()}|${day}`, d)
        await request('doc-put', { collection: collection(), key: dayKey(day), value: d })
        index.value = withDay(index.value ?? { v: 1, leagues: {} }, league, day, countOf(d[league]))
      }
      await commit(league)
    }).catch(() => {})
  }

  // The days of a league with moves, newest first.
  function daysOf (league: string | null | undefined): Array<{ day: string, count: DayCount }> {
    if (!league || !index.value) return []
    return Object.entries(index.value.leagues[league] ?? {}).filter(([, n]) => n[0] + n[1] + n[2] > 0).sort((a, b) => b[0].localeCompare(a[0])).map(([day, count]) => ({ day, count }))
  }

  return { index, loadIndex, loadDay, append, remove, daysOf }
}
