// PoE 1 challenge leagues and when they opened (ms, UTC), oldest first. GGG's
// league list names only the leagues running now, so the past ones are a
// table here (dates from poewiki's events table). Add each new league: until
// then a new league still finds the newest one here as its last league.
// Read by "same day, last league" on the price history chart (WOKEPOET-912).
// PoE 2 has its own table (background/poe2/league-dates.ts POE2_LEAGUES).

export interface LeagueDates { name: string, start: number }

export const POE1_LEAGUES: readonly LeagueDates[] = [
  { name: 'Keepers', start: Date.UTC(2025, 9, 31, 19) },
  { name: 'Mirage', start: Date.UTC(2026, 2, 6, 19) },
  { name: 'Allflame', start: Date.UTC(2026, 6, 24, 18) },
  { name: 'Covens', start: Date.UTC(2026, 10, 13, 19) }
]

export const DAY_MS = 24 * 60 * 60 * 1000

/** The league's day number at `ts`: its first 24 hours are day 1. */
export function leagueDay (start: number, ts: number): number {
  return Math.floor((ts - start) / DAY_MS) + 1
}

export interface LastLeague {
  /** poe.ninja's name for it ("Allflame", "Hardcore Allflame"). */
  league: string
  start: number
  /** When the league you play opened. */
  thisStart: number
}

// Permanent leagues, and leagues with no poe.ninja economy of their own.
const NO_LAST = /^(Standard|Hardcore|Solo Self-Found|Hardcore SSF)$|Ruthless|SSF|\(PL\d+\)$/
// A league missing from the table counts as the next challenge league only
// this long after the table's newest one opened: challenge leagues run 3+
// months, so an event league started meanwhile doesn't pass.
export const NEXT_LEAGUE_GAP_MS = 12 * 7 * DAY_MS

/**
 * The league before `league`, in the same mode (softcore or Hardcore), or
 * null (Standard, Hardcore, Ruthless, SSF, private and event leagues, the
 * oldest one in the table). `startedAt` is GGG's start date for `league`
 * itself (not the picked league's), when the league list gave one.
 * `hcPrefix`: how poe.ninja names the Hardcore one ("HC " in PoE 2).
 */
export function lastLeagueOf (league: string | null | undefined, startedAt: number | null, table: readonly LeagueDates[] = POE1_LEAGUES, hcPrefix = 'Hardcore '): LastLeague | null {
  if (!league || !table.length || NO_LAST.test(league)) return null
  const hc = /^(Hardcore|HC) (.+)$/.exec(league)
  const base = hc ? hc[2] : league
  const prefix = hc ? hcPrefix : ''
  const i = table.findIndex(l => l.name === base)
  if (i > 0) return { league: prefix + table[i - 1].name, start: table[i - 1].start, thisStart: startedAt ?? table[i].start }
  if (i === 0) return null
  // A league newer than the table: the table's newest is its last league.
  const newest = table[table.length - 1]
  if (startedAt != null && startedAt > newest.start + NEXT_LEAGUE_GAP_MS) return { league: prefix + newest.name, start: newest.start, thisStart: startedAt }
  return null
}
