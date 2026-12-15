// Magic gear: start the search on its base type or its category (Guy's pick,
// 2026-12-15, WOKEPOET-1006). Clicking the price check's name (⇄) switches the
// two, as before, and on magic gear it also remembers the side per item group.
// Right-clicking the name sets every group at once (Never base / Always base)
// or one group at a time. Nothing saved: today's start, the category.
// Rares, fractured items and the exact searches keep their own start.

import { AppConfig, saveConfigQuietly } from '@/web/Config'
import type { PriceCheckWidget } from '@/web/overlay/widgets'
import type { FilterPreset } from '@/web/price-check/filters/interfaces'
import { ItemCategory, ItemRarity, type ParsedItem } from '@/parser'
import { WEAPON } from '@/parser/meta'

export type MagicBaseMode = 'never' | 'group' | 'always'
export interface MagicBasePrefs { mode: MagicBaseMode, groups: string[] }

// The menu's groups, in its order, and the categories each one covers.
export const MAGIC_BASE_GROUPS: Array<{ id: string, label: string, categories: ItemCategory[] }> = [
  { id: 'weapons', label: 'Weapons', categories: [...WEAPON] },
  { id: 'body', label: 'Body armours', categories: [ItemCategory.BodyArmour] },
  { id: 'helmets', label: 'Helmets', categories: [ItemCategory.Helmet] },
  { id: 'gloves', label: 'Gloves', categories: [ItemCategory.Gloves] },
  { id: 'boots', label: 'Boots', categories: [ItemCategory.Boots] },
  { id: 'offhand', label: 'Shields, foci, quivers', categories: [ItemCategory.Shield, ItemCategory.Focus, ItemCategory.Buckler, ItemCategory.Quiver] },
  { id: 'rings', label: 'Rings', categories: [ItemCategory.Ring] },
  { id: 'amulets', label: 'Amulets', categories: [ItemCategory.Amulet] },
  { id: 'belts', label: 'Belts', categories: [ItemCategory.Belt] },
  { id: 'jewels', label: 'Jewels', categories: [ItemCategory.Jewel, ItemCategory.AbyssJewel] }
]

/** The item's group, for a magic item only. */
export function magicBaseGroup (item: ParsedItem) {
  if (item.rarity !== ItemRarity.Magic || !item.category) return undefined
  return MAGIC_BASE_GROUPS.find(g => g.categories.includes(item.category!))
}

function widget (): PriceCheckWidget | undefined {
  return AppConfig<PriceCheckWidget>('price-check')
}

export function magicBasePrefs (): MagicBasePrefs {
  const saved = widget()?.wokeMagicBase
  return { mode: saved?.mode ?? 'group', groups: saved?.groups ?? [] }
}

/** Whether a magic item of this group starts on its base type. */
export function startsOnBase (group: string, prefs = magicBasePrefs()): boolean {
  return prefs.mode === 'always' || (prefs.mode === 'group' && prefs.groups.includes(group))
}

function save (prefs: MagicBasePrefs) {
  const w = widget()
  if (!w) return
  w.wokeMagicBase = (prefs.mode === 'group' && !prefs.groups.length) ? undefined : prefs
  // Quietly: the price check is an exclusive window (tick-prefs.ts).
  saveConfigQuietly()
}

export function setMagicBaseMode (mode: MagicBaseMode) {
  save({ ...magicBasePrefs(), mode })
}

export function setGroupOnBase (group: string, on: boolean) {
  const prefs = magicBasePrefs()
  const groups = prefs.groups.filter(g => g !== group)
  if (on) groups.push(group)
  save({ ...prefs, groups })
}

/** Starts each search that would open on the category on the remembered side,
 *  and marks it with its group, for the name's pin and right-click menu. Only
 *  a search that starts on the category: fractured items and the exact
 *  searches (Base item, Alt) start on the base already and keep it. */
export function applyMagicBase (item: ParsedItem, presets: FilterPreset[]) {
  const group = magicBaseGroup(item)
  if (!group) return
  const base = startsOnBase(group.id)
  for (const p of presets) {
    const relaxed = p.filters.searchRelaxed
    if (!relaxed || relaxed.disabled) continue
    relaxed.magicGroup = group.id
    relaxed.disabled = base
  }
}
