// Which price moves a no-app copy keeps (noapp.ts). Apart from noapp.ts so
// PoE 2's chunk doesn't pull in the PoE 1 price code.
import type { PriceMove } from './economy'
import { tierRank } from './economy'

// Prices move over weeks: a move that shows an item more (a better tier) is
// still right later on, a move that hides it or shows it less may not be.
export function movesForNoApp (moves: PriceMove[]): PriceMove[] {
  return moves.filter(m => {
    if (m.hides) return false
    const from = tierRank(m.from, [m.from, m.to])
    const to = tierRank(m.to, [m.from, m.to])
    if (from == null || to == null) return true
    return to <= from
  })
}
