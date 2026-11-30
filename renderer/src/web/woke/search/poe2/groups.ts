// The PoE 2 item answers' result groups (cards.ts). Loading this puts them
// under the palette's Items chip (groups.ts ITEM_CHIP_GROUPS).
import { ITEM_CHIP_GROUPS } from '../groups'

export type Poe2Kind = 'unique' | 'base' | 'gem' | 'waystone' | 'rune' | 'omen' | 'currency' | 'other'

export const POE2_GROUPS: Record<Poe2Kind, string> = {
  unique: 'Uniques',
  base: 'Base types',
  gem: 'Gems',
  waystone: 'Waystones',
  rune: 'Runes and soul cores',
  omen: 'Omens',
  currency: 'Currency',
  other: 'More items'
}
// A rune's or soul core's mod matched the words typed.
export const POE2_MOD_GROUP = 'Runes and cores with this mod'
export const POE2_ITEM_GROUPS: ReadonlySet<string> = new Set(Object.values(POE2_GROUPS))
for (const label of [...POE2_ITEM_GROUPS, POE2_MOD_GROUP]) ITEM_CHIP_GROUPS.add(label)
