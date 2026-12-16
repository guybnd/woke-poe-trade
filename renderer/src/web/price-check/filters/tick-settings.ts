// woke: the wanted mods list's picks (wanted-mods.ts), plugged in when its
// chunk loads just after startup: kept out of startup JS, which has a strict
// budget. Until then a rare ticks by tier alone, as before.
import type { ParsedItem } from '@/parser'
import type { FilterGroup, StatFilter } from './interfaces'

type Source = StatFilter['sources'][number]

export interface RarePicker {
  // A mod its gear's list says nobody searches for.
  isNever (item: ParsedItem, source: Source): boolean
  // Ticks a new rare price check's rows; false leaves it to the tier rule.
  tick (filters: StatFilter[], groups: FilterGroup[], item: ParsedItem, isTop: (f: StatFilter, s: Source, maxTier: number) => boolean): boolean
}
let picker: RarePicker | null = null
export function useRarePicker (p: RarePicker | null) { picker = p }
export const rarePicker = () => picker
