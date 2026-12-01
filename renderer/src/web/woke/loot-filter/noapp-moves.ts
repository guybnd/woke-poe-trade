// Which price moves a no-app copy keeps (noapp.ts). Apart from noapp.ts so
// PoE 2's chunk doesn't pull in the PoE 1 price code.
import type { PriceMove } from './economy'
import { ECONOMY_GROUPS, tierRank } from './economy'

// Prices move over weeks: a move that shows an item more (a better tier, 1 =
// most valuable) is still right later on; one that hides it, shows it less, or
// goes to a tier outside the ranks (hideable uniques) may not be.
export function movesForNoApp (moves: PriceMove[]): PriceMove[] {
  return moves.filter(m => {
    if (m.hides) return false
    const group = ECONOMY_GROUPS.find(g => g.type === m.type)
    const from = tierRank(m.from, [m.from, m.to], group)
    const to = tierRank(m.to, [m.from, m.to], group)
    // Out of an unranked tier (restex) into a ranked one shows it: keep.
    if (to == null) return false
    if (from == null) return true
    return to <= from
  })
}
