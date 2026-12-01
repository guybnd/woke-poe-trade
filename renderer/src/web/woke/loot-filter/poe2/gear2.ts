// PoE 2's Gear page (PoE 1's base ranks, in NeverSink's terms): NeverSink 2
// ranks rare bases in five tiers (`$type->rr $tier->t1_top` .. `t5_other`,
// jewellery in `rr->jewellery` t1..t4), each split by item level. A base's
// rank is the tier whose lists hold it; T5 is "the rest": NeverSink's T5
// steps take every rare not listed above, by class. You can give it another.
// The change is kept by base and written into every item-level step of that
// rank, so it carries to every strictness and NeverSink version.
import type { FilterBlock, FilterDoc } from '../parse'

// The groups that rank rare bases, and how a step names its rank.
const RANK_TYPES = ['rr', 'rr->jewellery', 'rr->jewelleryeg']
export const RANKS = [1, 2, 3, 4, 5] as const
// The rest: in no list (NeverSink's T5 steps take rares by class).
export const REST = 5

export function rankOfTier (tier: string | null | undefined): number | null {
  const m = /^t(\d)(?:_|$)/.exec(tier ?? '')
  return m ? Number(m[1]) : null
}

const isRankBlock = (b: FilterBlock) => b.type != null && RANK_TYPES.includes(b.type) && rankOfTier(b.tier) != null
const baseList = (b: FilterBlock) => b.conditions.find(c => c.key === 'BaseType' && c.op === '==')

// Base → rank (5: the rest).
export type GearRanks2 = Record<string, number>

const NAME = /^[A-Za-z' -]{2,60}$/

export function normalizeGearRanks2 (raw: unknown): GearRanks2 {
  const out: GearRanks2 = {}
  if (!raw || typeof raw !== 'object') return out
  for (const [k, v] of Object.entries(raw)) {
    if (NAME.test(k) && Number.isInteger(v) && (v as number) >= 1 && (v as number) <= 5) out[k] = v as number
  }
  return out
}

// Each base's rank (the best rank that lists it). Steps that are off at
// this strictness count too: a T5 base is still T5 at Very strict, where
// NeverSink has T4 and T5 off.
export function nsRanks (doc: FilterDoc): Map<string, number> {
  const out = new Map<string, number>()
  for (const b of doc.blocks) {
    if (!isRankBlock(b)) continue
    const r = rankOfTier(b.tier)!
    for (const v of baseList(b)?.values ?? []) {
      const was = out.get(v)
      if (was == null || r < was) out.set(v, r)
    }
  }
  return out
}

// Your ranks written into the doc: a base joins every live list of its rank
// in a group that ranks its kind, and leaves the others. Jewellery stays in
// the jewellery groups, the rest in `rr`. Mutates `doc` (a copy).
export function applyGearRanks (doc: FilterDoc, ranks: GearRanks2 | undefined, isJewellery: (base: string) => boolean): void {
  if (!ranks) return
  const entries = Object.entries(ranks)
  if (!entries.length) return
  for (const b of doc.blocks) {
    // Off steps too, so the rank still reads right where they are off.
    if (!isRankBlock(b)) continue
    const list = baseList(b)
    if (!list) continue
    const rank = rankOfTier(b.tier)!
    const forJewellery = b.type !== 'rr'
    let changed = false
    for (const [base, want] of entries) {
      if (isJewellery(base) !== forJewellery) continue
      const has = list.values.includes(base)
      if (want === rank && !has) { list.values = [...list.values, base].sort(); changed = true }
      if (want !== rank && has) { list.values = list.values.filter(v => v !== base); changed = true }
    }
    if (!changed) continue
    b.dirty = true
    // An empty list would be a broken rule.
    if (!list.values.length) b.disabled = true
  }
}

export const rankName = (r: number) => r >= REST ? 'T5 (rest)' : `T${r}`

// A base's rank in a doc: its list, else the rest.
export const rankIn = (ranks: Map<string, number>, base: string) => Math.min(REST, ranks.get(base) ?? REST)
