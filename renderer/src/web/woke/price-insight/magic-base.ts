// Magic gear: start the search on its base type or its category (Guy's pick,
// 2026-12-15, WOKEPOET-1006). Clicking the price check's name (⇄) switches the
// two, as before, and on magic gear it also remembers the side per item group.
// Right-clicking the name sets every group at once (Never base / Always base)
// or one group at a time (magic-base-menu.ts, loaded on the first click).
// Nothing saved: today's start, the category. Rares, fractured items and the
// exact searches keep their own start.

import { AppConfig } from '@/web/Config'
import type { PriceCheckWidget } from '@/web/overlay/widgets'
import type { FilterPreset } from '@/web/price-check/filters/interfaces'
import { ItemCategory, ItemRarity, type ParsedItem } from '@/parser'
import { WEAPON } from '@/parser/meta'

export type MagicBaseMode = 'never' | 'group' | 'always'
export interface MagicBasePrefs { mode: MagicBaseMode, groups: string[] }

// Each group's categories, in the menu's order (its labels: magic-base-menu.ts).
export const MAGIC_BASE_GROUPS: Array<[string, ItemCategory[]]> = [
  ['weapons', [...WEAPON]],
  ['body', [ItemCategory.BodyArmour]],
  ['helmets', [ItemCategory.Helmet]],
  ['gloves', [ItemCategory.Gloves]],
  ['boots', [ItemCategory.Boots]],
  ['offhand', [ItemCategory.Shield, ItemCategory.Focus, ItemCategory.Buckler, ItemCategory.Quiver]],
  ['rings', [ItemCategory.Ring]],
  ['amulets', [ItemCategory.Amulet]],
  ['belts', [ItemCategory.Belt]],
  ['jewels', [ItemCategory.Jewel, ItemCategory.AbyssJewel]]
]

/** The item's group, for a magic item only. */
export function magicBaseGroup (item: ParsedItem): string | undefined {
  if (item.rarity !== ItemRarity.Magic || !item.category) return undefined
  return MAGIC_BASE_GROUPS.find(([, cats]) => cats.includes(item.category!))?.[0]
}

export function magicBaseWidget (): PriceCheckWidget | undefined {
  return AppConfig<PriceCheckWidget>('price-check')
}

export function magicBasePrefs (): MagicBasePrefs {
  const saved = magicBaseWidget()?.wokeMagicBase
  return { mode: saved?.mode ?? 'group', groups: saved?.groups ?? [] }
}

/** Whether a magic item of this group starts on its base type. */
export function startsOnBase (group: string, prefs = magicBasePrefs()): boolean {
  return prefs.mode === 'always' || (prefs.mode === 'group' && prefs.groups.includes(group))
}

/** Starts each search that would open on the category on the remembered side,
 *  and marks it with its group, for the name's pin and right-click menu. Only
 *  a search that starts on the category: fractured items and the exact
 *  searches (Base item, Alt) start on the base already and keep it. */
export function applyMagicBase (item: ParsedItem, presets: FilterPreset[]) {
  const group = magicBaseGroup(item)
  if (!group) return
  const base = startsOnBase(group)
  for (const p of presets) {
    const relaxed = p.filters.searchRelaxed
    if (!relaxed || relaxed.disabled) continue
    relaxed.magicGroup = group
    relaxed.disabled = base
  }
}
