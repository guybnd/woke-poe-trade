// Which game the loot filter is running for, as a plain flag the pure modules
// (categories, own lists, prices) can read without the app's game module
// (game.ts talks to the host). WidgetLootFilter sets it from activeGame;
// tests set it themselves.
import { shallowRef } from 'vue'
import { worthADivine } from '../ui/format'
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

// The unit the Loot tab shows and types a price in: the player's pick
// (small-unit.ts), with the rates it needs; else chaos. PoE 2 with Chaos
// picked mixes by size (Guy 2026-12-19): under 1c in exalts, so a price
// never reads "0.1c". Give the price (in chaos) to get its unit: worth a
// divine or more, it reads in divines in both games, whatever the pick (Guy
// 2026-12-22: "25,298 ex" says nothing; 1.9 div does). A Divine Orb is never
// priced in itself: give its name and it stays in the small unit.
export type LootLabel = 'c' | 'ex' | 'div'
type Shown = { label: LootLabel, per: number }
function shownUnit (v?: number, name?: string): Shown {
  const pick = priceUnit.value
  const ex = exaltRateRaw.value
  const div = divineChaos.value
  if (pick === 'div' && div) return { label: 'div', per: 1 / div }
  if (div && v != null && v > 0 && name !== 'Divine Orb' && worthADivine(v, div)) return { label: 'div', per: 1 / div }
  if (isPoe2Loot() && ex && (pick === 'ex' || (pick === 'chaos' && v != null && v < 1))) return { label: 'ex', per: 1 / ex }
  return { label: 'c', per: 1 }
}
const perOf = (label: LootLabel): number => label === 'div' && divineChaos.value ? 1 / divineChaos.value : label === 'ex' && exaltRateRaw.value ? 1 / exaltRateRaw.value : 1
// Its short label, and its name in words.
export const lootUnit = (v?: number, name?: string): LootLabel => shownUnit(v, name).label
export const lootUnitName = (v?: number, name?: string): string => ({ c: 'chaos', ex: 'exalts', div: 'divines' })[shownUnit(v, name).label]
// A price in chaos as the player reads and types it; and a number typed in
// `label` (the unit it was shown in) back in chaos.
export const lootToShown = (v: number, name?: string): number => v * shownUnit(v, name).per
export const lootFromShown = (n: number, label: LootLabel = lootUnit()): number => n / perOf(label)
// A price in chaos as a number in `label`.
export const lootIn = (v: number, label: LootLabel): number => v * perOf(label)

// A Loot tab price as text, in the player's unit: "12c", "1.5c", "0.25c",
// "40 ex", "0.004 div"; a divine or more in divines: "1.9 div", "130 div".
export function lootPriceText (v: number, name?: string): string {
  const u = lootUnit(v, name)
  v = lootToShown(v, name)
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
// Uniques PoE 2 doesn't have: Foulborn, replicas, special rolls and linked sockets.
const POE1_UNIQUES = new Set(['uniqfoul', 'uniqrep', 'uniqspec', 'uniqlinks'])
export function sectionInGame (id: string, kind: string): boolean {
  const own2 = /2$/.test(id)
  if (!isPoe2Loot()) return !own2
  // Uniques and gold use the same sections in both games; every other page
  // lists only PoE 2's own.
  return own2 || (kind === 'uniques' && !POE1_UNIQUES.has(id)) || kind === 'gold'
}
