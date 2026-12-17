// PoE 2's gear lists in Ctrl+Space ("crossbow bases", "ring mods"):
// lookups/gear-lists.ts, shared with PoE 1. A provider of registry.ts.
import { ITEMS_ITERATOR } from '@/assets/data'
import { gearData } from '../lookups/gear-data'
import { baseListLookup, basesOf, slotModsLookup } from '../lookups/gear-lists'
import { loadUniques } from '../lookups/unique-lists'
import type { Poe2SearchProvider } from './registry'

export const provider: Poe2SearchProvider = {
  id: 'gear-lists',
  order: 56,
  lookup: () => {
    const gear = gearData()
    if (!gear) return () => []
    const bases = baseListLookup(basesOf(gear.game, gear.mods, gear.stats, () => ITEMS_ITERATOR('"craftable"')), loadUniques())
    const mods = slotModsLookup(gear.game, gear.mods)
    return (q, ctx) => [...bases(q, ctx), ...mods(q, ctx)]
  }
}
