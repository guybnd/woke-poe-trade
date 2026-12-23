// "5 min. ago", "2 days ago": how long before now a moment is, in the largest
// whole unit. Years, months and days are the calendar's, so a month is a month
// whatever its length, and a clock change doesn't cut a day short.
type Unit = 'year' | 'month' | 'day' | 'hour' | 'minute' | 'second'
const SHORT: Record<Unit, string> = { year: 'yr.', month: 'mo.', day: 'day', hour: 'hr.', minute: 'min.', second: 'sec.' }
const MS = { hour: 3_600_000, minute: 60_000, second: 1000 }

/** The same clock time some months or days later; a day the month lacks is its last. */
function later (from: Date, months: number, days: number): Date {
  const out = new Date(from)
  out.setDate(1)
  out.setMonth(from.getMonth() + months)
  const last = new Date(out.getFullYear(), out.getMonth() + 1, 0).getDate()
  out.setDate(Math.min(from.getDate(), last) + days)
  return out
}

/** How many whole months or days fit between two moments. */
function whole (from: Date, to: Date, unit: 'month' | 'day'): number {
  const at = (n: number) => unit === 'month' ? later(from, n, 0) : later(from, 0, n)
  let n = unit === 'month'
    ? (to.getFullYear() - from.getFullYear()) * 12 + to.getMonth() - from.getMonth()
    : Math.round((to.getTime() - from.getTime()) / 86_400_000)
  while (n > 0 && at(n) > to) n--
  while (at(n + 1) <= to) n++
  return n
}

function largest (from: Date, to: Date): [number, Unit] {
  const months = whole(from, to, 'month')
  if (months >= 12) return [Math.trunc(months / 12), 'year']
  if (months) return [months, 'month']
  const days = whole(from, to, 'day')
  if (days) return [days, 'day']
  const ms = to.getTime() - from.getTime()
  for (const unit of ['hour', 'minute'] as const) if (ms >= MS[unit]) return [Math.trunc(ms / MS[unit]), unit]
  return [Math.trunc(ms / MS.second), 'second']
}

/**
 * @param when an ISO text or a timestamp
 * @returns null for something that is no date
 */
export function relativeTime (when: string | number, style: 'short' | 'long' = 'long', now = Date.now(), locale = Intl.DateTimeFormat().resolvedOptions().locale): string | null {
  const date = new Date(when)
  if (isNaN(date.getTime())) return null
  const ahead = date.getTime() > now
  const [n, unit] = ahead ? largest(new Date(now), date) : largest(date, new Date(now))
  if (!/^en\b/i.test(locale)) return new Intl.RelativeTimeFormat(locale, { style }).format(ahead ? n : -n, unit)
  // The short words by hand: "yr" has its dot in some English locales only.
  const word = style === 'short' && unit !== 'day' ? SHORT[unit] : n === 1 ? unit : `${unit}s`
  return ahead ? `in ${n} ${word}` : `${n} ${word} ago`
}
