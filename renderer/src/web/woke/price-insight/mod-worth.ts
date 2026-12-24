// How much each mod on a rare is worth, and the "By value" roll ranges built
// from it: a rough guess from the known-valuable mod list and how well the mod
// rolled, so it never unticks a mod. Pure functions, no Vue or IO.

import type { FilterOrGroup, StatFilter } from '@/web/price-check/filters/interfaces'
import { isOpenBound } from './roll-presets'

export interface ModWorth {
  statRef: string
  /** Share of the item's price this mod explains, 0..1. */
  share: number
  /** share × the item's price, when the price is known. */
  chaos: number | null
}

export type WorthBand = 'carry' | 'adds'

// Threshold on share.
export const CARRY_SHARE = 0.25

export function worthBand (w: ModWorth): WorthBand {
  return w.share >= CARRY_SHARE ? 'carry' : 'adds'
}

function statList (stats: FilterOrGroup[]): StatFilter[] {
  // A local mod in a property total is worth what the total is: count it once.
  return stats.filter((f): f is StatFilter => !f.group && !f.hidden && !f.not && !f.inTotal)
}

function seedRank (statRef: string, seed: string[]): number {
  const t = statRef.toLowerCase()
  const idx = seed.findIndex(s => s.trim() !== '' && t.includes(s.trim().toLowerCase()))
  return idx === -1 ? -1 : seed.length - idx
}

export interface WorthInput {
  seed: string[]
  /** The item's price in chaos, to turn shares into chaos. */
  fair?: number | null
}

export function estimateWorth (stats: FilterOrGroup[], input: WorthInput): Map<string, ModWorth> {
  const list = statList(stats)
  const out = new Map<string, ModWorth>()
  const fair = input.fair ?? null
  const scores = list.map(s => {
    const rank = seedRank(s.statRef, input.seed)
    const roll = s.roll?.goodness ?? 0.5
    return rank >= 0 ? (1 + rank / input.seed.length) * (0.5 + roll) : 0.15 * (0.5 + roll)
  })
  const total = scores.reduce((a, b) => a + b, 0) || 1
  list.forEach((s, i) => {
    const share = scores[i] / total
    out.set(s.statRef, { statRef: s.statRef, share, chaos: fair != null ? share * fair : null })
  })
  return out
}

// How far "carry" mods drop the min below the item's roll, as a share of the
// distance down to the bottom of its tier.
const CARRY_SLACK = 0.3

function round (value: number, dp: boolean, method: (n: number) => number) {
  const k = dp ? 100 : 1
  return method(Math.round(value * k * 1e6) / 1e6) / k
}

export interface ValueChange {
  statRef: string
  band: WorthBand
  min: number | undefined
  max: number | undefined
}

/** What "By value" would do to each ticked mod. */
export function valueChanges (stats: FilterOrGroup[], worth: Map<string, ModWorth>): ValueChange[] {
  const out: ValueChange[] = []
  for (const s of statList(stats)) {
    if (s.disabled) continue
    const w = worth.get(s.statRef)
    if (!w) continue
    const band = worthBand(w)
    const roll = s.roll
    let min = roll && typeof roll.min === 'number' ? roll.min : undefined
    let max = roll && typeof roll.max === 'number' ? roll.max : undefined
    if (roll?.bounds && roll.better) {
      const b = roll.bounds
      if (band === 'carry' && (isOpenBound(b.min) || isOpenBound(b.max))) {
        // No tier to take slack from: this roll or better.
        if (roll.better === 1) { min = roll.value; max = undefined } else { min = undefined; max = roll.value }
      } else if (band === 'carry') {
        if (roll.better === 1) {
          min = Math.max(b.min, round(roll.value - (roll.value - b.min) * CARRY_SLACK, roll.dp, Math.floor))
          max = undefined
        } else {
          max = Math.min(b.max, round(roll.value + (b.max - roll.value) * CARRY_SLACK, roll.dp, Math.ceil))
          min = undefined
        }
      } else if (roll.better === 1) {
        min = isOpenBound(b.min) ? undefined : b.min; max = undefined
      } else {
        min = undefined; max = isOpenBound(b.max) ? undefined : b.max
      }
    }
    out.push({ statRef: s.statRef, band, min, max })
  }
  return out
}

export function applyValueChanges (stats: FilterOrGroup[], changes: ValueChange[]) {
  const byRef = new Map(changes.map(c => [c.statRef, c]))
  for (const s of statList(stats)) {
    const c = byRef.get(s.statRef)
    if (c && s.roll) {
      s.roll.min = c.min
      s.roll.max = c.max
    }
  }
}
