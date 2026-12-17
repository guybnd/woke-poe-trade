// How high a price check roll box's wheel may go (WOKEPOET-1039). The box's
// bounds are this copy's tier; a buyer often wants a better one, so the wheel
// runs on up to the top of the mod's best tier. The tier list loads lazily
// (price-insight/mod-tip.ts); until it has, the tier's own top holds.

import type { ParsedItem } from '@/parser'
import type { StatFilter } from '@/web/price-check/filters/interfaces'

/** The highest number the wheel may reach: the best tier's top, never below
 *  the copy's own bound. Steps are best first, but take the largest anyway. */
export function topOfTiers (steps: ReadonlyArray<{ max: number }> | undefined, own: number): number {
  if (!steps?.length) return own
  return Math.max(own, ...steps.map(s => s.max))
}

/** Null when there's nothing to raise: no range, a negated or counting-down
 *  roll (searched at most), or the data doesn't know the mod's tiers. */
export async function wheelTop (item: ParsedItem, f: StatFilter): Promise<number | null> {
  const roll = f.roll
  if (!roll?.bounds || roll.isNegated || roll.bounds.max <= 0) return null
  // The tooltip gives the tier list 1.5 s to load; the wheel can wait for it
  // (PoE 2's list is the bigger one).
  const [{ modTipFor }, { tierDataSoon }] = await Promise.all([import('./mod-tip'), import('./tier-ladder')])
  await tierDataSoon(10_000).catch(() => null)
  const tip = await modTipFor(item, f).catch(() => null)
  if (!tip || tip.kind !== 'mod' || !tip.steps?.length) return null
  return topOfTiers(tip.steps, roll.bounds.max)
}
