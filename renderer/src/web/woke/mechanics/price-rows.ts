// How a League mechanics price row shows its place in its group: the top
// live row is "best", the one after it "next" (no "Best:" box above the
// list, Guy's pick mech-best A). A day-one estimate is listed but never
// ranked, and an unranked group (prices that aren't comparable) gets no tags.

export type RankTag = 'best' | 'next' | null

export interface RankedGroup<R> {
  best?: R
  next?: R
  unranked?: boolean
}

export function rankTag<R> (row: R, g: RankedGroup<R>): RankTag {
  if (g.unranked) return null
  if (g.best != null && row === g.best) return 'best'
  if (g.next != null && row === g.next) return 'next'
  return null
}

// The value fill behind a row: its share of the group's top price, never
// thinner than a sliver so a priced row always shows some ground.
export function barWidth (chaos: number, max: number): string {
  return max > 0 ? `${Math.min(100, Math.max(3, chaos / max * 100))}%` : '0%'
}
