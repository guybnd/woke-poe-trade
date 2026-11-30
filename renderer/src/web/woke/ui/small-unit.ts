// PoE 2's small price unit (Guy's pick P1 A, 2026-12-01): under a divine,
// prices read in Exalted Orbs, the orb PoE 2 players count in, not chaos.
// Prices.ts sets it from poe.ninja's Exalted Orb row, in PoE 2 only, so in
// PoE 1 it stays unset and every price reads as before.
import { shallowRef } from 'vue'

/** An Exalted Orb's chaos price: PoE 2 only, unset before prices load. */
export const exaltChaos = shallowRef<number | undefined>(undefined)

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
