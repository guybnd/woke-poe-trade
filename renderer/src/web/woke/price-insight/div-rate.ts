// The price check title bar's divine rate (pick 5 A, 2026-12-20): one chip
// in both games, "<divine> = 150<chaos>" in PoE 1 and "<divine> = 404<exalt>"
// in PoE 2, with a ladder of divine fractions on hover (DivRateChip.vue).
//
// The chip follows the player's one price unit (price-unit.ts; Settings ›
// General or a right-click on any price), never a toggle of its own. A divine
// in divines says nothing, so the chip shows the divine in the game's small
// unit that the pick implies:
//   PoE 1: chaos, whatever the pick (Chaos or Divines).
//   PoE 2: exalts for Exalted or Divines, chaos for Chaos. Exalts need
//          poe.ninja's exalt rate; without it the chip reads chaos.
import type { Game } from '../game-profile'
import type { PriceUnit } from '../ui/small-unit'

export type DivRateUnit = 'chaos' | 'ex'

/** The divine fractions the hover lists (Guy's pick: 0.1, 0.2, 0.3, 0.5, 0.7, 0.9). */
export const DIV_LADDER = [0.1, 0.2, 0.3, 0.5, 0.7, 0.9] as const

export interface DivRateInput {
  game: Game
  /** The player's price unit for this game. */
  unit: PriceUnit
  /** A Divine Orb in chaos (poe.ninja). */
  divine: number | null | undefined
  /** An Exalted Orb in chaos (PoE 2 only), whatever unit the player picked. */
  exalt: number | null | undefined
}

export interface DivRateRow { div: number, amount: number, text: string }
export interface DivRateView {
  unit: DivRateUnit
  /** A divine in `unit`. */
  amount: number
  /** "150 c", "404 ex": WPriceText draws the unit as its coin. */
  text: string
  /** The unit's orb, for the hover and screen readers. */
  orb: 'Chaos Orb' | 'Exalted Orb'
  ladder: DivRateRow[]
}

/** The unit the chip counts a divine in. */
export function divRateUnit (game: Game, unit: PriceUnit, exalt: number | null | undefined): DivRateUnit {
  if (game !== 'poe2' || !exalt || exalt <= 0) return 'chaos'
  return unit === 'chaos' ? 'chaos' : 'ex'
}

/** A whole number from 10 up ("1,436"), one decimal under it ("2.5", "2"). */
export function rateNumber (n: number): string {
  if (Math.abs(n) >= 10) return Math.round(n).toLocaleString('en-US')
  return String(Math.round(n * 10) / 10)
}

function priced (n: number, unit: DivRateUnit): string {
  return `${rateNumber(n)} ${unit === 'ex' ? 'ex' : 'c'}`
}

/** What the chip and its hover show, or null with no divine rate yet. */
export function divRateView (input: DivRateInput): DivRateView | null {
  const { divine, exalt } = input
  if (!divine || divine <= 0) return null
  const unit = divRateUnit(input.game, input.unit, exalt)
  const amount = unit === 'ex' ? divine / exalt! : divine
  return {
    unit,
    amount,
    text: priced(amount, unit),
    orb: unit === 'ex' ? 'Exalted Orb' : 'Chaos Orb',
    ladder: DIV_LADDER.map(div => ({ div, amount: amount * div, text: priced(amount * div, unit) }))
  }
}
