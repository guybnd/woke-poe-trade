// What a price did over the last days, by the days there really is a price
// of. A day without one is left out, never drawn as if nothing had moved.
// Pure and tiny, so startup windows (the tooltip) can use it.

// A price's line, % change since its first priced day, one value a day, today
// last. `judged`: PoE 2 only, where the line is the app's own daily record:
// which of the last 7 recorded days it was priced on (background/poe2/
// price-days.ts judgedDays).
export interface PriceLine {
  graph?: unknown
  judged?: unknown
}

export interface Past {
  // Oldest first, today last. Fewer than two: nothing to draw.
  days: Array<{ ago: number, chaos: number }>
  // From the first of them to today, in %. Null: not known.
  change: number | null
  // How many days the change is over: fewer than asked for when the prices
  // don't go back that far.
  covers: number
}

export const GRAPH_DAYS = 7
// The 7 prices are 6 days apart and called a week, as poe.ninja does.
export const WEEK = GRAPH_DAYS - 1

const part = (v: unknown): number | null => typeof v === 'number' && Number.isFinite(v) && 1 + v / 100 > 0 ? 1 + v / 100 : null

const ownDays = (r: unknown): number[] | null => Array.isArray(r) && r.length === GRAPH_DAYS ? r as number[] : null

// The last `span` days of a price's line, today at `chaos`.
export function pastOf (chaos: number, line: PriceLine, span = WEEK): Past {
  const graph: unknown[] = Array.isArray(line.graph) ? line.graph : []
  const tail = graph.slice(-(span + 1))
  const last = tail.length - 1
  const today = part(tail[last])
  if (today == null) return { days: [], change: null, covers: 0 }
  const days = tail.flatMap((v, i) => {
    const p = part(v)
    return p == null ? [] : [{ ago: last - i, chaos: chaos * p / today }]
  })
  const covers = days[0].ago
  const own = ownDays(line.judged) != null
  // poe.ninja's all zeros is its "Not enough data"; in the app's own record
  // zeros are a price that held.
  const told = own || graph.some(v => typeof v === 'number' && v !== 0)
  const first = tail[last - covers] as number
  // A line that starts above or below 0 is % from a price older than any it
  // shows (poe.ninja only): its last value is still the week's change.
  if (!own && span >= WEEK && first !== 0) return { days, change: told ? tail[last] as number : null, covers: WEEK }
  if (!covers || !told) return { days, change: null, covers }
  return { days, change: first === 0 ? tail[last] as number : (today / part(first)! - 1) * 100, covers }
}

// "3 days", "1 day"; a whole week's line is "7 days".
export function daysText (covers: number): string {
  return covers >= WEEK ? '7 days' : covers === 1 ? '1 day' : `${covers} days`
}

// "3d"; a whole week's line is "7d".
export function daysShort (covers: number): string {
  return covers >= WEEK ? '7d' : `${covers}d`
}

// The line to judge a price by (thin, priced only today), not to show: in the
// app's PoE 2 record the days it ran on stand side by side. Else every price
// would look new in the record's first week, or after a break. Only which days
// have a price counts there; PoE 2's prices aren't judged by their steps.
export function judgedGraph (line: PriceLine): unknown {
  const days = ownDays(line.judged)
  return days ? days.map(had => had ? 0 : null) : line.graph
}
