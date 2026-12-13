// A unique's chaos price in the side lists (RelatedItems.vue chaosOf): pure,
// so tests run it without poe.ninja.
import { withoutRunicBases, type PriceRowLike } from '@/web/woke/shared/price-row'

export interface UniqueChaosArgs {
  // The unique's own base, when the item data names it.
  base?: string | null
  // The data lists this unique on one base only.
  oneBase: boolean
  poe2: boolean
  // poe.ninja's row for the unique on that base, if any.
  byBase: (base: string) => { chaos: number } | null | undefined
  // Every poe.ninja row for the unique's name.
  rows: readonly PriceRowLike[]
}

// Its own base's row first: always for a unique on one base, and in PoE 2,
// where the data repeats a unique on a Runemastered or Runeforged copy of its
// base, so a second base doesn't make it a multi-base unique. Else the
// cheapest row that isn't linked (Precursor's Emblem, on several bases), never
// a runic copy's unless the unique has no other row (shared/price-row.ts).
export function uniqueChaos (a: UniqueChaosArgs): number | null {
  if (a.base && (a.oneBase || a.poe2)) {
    const own = a.byBase(a.base)
    if (own) return own.chaos
  }
  const rows = withoutRunicBases(a.rows)
  const plain = rows.filter(r => !/\b\dL\b/.test(r.variant ?? ''))
  const pick = (plain.length ? plain : rows).map(r => r.chaos)
  return pick.length ? Math.min(...pick) : null
}
