// PoE 2's kind of gear for an item: its base's class and tags (the base list
// carries them), as the price check's PoE 2 tier labels find it. Loaded only
// in PoE 2 (CraftWindow imports it on demand).
import { Poe2ModTiers, type Poe2ModTierFile } from '@/assets/data/poe2/mod-tiers'
import { poe2BaseOf } from '@/web/woke/price-insight/poe2/tier-data'
import type { KindOf } from '../item'

export const poe2KindOf: KindOf = (item, file) => {
  const base = poe2BaseOf(item)
  return base ? new Poe2ModTiers(file as unknown as Poe2ModTierFile).kindOf(base) : null
}
