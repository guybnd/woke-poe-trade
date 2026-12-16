// woke: which mods a rare's price check ticks from the start (Guy, 2026-12-16).
// Tier alone ticked T1 accuracy or stun recovery over a T3 life roll, so each
// kind of gear has a list (wanted-mods-data.ts, tuned on a pick page): wanted
// mods go first, never mods are never ticked, and the rest are ranked by how
// rare they spawn. The price check's right-click Always / Never tick
// (price-insight/tick-prefs.ts) beats the list, and the setting can turn
// auto-ticking on rares off.
import { ItemCategory, ParsedItem } from '@/parser'
import { AppConfig } from '@/web/Config'
import type { PriceCheckWidget } from '@/web/overlay/widgets'
import { isPoe2Data } from '@/assets/data'
import type { StatFilter } from './interfaces'
import { WANTED_MODS } from './wanted-mods-data'

export interface WantedModList {
  wanted: string[]
  never: string[]
  // Spawn weight share in %, by stat text.
  share: Record<string, number>
}
export type WantedModTable = Record<'poe1' | 'poe2', Record<string, WantedModList>>

export type RareAutoTick = 'wanted' | 'off'

const ATTACK_WEAPONS = [
  ItemCategory.Claw, ItemCategory.Dagger, ItemCategory.OneHandedAxe, ItemCategory.OneHandedMace,
  ItemCategory.OneHandedSword, ItemCategory.TwoHandedAxe, ItemCategory.TwoHandedMace,
  ItemCategory.TwoHandedSword, ItemCategory.Warstaff, ItemCategory.Bow, ItemCategory.Spear,
  ItemCategory.Flail, ItemCategory.Talisman, ItemCategory.Crossbow
]
const CASTER_WEAPONS = [ItemCategory.Wand, ItemCategory.Sceptre, ItemCategory.RuneDagger, ItemCategory.Staff]

const GROUP = new Map<ItemCategory, string>([
  [ItemCategory.Helmet, 'Helmet'],
  [ItemCategory.BodyArmour, 'Body Armour'],
  [ItemCategory.Gloves, 'Gloves'],
  [ItemCategory.Boots, 'Boots'],
  [ItemCategory.Shield, 'Shield'],
  [ItemCategory.Buckler, 'Shield'],
  [ItemCategory.Focus, 'Focus'],
  [ItemCategory.Belt, 'Belt'],
  [ItemCategory.Amulet, 'Amulet'],
  [ItemCategory.Ring, 'Ring'],
  [ItemCategory.Quiver, 'Quiver'],
  ...ATTACK_WEAPONS.map(c => [c, 'Attack weapon'] as const),
  ...CASTER_WEAPONS.map(c => [c, 'Caster weapon'] as const)
])

/** The list for this item's kind of gear in its game; none for jewels, flasks and the like. */
export function wantedListFor (item: ParsedItem): WantedModList | undefined {
  const group = item.category && GROUP.get(item.category)
  return group ? WANTED_MODS[isPoe2Data() ? 'poe2' : 'poe1'][group] : undefined
}

export function rareAutoTick (): RareAutoTick {
  try {
    return AppConfig<PriceCheckWidget>('price-check')?.wokeRareAutoTick ?? 'wanted'
  } catch {
    // No settings loaded (tests, first start).
    return 'wanted'
  }
}

const norm = (s: string) => s.replace(/^\+/, '').trim()

type Source = StatFilter['sources'][number]

/** A source's stat as the list names it: its ref, or any of its wordings
 *  ("#% reduced Attribute Requirements" is a wording of "increased"). */
export function sourceTexts (source: Source): string[] {
  const stat = source.stat.stat
  return [stat.ref, ...(stat.matchers ?? []).map(m => m.string)].map(norm)
}

export function onList (list: string[], source: Source): boolean {
  return sourceTexts(source).some(t => list.includes(t))
}

/** Lowest spawn share of a source's stat; Infinity when not in the pool. */
export function shareOf (list: WantedModList, source: Source): number {
  return Math.min(Infinity, ...sourceTexts(source).map(t => list.share[t] ?? Infinity))
}
