// The session card's totals as two rows of tiles (Guy's pick s1 B,
// 2026-12-20): always the same ten, label over value, in the same places, so
// Profit and Per hour never move. A value the night hasn't got is null (the
// card draws a dash).
import { outOfMapsRows } from './story'
import type { NightStory } from './story'
import { HOUR_MS, MIN_NIGHT_RATE_MS, ratePerHour } from '../shared/per-hour'

export type NightTileKey = 'profit' | 'perHour' | 'perMap' | 'avgMap' | 'mapsPerHour' | 'out' | 'other' | 'afk' | 'break' | 'deaths'

export interface NightTile {
  key: NightTileKey
  label: string
  // Chaos for the money tiles, ms for the time tiles, a count otherwise.
  value: number | null
  kind: 'chaos' | 'signed' | 'duration' | 'clock' | 'count' | 'rate'
}

type Night = Pick<NightStory, 'maps' | 'mapMs' | 'otherMs' | 'hubMs' | 'afkMs' | 'longestBreakMs' | 'deathsAt'>

// `profit`: the night's profit in chaos, or null; `rateHours`: the hours the
// Per hour setting counts (under a quarter hour no rate is shown).
export function nightTiles (s: Night, profit: number | null, rateHours: number): NightTile[] {
  const maps = s.maps.length
  const rate = (amount: number) => ratePerHour(amount, rateHours * HOUR_MS, MIN_NIGHT_RATE_MS)
  const out = outOfMapsRows({ otherMs: s.otherMs, hubMs: s.hubMs })
  const other = out.find(r => r.label === 'Other')
  return [
    { key: 'profit', label: 'Profit', value: profit, kind: 'signed' },
    { key: 'perHour', label: 'Per hour', value: profit != null ? rate(profit) : null, kind: 'chaos' },
    { key: 'perMap', label: 'Per map', value: profit != null && maps ? profit / maps : null, kind: 'signed' },
    { key: 'avgMap', label: 'Avg map', value: maps ? s.mapMs / maps : null, kind: 'clock' },
    { key: 'mapsPerHour', label: 'Maps/h', value: maps ? rate(maps) : null, kind: 'rate' },
    // Hideout when it was recorded; older nights only know time out of maps.
    { key: 'out', label: out[0].label === 'Out of maps' ? 'Out of maps' : 'Hideout', value: out[0].ms, kind: 'duration' },
    { key: 'other', label: 'Other', value: other ? other.ms : null, kind: 'duration' },
    { key: 'afk', label: 'AFK', value: (s.afkMs ?? 0) >= 60_000 ? s.afkMs! : null, kind: 'duration' },
    { key: 'break', label: 'Break', value: s.longestBreakMs && s.longestBreakMs >= 60_000 ? s.longestBreakMs : null, kind: 'clock' },
    { key: 'deaths', label: 'Deaths', value: s.deathsAt.length, kind: 'count' }
  ]
}
