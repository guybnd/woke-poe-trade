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

// The unit the player reads prices in (Guy's picks, 2026-12-19): PoE 2
// Exalted (the default), Chaos or Divines; PoE 1 Chaos (the default) or
// Divines. Divines shows every price in divines, however small. One pick per
// game (price-unit.ts keeps it), the same in every window.
export type PriceUnit = 'ex' | 'chaos' | 'div'
let pick: PriceUnit = 'ex'
/** The player's unit as picked. PoE 1 is never 'ex': it has no exalt rate, so 'ex' reads as chaos there. */
export const priceUnit = shallowRef<PriceUnit>('ex')
/** A Divine Orb's chaos price, for a price shown in divines with no divine of its own (Prices.ts sets it). */
export const divineChaos = shallowRef<number | undefined>(undefined)
export function setDivineRate (rate: number | undefined): void {
  divineChaos.value = rate && rate > 0 ? rate : undefined
}
/** Every price reads in divines: the player picked Divines and a divine rate is known. */
export function inDivines (divine?: number | null): boolean {
  return priceUnit.value === 'div' && !!(divine || divineChaos.value)
}

/** poe.ninja's Exalted Orb price (Prices.ts), or undefined (PoE 1, a league switch). */
export function setExaltRate (rate: number | undefined): void {
  exaltRateRaw.value = rate
  exaltChaos.value = pick !== 'chaos' ? rate : undefined
}
/** The player's unit: exalts (PoE 2's default), chaos or divines. Divines
 * keeps exalts as PoE 2's small unit, for text that writes its own unit. */
export function setSmallUnitPick (p: PriceUnit | null | undefined): void {
  pick = p === 'chaos' || p === 'div' ? p : 'ex'
  priceUnit.value = pick
  exaltChaos.value = pick !== 'chaos' ? exaltRateRaw.value : undefined
}

/** The exalt rate for a price of `name`: 0 (no exalts) for an Exalted Orb itself, whose price in exalts is always 1. */
export function exaltFor (name: string | undefined, exalt = exaltChaos.value): number | undefined {
  return name === 'Exalted Orb' ? 0 : exalt
}
/** PoE 2 with Chaos picked mixes by size (Guy 2026-12-19): an amount under
 * 1c reads in exalts. The exalt rate for it, or undefined. `exalt` 0 is an
 * Exalted Orb's own price (exaltFor): it stays in chaos. */
export function mixedExalt (chaos: number | null | undefined, exalt?: number | null): number | undefined {
  const raw = exaltRateRaw.value
  if (priceUnit.value !== 'chaos' || !raw || exalt === 0 || chaos == null || chaos === 0 || Math.abs(chaos) >= 1) return undefined
  return raw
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

/** What follows a small-unit number written tight: "40c", or "40 ex" in PoE 2. */
export function smallSuffix (exalt = exaltChaos.value): string {
  return exalt ? ' ex' : 'c'
}

// Typed prices (Guy's pick typed A, 2026-12-19): a price the player types
// reads in their unit, whatever it is kept in. TypedUnit is that unit, with
// its chaos price. An item priced in its own orb (an Exalted Orb in exalts, a
// Divine Orb in divines) reads in the next unit down, never "1".
export interface TypedUnit { label: 'c' | 'ex' | 'div', chaos: number }
export interface UnitRates { divine?: number | null, exalt?: number | null }

/** The player's unit for typing a price, at these rates (the shown rates if left out). */
export function typedUnit (rates: UnitRates = {}, item?: string): TypedUnit {
  const d = rates.divine !== undefined ? rates.divine : divineChaos.value
  const e = rates.exalt !== undefined ? rates.exalt : exaltRateRaw.value
  const pick = priceUnit.value
  if (pick === 'div' && d && d > 0 && item !== 'Divine Orb') return { label: 'div', chaos: d }
  if (pick !== 'chaos' && e && e > 0 && item !== 'Exalted Orb') return { label: 'ex', chaos: e }
  return { label: 'c', chaos: 1 }
}

/** The unit's word for a label: "chaos", "exalts", "divines". */
export function typedWord (u: TypedUnit): string {
  return u.label === 'div' ? 'divines' : u.label === 'ex' ? 'exalts' : 'chaos'
}

/** A number for a typed box: no float tails, and what was typed reads back as typed. */
export function typedNumber (n: number): number {
  return Number(n.toPrecision(6))
}

/**
 * A price beside the boxes (chips, tooltips, notifications), with no more
 * digits than a price has: 8 chaos kept in divines comes back as 7.8637 once
 * the divine has moved, and reads "7.86". Never for a typed box, where a
 * rounded number would replace what is being typed.
 */
export function priceText (n: number): string {
  const size = Math.abs(n)
  const short = size < 1 ? Number(n.toPrecision(3)) : Number(n.toFixed(size >= 1000 ? 0 : size >= 100 ? 1 : 2))
  return short.toLocaleString('en-US', { maximumFractionDigits: 6 })
}

/** A price kept in divines, as typed in `u`; null with no divine rate (show it in divines then). */
export function divToTyped (div: number, u: TypedUnit, divine: number | null | undefined = divineChaos.value): number | null {
  if (u.label === 'div') return div
  return divine && divine > 0 ? div * divine / u.chaos : null
}

/** A number typed in `u`, kept in divines; null with no divine rate. */
export function typedToDiv (n: number, u: TypedUnit, divine: number | null | undefined = divineChaos.value): number | null {
  if (u.label === 'div') return n
  return divine && divine > 0 ? n * u.chaos / divine : null
}
