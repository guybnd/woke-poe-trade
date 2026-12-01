// Strictness by waystone tier in PoE 2 (Guy's pick, 2026-12-01): PoE 1's
// follow-my-maps ladder (../strictness.ts) with PoE 2's tiers, where tier 1
// is area level 65 and tier 16 is 80. Campaign zones never move it: only
// waystone maps go into the recent list, so the level you set for the acts
// stays until your first map.
import { clampLevel } from '../strictness'
import type { LadderStep, StrictnessAuto } from '../strictness'
import { poe2TierOf } from '../../poe2/area-rules'

export const TIER_1_LEVEL = 65

// Tier 1-10 Semi-strict, 11-15 Strict, 16+ Very strict.
export const DEFAULT_LADDER2: LadderStep[] = [
  { from: TIER_1_LEVEL, level: 2 },
  { from: TIER_1_LEVEL + 10, level: 3 },
  { from: TIER_1_LEVEL + 15, level: 4 }
]

export function defaultLadder2 (): LadderStep[] {
  return DEFAULT_LADDER2.map(s => ({ ...s }))
}

// A saved ladder, or the default if it's missing or broken.
export function normalizeAuto2 (raw: unknown): StrictnessAuto {
  const r = (raw && typeof raw === 'object' ? raw : {}) as Partial<StrictnessAuto>
  const ok = Array.isArray(r.ladder) && r.ladder.length === DEFAULT_LADDER2.length &&
    r.ladder.every(s => s && Number.isInteger(s.from) && s.from >= TIER_1_LEVEL && Number.isInteger(s.level))
  return {
    on: typeof r.on === 'boolean' ? r.on : true,
    paused: typeof r.paused === 'boolean' ? r.paused : false,
    ladder: ok ? r.ladder!.map(s => ({ from: s.from, level: clampLevel(s.level) })) : defaultLadder2()
  }
}

// A map's area level as a waystone tier, 1 to 16: corrupted and Delirium maps
// above area level 80 are still tier 16.
export const tierOfLevel = (level: number): number => poe2TierOf(level) ?? (level < TIER_1_LEVEL ? 1 : 16)

// "T1-T10", "T11-T15", "T16+" for the ladder's step i (sorted by tier).
export function tierBand (ladder: LadderStep[], i: number): string {
  const sorted = [...ladder].sort((a, b) => a.from - b.from)
  const tier = tierOfLevel
  const from = tier(sorted[i].from)
  const next = sorted[i + 1]
  if (!next) return `T${from}+`
  const to = tier(next.from) - 1
  return to <= from ? `T${from}` : `T${from}-T${to}`
}
