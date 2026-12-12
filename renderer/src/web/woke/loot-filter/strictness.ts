// NeverSink's seven strictness levels and the ladder that picks one from the
// area level of the maps you've been running.
import { isMapArea } from '../shared/map-areas'
import { actFromAreaId } from '../campaign/log-parse'
import { isPoe2Loot } from './loot-game'

export const LEVEL_NAMES = ['Soft', 'Regular', 'Semi-strict', 'Strict', 'Very strict', 'Uber strict', 'Uber plus']
// The #TYPE header each level has in a filter file (levelOf reads its digit).
export const LEVEL_IDS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
export const LEVEL_SHORT = ['So', 'R', 'SS', 'S', 'VS', 'U', 'U+']

export interface LadderStep {
  // From this area level up (68 = tier 1 maps, 83 = tier 16).
  from: number
  level: number
}

export interface StrictnessAuto {
  on: boolean
  // A manual step (hotkey or button) pauses the ladder until you resume it.
  paused: boolean
  ladder: LadderStep[]
}

// Acts Regular, T1-T10 Semi-strict, T11-T15 Strict, T16+ Very strict.
export const DEFAULT_LADDER: LadderStep[] = [
  { from: 1, level: 1 },
  { from: 68, level: 2 },
  { from: 78, level: 3 },
  { from: 83, level: 4 }
]

// PoE 2: waystone tier 1 is area level 65 and tier 16 is 80 (the old PoE 2
// editor's ladder, poe2/ladder2.ts): acts Regular, T1-T10 Semi-strict,
// T11-T15 Strict, T16+ Very strict.
export const POE2_TIER_1 = 65
export const DEFAULT_LADDER_POE2: LadderStep[] = [
  { from: 1, level: 1 },
  { from: POE2_TIER_1, level: 2 },
  { from: POE2_TIER_1 + 10, level: 3 },
  { from: POE2_TIER_1 + 15, level: 4 }
]

export function defaultStrictnessAuto (poe2 = isPoe2Loot()): StrictnessAuto {
  return { on: true, paused: false, ladder: (poe2 ? DEFAULT_LADDER_POE2 : DEFAULT_LADDER).map(s => ({ ...s })) }
}

// PoE 1's default ladder in a PoE 2 filter (a config made before PoE 2 had
// its own): PoE 2's default instead. A ladder you changed stays.
export function ladderForGame (ladder: LadderStep[], poe2: boolean): LadderStep[] {
  const same = (a: LadderStep[], b: LadderStep[]) => a.length === b.length && a.every((s, i) => s.from === b[i].from && s.level === b[i].level)
  return poe2 && same(ladder, DEFAULT_LADDER) ? DEFAULT_LADDER_POE2.map(s => ({ ...s })) : ladder
}

export function levelForArea (ladder: LadderStep[], areaLevel: number): number {
  let level = ladder[0]?.level ?? 1
  for (const step of [...ladder].sort((a, b) => a.from - b.from)) {
    if (areaLevel >= step.from) level = step.level
  }
  return level
}

// The ladder step a level range covers, as maps players say it.
export function stepLabel (ladder: LadderStep[], i: number): string {
  const sorted = [...ladder].sort((a, b) => a.from - b.from)
  const from = sorted[i].from
  const to = sorted[i + 1] ? sorted[i + 1].from - 1 : null
  const first = isPoe2Loot() ? POE2_TIER_1 : 68
  const tier = (area: number) => Math.min(16, area - first + 1)
  if (from < first) return 'Acts'
  if (to == null) return `T${tier(from)}+`
  return tier(from) === tier(to) ? `T${tier(from)}` : `T${tier(from)}-T${tier(to)}`
}

// Recent map area levels decide the ladder step: the highest of the last
// few, so one low map (a side quest, a lab) doesn't drop the filter back.
export const RECENT_MAPS = 3

// Zones whose level picks the step: maps and the campaign. The lab, boss
// arenas, Delve, Heist and map side areas run at their own level, so an Uber
// Lab (83) between T5 maps must not jump the filter to Very strict.
// PoE 2's campaign zones are G<act>_<zone> (G1_4 Grelwood); its interludes P<n>_.
export function ladderZone (areaId: string): boolean {
  return isMapArea(areaId) || actFromAreaId(areaId) != null || (isPoe2Loot() && /^[GP]\d+_\d/.test(areaId))
}

export function pushArea (recent: number[], areaLevel: number): number[] {
  return [...recent, areaLevel].slice(-RECENT_MAPS)
}

export function ladderTarget (auto: StrictnessAuto, recent: number[]): number | null {
  if (!auto.on || auto.paused || !recent.length) return null
  return levelForArea(auto.ladder, Math.max(...recent))
}

export function clampLevel (n: number): number {
  return Math.max(0, Math.min(LEVEL_NAMES.length - 1, Math.round(n)))
}
