// A listed PoE 2 skill gem's row: the game's gem tooltip at the level and
// quality it's listed at, with a ring per support socket it has.
import type { ItemTipRef } from '@/web/woke/ui/tooltip/item-tip'
import type { ListingItem } from './listing-tip'

// The trade API's frame type for a gem.
const GEM_FRAME = 4

/** The tooltip for a gem listing, or null when the row isn't a gem.
 *  `level` and `quality` are the listing's own ("20 (Max)", "+20%"). */
export function gemListingTip (item: ListingItem | undefined, level?: string, quality?: string): ItemTipRef | null {
  if (!item || item.frameType !== GEM_FRAME) return null
  const name = item.typeLine ?? item.baseType
  if (!name) return null
  const lvl = Number(/\d+/.exec(level ?? '')?.[0] ?? 0)
  const q = Number(/\d+/.exec(quality ?? '')?.[0] ?? 0)
  const sockets = item.sockets?.length ?? 0
  return {
    name,
    noPrice: true,
    ...(lvl ? { variant: `${lvl}${q ? `/${q}` : ''}${item.corrupted ? 'c' : ''}` } : {}),
    ...(sockets ? { sockets } : {})
  }
}
