// "5 min. ago", "2 days ago": how long before now a moment is, in the largest
// whole unit. Years, months and days are the calendar's, so a month is a month
// whatever its length, and a clock change doesn't cut a day short.
type Unit = 'year' | 'month' | 'day' | 'hour' | 'minute' | 'second'
const MS = { hour: 3_600_000, minute: 60_000, second: 1000 }

/** The same clock time some months or days later; a day the month lacks is its last. */
function later (from: Date, months: number, days: number): Date {
  const y = from.getFullYear()
  const m = from.getMonth() + months
  const last = new Date(y, m + 1, 0).getDate()
  // Made in one go: a stop on the way (the 1st) could be the day the clocks change.
  return new Date(y, m, Math.min(from.getDate(), last) + days, from.getHours(), from.getMinutes(), from.getSeconds(), from.getMilliseconds())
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
  return new Intl.RelativeTimeFormat(locale, { style }).format(ahead ? n : -n, unit)
}
