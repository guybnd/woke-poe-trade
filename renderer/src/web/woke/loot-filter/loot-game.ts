// Which game the loot filter is running for, as a plain flag the pure modules
// (categories, own lists, prices) can read without the app's game module
// (game.ts talks to the host). WidgetLootFilter sets it from activeGame;
// tests set it themselves.
import { shallowRef } from 'vue'

export type LootGame = 'poe1' | 'poe2'
export const lootGame = shallowRef<LootGame>('poe1')
export const isPoe2Loot = (): boolean => lootGame.value === 'poe2'

// The Loot tab's price unit: chaos in PoE 1, Exalted Orbs in PoE 2
// (own-lists2.ts). Its short label, and its name in words.
export const lootUnit = (): 'c' | 'ex' => isPoe2Loot() ? 'ex' : 'c'
export const lootUnitName = (): string => isPoe2Loot() ? 'exalts' : 'chaos'

// A Loot tab price as text: "1,200c", "12c", "1.5c", "0.25c" (exalts in PoE 2).
export function lootPriceText (v: number): string {
  const u = lootUnit()
  const sep = u === 'ex' ? ' ' : ''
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
  if (!(divine != null && divine > 0) || !(v >= divine)) return lootPriceText(v)
  const d = v / divine
  return `${d >= 100 ? Math.round(d).toLocaleString() : d >= 10 ? Math.round(d) : Number(d.toFixed(1))} div`
}

// The live divine rate in the Loot tab's unit: poe.ninja's Divine Orb (chaos)
// as is in PoE 1, over the Exalted Orb's in PoE 2.
export function lootDivine (divineChaos: number | null | undefined, exaltChaos: number | null | undefined): number | null {
  if (!(divineChaos != null && divineChaos > 0)) return null
  if (!isPoe2Loot()) return divineChaos
  return exaltChaos != null && exaltChaos > 0 ? divineChaos / exaltChaos : null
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
