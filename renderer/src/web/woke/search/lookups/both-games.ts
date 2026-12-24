// Answers made of several lookups, the same in PoE 1 and PoE 2 but for the
// game's data: each game's provider names it.
import { ITEMS_ITERATOR } from '@/assets/data'
import { joined } from '../provider'
import { loadCompareData } from './compare-data'
import { dpsLookup, xpLookup } from './dps-xp'
import { gearData } from './gear-data'
import { baseListLookup, basesOf, slotModsLookup } from './gear-lists'
import { compareLookup, priceHistoryLookup } from './price-compare'
import { statSourcesLookup } from './stat-sources'
import type { Lookup } from './types'
import { loadUniques } from './unique-lists'

/** "crossbow bases", "ring mods", "spirit". Asking starts the data's load;
 *  none until it's in. */
export function gearLookup (): Lookup {
  const gear = gearData()
  if (!gear) return () => []
  const list = basesOf(gear.game, gear.mods, gear.stats, () => ITEMS_ITERATOR('"craftable"'))
  return joined(
    baseListLookup(list, loadUniques()),
    slotModsLookup(gear.game, gear.mods),
    statSourcesLookup(gear.game, gear.mods, list)
  )
}

// "a vs b": fetches the unique data only once a compare is typed.
const compare: Lookup = (query, ctx) => {
  if (!/ (?:vs\.?|versus) /i.test(query)) return []
  const data = loadCompareData()
  return compareLookup(n => data?.facts(n) ?? null, t => data?.name(t) ?? null)(query, ctx)
}

/** "xp 92 t15", "dps 45-87 1.5", "divine orb history", "a vs b". */
export function sumsLookup (game: Parameters<typeof xpLookup>[0]): Lookup {
  return joined(dpsLookup, xpLookup(game), priceHistoryLookup, compare)
}
