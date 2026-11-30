// The run timer's Ctrl+Space card for PoE 2 (the provider is run-timer.ts): type "run", "timer", "pb" or
// "splits" and get this run's time, your PoE 2 personal best and its act and
// interlude splits, from the timer window's PoE 2 runs (campaign/run-timer.ts
// timerStore). Kept apart from the provider so tests need no app config.
import { formatClock } from '../../ui/format'
import { RUN_TIMER_TYPE, formatDelta, headlineDelta, runElapsed, timerStore, type RunTimerWidget } from '../../campaign/run-timer'
import { CHAPTERS, chapterLabel, comparisonRun, personalBest, runTotal, segmentMs, splitRows, sumOfBest } from '../../poe2/run-timer'
import type { LookupCard, LookupRow } from '../lookups/types'

export const RUN_TIMER_GROUP = 'Run timer'

// The query is the start of one of these ("tim", "run t", "pb"); 2 letters at least.
const WORDS = ['run timer', 'timer', 'pb', 'personal best', 'splits', 'sum of best', 'speedrun', 'campaign timer']

export function matchesRunTimer (query: string): boolean {
  const q = query.trim().toLowerCase()
  if (q.length < 2) return false
  return WORDS.some(w => w.startsWith(q))
}

export function runTimerCard (w: RunTimerWidget, now: number): LookupCard | null {
  const st = timerStore(w)
  if (!st) return null
  const run = st.run
  const pb = personalBest(st.history)
  const pbTotal = pb ? runTotal(pb) : null
  const sob = sumOfBest(st.history)
  const rows: LookupRow[] = []
  let sub: string
  if (run && !run.finished) {
    const total = runElapsed(run, now)
    const delta = headlineDelta(splitRows(run, comparisonRun(st), st.history, now))
    rows.push({ label: `Run · ${chapterLabel(run.act)}${run.zone ? ` · ${run.zone}` : ''}`, value: formatClock(total) })
    if (delta != null) rows.push({ label: 'vs PB', value: formatDelta(delta) })
    if (run.runningSince == null) rows.push({ label: 'Paused', dim: true })
    sub = `Run ${formatClock(total)} · ${chapterLabel(run.act)}`
  } else {
    sub = pbTotal != null ? `PB ${formatClock(pbTotal)}` : 'No run yet · starts on The Riverbank'
  }
  if (pbTotal != null) rows.push({ label: `PB${pb!.charName ? ` · ${pb!.charName}` : ''}`, value: formatClock(pbTotal) })
  if (sob != null) rows.push({ label: 'Sum of best', value: formatClock(sob) })
  rows.push({ label: 'Saved PoE 2 runs', value: String(st.history.length), dim: true })
  const sections: LookupCard['sections'] = [{ rows }]
  if (pb) {
    const order = [...pb.splits.map(s => s.act), ...CHAPTERS.filter(c => !pb.splits.some(s => s.act === c))]
    sections.push({
      label: 'PB splits',
      table: {
        head: ['', 'Time', 'Total'],
        rows: order.map(ch => {
          const s = pb.splits.find(x => x.act === ch)
          const seg = segmentMs(pb, ch)
          return { cells: [chapterLabel(ch), seg != null ? formatClock(seg) : '—', s ? formatClock(s.totalMs) : '—'] }
        })
      }
    })
  }
  return {
    id: 'poe2-run-timer',
    group: RUN_TIMER_GROUP,
    name: 'Run timer',
    sub,
    icon: 'fas fa-stopwatch',
    sections,
    actions: [{ label: 'Open the run timer', tool: RUN_TIMER_TYPE }]
  }
}
