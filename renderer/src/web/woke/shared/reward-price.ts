// What a divination card's unique reward is worth, from the unique's poe.ninja
// rows. Pure: usePrice passes the rows.
//
// The card gives a plain copy at a random roll, never linked or a Relic. When
// poe.ninja prices it by roll only (Mageblood: 2 to 5 flasks), no single row is
// the card's reward: the cheapest one priced The Apothecary's Mageblood at
// 85 div while a 5-flask one was 2,700 div (Guy, 2026-11-30). Every roll is as
// likely, so the reward is their average, marked approximate. A corrupted
// reward is priced as a clean copy, also approximate: poe.ninja has no
// corrupted rows.

export interface RewardRow { variant?: string | null, chaos: number }

export interface RewardPrice {
  chaos: number
  /** Why the price is an estimate, for the hover; none when it is poe.ninja's own row. */
  approx?: string
}

const LINKED = /\b\dL\b/

export function rewardPrice (rows: readonly RewardRow[], corrupted = false): RewardPrice | null {
  const priced = rows.filter(r => r.chaos > 0 && r.variant !== 'Relic')
  const plain = priced.filter(r => !LINKED.test(r.variant ?? ''))
  const usable = plain.length ? plain : priced
  if (!usable.length) return null
  const notes: string[] = []
  const own = usable.find(r => !r.variant)
  let chaos: number
  if (own || usable.length === 1) {
    chaos = (own ?? usable[0]).chaos
  } else {
    chaos = usable.reduce((sum, r) => sum + r.chaos, 0) / usable.length
    notes.push(`The average of its ${usable.length} kinds on poe.ninja (${usable.map(r => r.variant).join('; ')}): the card gives a random one`)
  }
  if (corrupted) notes.push('Corrupted: priced as a clean copy')
  return notes.length ? { chaos, approx: notes.join('. ') } : { chaos }
}
