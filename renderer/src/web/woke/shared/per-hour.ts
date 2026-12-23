// The one "per hour" sum, and the time a run's counts. Every tool rates
// through here; what differs is how much time each needs first, named below.
// Pure and light: some of its callers are in startup JS.
import { countedMs } from './rate-time'
import type { RateTime, TimeSplit } from './rate-time'

export const HOUR_MS = 3_600_000

// Less time than this gives no rate (too noisy).
// Net worth's windows and runs, and the glance bar.
export const MIN_RATE_MS = 10 * 60_000
// The session card's tiles and the session answers in Ctrl+Space.
export const MIN_NIGHT_RATE_MS = 15 * 60_000
// One stash read in Map history.
export const MIN_READ_RATE_MS = 5 * 60_000
// Session analytics: more than a minute.
export const MIN_ANALYTICS_RATE_MS = 60_001

// `amount` (chaos, or maps) per hour over `ms`; null under `minMs`.
export function ratePerHour (amount: number, ms: number, minMs: number): number | null {
  return ms >= minMs ? amount / (ms / HOUR_MS) : null
}

// A crafting session's hideout time is its play, so Play counts it.
export function craftTime (time: RateTime, craft: boolean): RateTime {
  return craft && time === 'play' ? 'hub' : time
}

// The time a run is rated over, by the Per hour setting (rate-time.ts).
// `split`: where its time went; null without Client.txt, and then the clock
// (`clockMs`) is all there is. A split with no zone time at all (a Client.txt
// with nothing written in the run) counts as none.
export function countedOrClock (split: TimeSplit | null | undefined, clockMs: number, time: RateTime, craft = false): number {
  const known = split && split.map + split.play + split.hub > 0 ? split : null
  const t = craftTime(time, craft)
  return known && t !== 'all' ? countedMs(known, t) : clockMs
}
