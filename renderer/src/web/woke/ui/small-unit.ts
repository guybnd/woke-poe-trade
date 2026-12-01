// PoE 2's small price unit (Guy's pick P1 A, 2026-12-01): under a divine,
// prices read in Exalted Orbs, the orb PoE 2 players count in, not chaos.
// Prices.ts sets it from poe.ninja's Exalted Orb row, in PoE 2 only, so in
// PoE 1 it stays unset and every price reads as before.
import { shallowRef } from 'vue'

/** An Exalted Orb's chaos price for showing prices: PoE 2 only, unset before
 * prices load, and unset when the player shows the small unit in chaos
 * (Settings > Price check, Guy's pick B, 2026-12-01). Every price display reads it. */
export const exaltChaos = shallowRef<number | undefined>(undefined)
/** The same rate whatever the player shows: for turning an exalt amount into
 * chaos (an exalt listing, an exchange quote). */
export const exaltRateRaw = shallowRef<number | undefined>(undefined)

export type SmallUnitPick = 'ex' | 'chaos'
let pick: SmallUnitPick = 'ex'
/** poe.ninja's Exalted Orb price (Prices.ts), or undefined (PoE 1, a league switch). */
export function setExaltRate (rate: number | undefined): void {
  exaltRateRaw.value = rate
  exaltChaos.value = pick === 'ex' ? rate : undefined
}
/** The player's small unit in PoE 2: exalts (the default) or chaos. */
export function setSmallUnitPick (p: SmallUnitPick | null | undefined): void {
  pick = p === 'chaos' ? 'chaos' : 'ex'
  exaltChaos.value = pick === 'ex' ? exaltRateRaw.value : undefined
}

/** The exalt rate for a price of `name`: none for an Exalted Orb itself, whose price in exalts is always 1. */
export function exaltFor (name: string | undefined, exalt = exaltChaos.value): number | undefined {
  return name === 'Exalted Orb' ? undefined : exalt
}

type Unit = 'chaos' | 'div' | 'ex'

/** A price (Prices.ts CurrencyValue) back in chaos: its top end. */
export function chaosOfValue (price: { max: number, currency: Unit }, divine: number | undefined, exalt = exaltChaos.value): number {
  return price.currency === 'div' ? price.max * (divine ?? 1) : price.currency === 'ex' ? price.max * (exalt ?? 1) : price.max
}

/** A price's unit as a price text writes it: "12 ex", "3 div", "40c". */
export function unitText (currency: Unit): string {
  return currency === 'div' ? 'div' : currency === 'ex' ? 'ex' : 'c'
}

// The small unit a price under a divine reads in: exalts in PoE 2 once the
// exalt rate is known, chaos otherwise (PoE 1, or PoE 2 before prices load).
// Prices stay in chaos; these only turn them into the number shown or typed.

/** The small unit's label: 'ex' in PoE 2, 'c' otherwise. */
export function smallLabel (exalt = exaltChaos.value): 'ex' | 'c' {
  return exalt ? 'ex' : 'c'
}

/** A chaos amount in the small unit (exalts in PoE 2, else unchanged). */
export function toSmall (chaos: number, exalt = exaltChaos.value): number {
  return exalt ? chaos / exalt : chaos
}

/** An amount typed in the small unit back in chaos, as it's saved. */
export function fromSmall (n: number, exalt = exaltChaos.value): number {
  return exalt ? n * exalt : n
}

/** What follows a small-unit number written tight: "40c", or "40 ex" in PoE 2. */
export function smallSuffix (exalt = exaltChaos.value): string {
  return exalt ? ' ex' : 'c'
}
