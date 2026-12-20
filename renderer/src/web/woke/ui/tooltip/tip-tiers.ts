// Which mod tier table an item tooltip reads, by game. PoE 1's table
// (data/mod-tiers.json) must never tier a PoE 2 item: a PoE 2 ring's
// "+# to maximum Life" showed PoE 1's ring tier and range (Character tab).
// PoE 2 reads its own tiers from the game files, as the price check does
// (price-insight/tier-ladder.ts).
import { ITEM_BY_REF, ITEM_BY_TRANSLATED, isPoe2Data } from '@/assets/data'
import { magicBasetype } from '@/parser/magic-name'
import type { ParsedItem } from '@/parser'
import { loadModTiers, tierClassKey, type TierData } from './mod-tiers'
import type { TipBase } from './tip-content'

export function loadTipTiers (): Promise<TierData | null> {
  return isPoe2Data()
    ? import('../../price-insight/poe2/tier-data').then(m => m.loadPoe2TierData())
    : loadModTiers()
}

/** The table's class for an item on this base, or null when there is none. */
export function tipTierKey (data: TierData | null, base: string, tipBase: TipBase | undefined, name = ''): string | null {
  const info = base ? ITEM_BY_REF('ITEM', base)?.[0] : undefined
  if (data?.keyOf) {
    // PoE 2's table picks its kind of gear from the base's own data. A magic
    // item comes with no base: it sits inside its name.
    const magic = info || !name ? undefined : magicBasetype(name)
    const found = info ?? (magic ? ITEM_BY_TRANSLATED('ITEM', magic)?.[0] : undefined)
    return found ? data.keyOf({ info: found } as unknown as ParsedItem) : null
  }
  return tierClassKey(info?.craftable?.category, tipBase, info?.refName ?? base)
}
