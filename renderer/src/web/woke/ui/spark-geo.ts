// Where a small price line's points and patch marks go. With `times` (one per
// value, oldest first) both are placed by time, so a gap in the data (a day
// without a price, a snapshot the app didn't take) stays a gap and a mark
// lands between the right two points. Without times the points are spaced
// evenly and no mark is drawn: its place on the line would be a guess.

export interface SparkMarkIn { at: number }

function byTime (values: number[], times: number[] | null | undefined): times is number[] {
  if (!times || times.length !== values.length || times.length < 2) return false
  for (let i = 1; i < times.length; i++) if (!(times[i] >= times[i - 1])) return false
  return times[times.length - 1] > times[0]
}

export function sparkCoords (values: number[], times: number[] | null | undefined, width: number, height: number, pad = 2): Array<[number, number]> {
  if (values.length < 2) return []
  const min = Math.min(...values)
  const span = (Math.max(...values) - min) || 1
  const inner = width - pad * 2
  const timed = byTime(values, times)
  const t0 = timed ? times[0] : 0
  const tSpan = timed ? times[times.length - 1] - t0 : 1
  return values.map((n, i) => [
    pad + (timed ? (times[i] - t0) / tSpan : i / (values.length - 1)) * inner,
    height - 3 - (n - min) / span * (height - 6)
  ])
}

// Marks strictly after the first value and up to the last, at their time.
export function sparkMarks<M extends SparkMarkIn> (values: number[], times: number[] | null | undefined, marks: readonly M[], width: number, pad = 2): Array<M & { x: number }> {
  if (!byTime(values, times) || !marks.length) return []
  const t0 = times[0]
  const t1 = times[times.length - 1]
  return marks.filter(m => m.at > t0 && m.at <= t1)
    .map(m => ({ ...m, x: pad + (m.at - t0) / (t1 - t0) * (width - pad * 2) }))
}
