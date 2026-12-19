// Which game the loot filter is running for, as a plain flag the pure modules
// (categories, own lists, prices) can read without the app's game module
// (game.ts talks to the host). WidgetLootFilter sets it from activeGame;
// tests set it themselves.
import { shallowRef } from 'vue'
import { divineChaos, exaltRateRaw, priceUnit } from '../ui/small-unit'

export type LootGame = 'poe1' | 'poe2'
export const lootGame = shallowRef<LootGame>('poe1')
export const isPoe2Loot = (): boolean => lootGame.value === 'poe2'

// The Loot tab's own price unit, what every saved step price and Woke's
// floors are in: chaos, in both games (Guy 2026-12-19; PoE 2's numbers are
// in loot-numbers2.ts). Shown in the player's unit.
export function lootUnitChaos (): number | null {
  return 1
}

// The unit the Loot tab shows and types prices in: the player's pick
// (small-unit.ts), with the rates it needs; else the loot unit itself.
type Shown = { label: 'c' | 'ex' | 'div', per: number }
function shownUnit (): Shown {
  const k = 1
  const pick = priceUnit.value
  const ex = exaltRateRaw.value
  if (pick === 'div' && divineChaos.value) return { label: 'div', per: k / divineChaos.value }
  if (isPoe2Loot() && pick === 'ex' && ex) return { label: 'ex', per: k / ex }
  return { label: 'c', per: k }
}
// Its short label, and its name in words.
export const lootUnit = (): 'c' | 'ex' | 'div' => shownUnit().label
export const lootUnitName = (): string => ({ c: 'chaos', ex: 'exalts', div: 'divines' })[shownUnit().label]
// A loot unit price as the player reads and types it, and back.
export const lootToShown = (v: number): number => v * shownUnit().per
export const lootFromShown = (n: number): number => n / shownUnit().per

// A Loot tab price as text, in the player's unit: "1,200c", "12c", "1.5c",
// "0.25c", "40 ex", "0.004 div".
export function lootPriceText (v: number): string {
  const u = lootUnit()
  v = lootToShown(v)
  const sep = u === 'c' ? '' : ' '
  if (v >= 100) return `${Math.round(v).toLocaleString()}${sep}${u}`
  if (v >= 10) return `${Math.round(v)}${sep}${u}`
  if (v >= 1) return `${Number(v.toFixed(1))}${sep}${u}`
  return `${Number(v.toPrecision(2))}${sep}${u}`
}

// A Prices tab price (Guy's pick unit=A, 2026-12-15): in divines once it's
// worth one, the price check's rule ("5.3 div", "31 div"), else as
// lootPriceText. `divine`: a Divine Orb in this unit (chaos in PoE 1,
// exalts in PoE 2); none yet, the unit alone.
export function lootPriceDiv (v: number, divine: number | null | undefined): string {
  if (!(divine != null && divine > 0) || !(v >= divine) || lootUnit() === 'div') return lootPriceText(v)
  const d = v / divine
  return `${d >= 100 ? Math.round(d).toLocaleString() : d >= 10 ? Math.round(d) : Number(d.toFixed(1))} div`
}

// A divine in loot units: poe.ninja's Divine Orb, in chaos.
export function lootDivine (divineChaos: number | null | undefined): number | null {
  return divineChaos != null && divineChaos > 0 ? divineChaos : null
}

// A Loot tab section shown in this game: PoE 2's own currency and fragment
// sections end in "2" (own-lists2.ts) and stand in for PoE 1's there; the
// rest (uniques, gold, maps, rares) are shared.
export function sectionInGame (id: string, kind: string): boolean {
  const own2 = /2$/.test(id)
  if (!isPoe2Loot()) return !own2
  // Uniques and gold use the same sections in both games; every other page
  // lists only PoE 2's own.
  return own2 || kind === 'uniques' || kind === 'gold'
}
