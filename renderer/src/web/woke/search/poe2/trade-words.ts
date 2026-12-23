// PoE 2's trade search from words in Ctrl+Space ("trade ring 70 life 30 fire
// res"): lookups/trade-words.ts, shared with PoE 1. A provider of registry.ts.
import { shallowRef } from 'vue'
import type { ItemCategory } from '@/parser'
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { explicitPool, loadExplicitPools, type ExplicitPoolsFile } from '@/web/woke/price-insight/explicit-pools'
import { appTradeUrl, forgetNames, namedItem, statTradeIds, tradeWordsLookup, type StatIds } from '../lookups/trade-words'
import type { Poe2SearchProvider } from './registry'

// The mods each class rolls, asked for by the first "trade ..." with a stat.
const pools = shallowRef<ExplicitPoolsFile | null>(null)
let job: Promise<ExplicitPoolsFile> | null = null
onSharedDataChange(() => { forgetNames(); pools.value = null; job = null })
export function rollPools () {
  if (!pools.value && !job) {
    const mine = job = loadExplicitPools()
    mine.then(f => { if (job === mine) pools.value = f })
      .catch(e => { setTimeout(() => { if (job === mine) job = null }, 60_000); console.warn('[search] explicit pools', e) })
  }
  return pools.value
}

/** PoE 2's stats hold their local and global ids together: the ones the class
 *  asked for rolls. All of them (any will do) for a named item, before the
 *  file is read, and for a stat only uniques of the class have. */
export function poe2StatIds (file: () => ExplicitPoolsFile | null): StatIds {
  return (stat, item) => {
    const ids = statTradeIds(stat, item)
    return item?.category ? rolledIds(file, ids, item.classes) : ids
  }
}
/** Of a stat's ids, the ones these classes roll; all of them when that's none, or before the file is read. */
export function rolledIds (file: () => ExplicitPoolsFile | null, ids: string[], classes: readonly ItemCategory[]): string[] {
  const pool = ids.length > 1 && classes.length ? file() : null
  if (!pool) return ids
  const rolls = new Set(classes.flatMap(c => [...explicitPool(pool, c) ?? []]))
  const own = ids.filter(id => rolls.has(Number(id.slice(id.lastIndexOf('_') + 1))))
  return own.length ? own : ids
}

export const provider: Poe2SearchProvider = {
  id: 'trade-words',
  order: 58,
  lookup: () => tradeWordsLookup(poe2StatIds(rollPools), namedItem, appTradeUrl(getTradeEndpoint()))
}
