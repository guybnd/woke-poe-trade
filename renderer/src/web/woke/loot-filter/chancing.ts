// Chancing bases from today's prices (WOKEPOET-1045, Guy 2026-12-17): a
// normal base is worth chancing when the uniques a Chance Orb can make on it
// are worth `line` or more on average, each counted by how often it turns up
// (the Loot tab's drop weights; PoE 2 has none, so each counts the same).
// Chase uniques count here, unlike the Loot tab's average: they're the reason
// to chance (Mageblood on a Heavy Belt). Boss, league and recipe uniques
// never come from a Chance Orb, and uniques you left out of the average stay
// out. One rule replaces NeverSink's fixed chancing tiers in both games.
import type { FilterBlock, FilterDoc } from './parse'
import type { EconomyGroup, PriceLookup } from './economy'
import { DROP_WEIGHT, ECONOMY_GROUPS } from './economy'
import { addedBlock } from './rules'

export const CHANCING_TYPE = 'woke->chancing'
export const CHANCING_DIV = 2
// NeverSink's own chancing tiers ($type->chancing).
const NEVERSINK_TYPE = 'chancing'

export interface ChanceUnique { name: string, chaos: number, share: number }
export interface ChanceBase {
  base: string
  // The chance-weighted average, in the lookup's unit (chaos; exalts in PoE 2).
  avg: number
  // Each unique a Chance Orb can make on it, dearest first, with its share (0-1).
  uniques: ChanceUnique[]
}

const UNIQUES: EconomyGroup = ECONOMY_GROUPS.find(g => g.type === 'uniques')!
const NO_TIER_WEIGHT = 45
const weightOf = (tier: number | null) => tier == null ? NO_TIER_WEIGHT : DROP_WEIGHT[tier] ?? NO_TIER_WEIGHT

// One base's chancing worth from the Loot tab's lookup (its `drop` list), or
// null when no unique on it can come from a Chance Orb with a price.
export function chanceBase (lookup: PriceLookup, base: string): ChanceBase | null {
  const p = lookup(UNIQUES, base)
  if (!p?.drop || p.noWorld) return null
  const pool = p.drop.uniques.filter(u => !u.noDrop && !u.boss && !u.out && u.chaos > 0)
  if (!pool.length) return null
  const total = pool.reduce((n, u) => n + weightOf(u.tier), 0)
  const avg = pool.reduce((n, u) => n + weightOf(u.tier) * u.chaos, 0) / total
  const uniques = pool
    .map(u => ({ name: u.name, chaos: u.chaos, share: weightOf(u.tier) / total }))
    .sort((a, b) => b.chaos - a.chaos)
  return { base, avg, uniques }
}

// Runemastered and Runeforged bases only come as uniques (Guy 2026-12-18:
// "shouldn't have runeforged stuff"): a white one never drops to chance.
const RUNIC_BASE = /^(Runemastered|Runeforged) /
export const chanceableBase = (base: string) => !RUNIC_BASE.test(base)

// Every base with a chancing worth, dearest first.
export function chanceBases (lookup: PriceLookup, bases: Iterable<string>): ChanceBase[] {
  const out: ChanceBase[] = []
  for (const base of new Set(bases)) {
    if (!chanceableBase(base)) continue
    const c = chanceBase(lookup, base)
    if (c) out.push(c)
  }
  return out.sort((a, b) => b.avg - a.avg || a.base.localeCompare(b.base))
}

// The bases at the line or above. `line` is in the list's unit.
export function chancingPicks (list: readonly ChanceBase[], line: number): ChanceBase[] {
  return list.filter(c => c.avg >= line)
}

// What the rule shows: the bases at the line, less the ones you switched
// off, plus the ones under it you switched on (Guy 2026-12-18: "turn
// individually on off").
export function chancingShown (list: readonly ChanceBase[], line: number, pick: { off: readonly string[], extra: readonly string[] }): ChanceBase[] {
  const off = new Set(pick.off)
  const extra = new Set(pick.extra)
  return list.filter(c => c.avg >= line ? !off.has(c.base) : extra.has(c.base))
}

// The rule: plain, unmirrored, uncorrupted copies of the picked bases, in
// NeverSink's chancing green with its chancing sound (the store copies the
// pack sound into the filter folder when it saves).
export function chancingBlocks (picks: readonly ChanceBase[], lineText: string): FilterBlock[] {
  if (!picks.length) return []
  const b = addedBlock(CHANCING_TYPE, 'bases', `bases worth chancing: uniques on them average ${lineText} or more`, [
    { key: 'Mirrored', op: '', count: null, values: ['False'] },
    { key: 'Corrupted', op: '', count: null, values: ['False'] },
    { key: 'Rarity', op: '', count: null, values: ['Normal'] },
    { key: 'BaseType', op: '==', count: null, values: picks.map(c => c.base).sort((a, z) => a.localeCompare(z)) }
  ], 'Show', 'Chancing')
  b.actions = [
    { key: 'SetFontSize', args: ['40'] },
    { key: 'SetTextColor', args: ['255', '255', '255', '255'] },
    { key: 'SetBorderColor', args: ['0', '200', '80', '255'] },
    { key: 'SetBackgroundColor', args: ['0', '60', '25', '230'] },
    { key: 'CustomAlertSoundOptional', args: ['7chancing.mp3', '300'] },
    { key: 'PlayEffect', args: ['Green', 'Temp'] },
    { key: 'MinimapIcon', args: ['2', 'Green', 'Moon'] }
  ]
  return [b]
}

// NeverSink's fixed chancing tiers go: ours decide. Returns how many.
export function retireNeverSinkChancing (doc: FilterDoc): number {
  let n = 0
  for (const b of doc.blocks) {
    if (b.type !== NEVERSINK_TYPE || b.disabled) continue
    b.disabled = true
    b.dirty = true
    n++
  }
  return n
}
