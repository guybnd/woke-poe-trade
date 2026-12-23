// How a Path of Building item reads in a build window: its name's colour and
// its short name. A relic is a unique with another frame, so it looks like one.
import type { PobItem } from './widget'

export const isPobUnique = (item: PobItem): boolean => item.rarity === 'UNIQUE' || item.rarity === 'RELIC'

// `none`: the class for a slot with no item.
export function pobRarityClass (item: PobItem | null | undefined, none = 'w-dim'): string {
  if (!item) return none
  if (isPobUnique(item)) return 'w-rarity-unique'
  return item.rarity === 'RARE' ? 'w-rarity-rare' : item.rarity === 'MAGIC' ? 'w-rarity-magic' : 'w-rarity-normal'
}

// A unique by its name, anything else by its base.
export function pobItemLabel (item: PobItem): string {
  return isPobUnique(item) ? item.name : item.base || item.name
}
