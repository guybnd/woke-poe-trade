// How the Deaths list draws: one pip for how sure a death's mods are, day
// headings like Map history, and the Mods you die to counts and usual-rate tick.
import { dayLabel, dayStart } from '../session-story/history-days'
import type { DeathRecord, RunRecord } from './death-log'

// full: the map's own mods (read from screen, or the one check that fits).
// half: likely (several fit, or matched by tier). none: not known.
export type PipLevel = 'full' | 'half' | 'none'

// A check matched by tier alone (the copied map had no area name).
export function byTierTip (poe2: boolean): string {
  return poe2
    ? "A waystone doesn't name its map: these are the mods of the last waystone of this tier you checked"
    : 'Your copied map had no area name: these are the mods of the last map of this tier you checked'
}

// The pip and the words its tip says. Null for a death outside a map (no pip).
export function modPip (run: RunRecord | null, inMap: boolean, poe2: boolean): { level: PipLevel, tip: string } | null {
  if (!inMap) return null
  if (run?.match === 'screen') return { level: 'full', tip: 'From screen: read from the game\'s mod list in this map' }
  if (run?.match === 'exact' && !run.byTier) return { level: 'full', tip: 'Exact: the one check that fits this map' }
  if (run?.byTier) return { level: 'half', tip: `Likely. ${byTierTip(poe2)}` }
  if (run?.match === 'likely') {
    const n = run.candidates ?? 1
    return { level: 'half', tip: n > 1 ? `Likely, 1 of ${n} ${poe2 ? 'waystones' : 'maps'} that fit` : 'Likely: checked a while before' }
  }
  return { level: 'none', tip: 'Mods unknown' }
}

export interface DeathDay {
  key: string
  // Local midnight.
  at: number
  title: string
  date: string
  // Deaths that day, all of them (not only the ones drawn).
  deaths: number
  rows: DeathRecord[]
}

// `rows` newest first, as drawn; `all` what the day counts add up (the
// character filter, before paging).
export function deathDays (rows: readonly DeathRecord[], all: readonly DeathRecord[], now = Date.now()): DeathDay[] {
  const counts = new Map<number, number>()
  for (const d of all) {
    const at = dayStart(d.at)
    counts.set(at, (counts.get(at) ?? 0) + 1)
  }
  const days: DeathDay[] = []
  for (const d of rows) {
    const at = dayStart(d.at)
    let day = days[days.length - 1]
    if (!day || day.at !== at) {
      const label = dayLabel(at, now)
      day = { key: `day:${at}`, at, title: label.title, date: label.date, deaths: counts.get(at) ?? 0, rows: [] }
      days.push(day)
    }
    day.rows.push(d)
  }
  return days
}

// "3 / 5 maps" (PoE 2: waystones).
export function modCountText (deaths: number, maps: number, noun = 'map'): string {
  return `${deaths} / ${maps} ${maps === 1 ? noun : `${noun}s`}`
}

// Bar positions in percent: 100% is one death per map.
export function barPercent (rate: number): number {
  return Math.max(0, Math.min(100, rate * 100))
}

// The PoE 2 price check key as the player set it: hold key + key, or
// the key whose window stays open. Null when neither is set.
export function priceCheckKey (w: { hotkey?: string | null, hotkeyHold?: string, hotkeyLocked?: string | null } | null | undefined): string | null {
  if (!w?.hotkey) return w?.hotkeyLocked ?? null
  return `${w.hotkeyHold || 'Ctrl'} + ${w.hotkey}`
}
