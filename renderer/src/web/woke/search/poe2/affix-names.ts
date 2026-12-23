// PoE 2's affix names on a base in Ctrl+Space ("dictator crossbow"):
// lookups/affix-names.ts, shared with PoE 1. A provider of registry.ts.
import type { BaseType } from '@/assets/data/interfaces'
import { Poe2ModTiers, type Poe2ModTierFile } from '@/assets/data/poe2/mod-tiers'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { affixNamesLookup, affixSource, lineTradeIds } from '../lookups/affix-names'
import { gearData } from '../lookups/gear-data'
import { appTradeUrl } from '../lookups/trade-words'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'
import { rollPools, rolledIds } from './trade-words'

export function poe2AffixNames (): Lookup {
  const gear = gearData()
  if (!gear || gear.game !== 'poe2') return () => []
  const file = gear.mods
  return affixNamesLookup(() => affixSource('poe2', file, () => {
    const tiers = new Poe2ModTiers(file as unknown as Poe2ModTierFile)
    return (b: BaseType & { tags?: string[] }) => tiers.kindOf({ name: b.refName, category: b.craftable!.category, tags: b.tags })
  }, (line, cls) => {
    const ids = lineTradeIds(line, cls)
    return cls ? rolledIds(rollPools, ids, [cls]) : ids
  }), appTradeUrl(getTradeEndpoint()))
}

export const provider: Poe2SearchProvider = { id: 'affix-names', order: 59, lookup: poe2AffixNames }
