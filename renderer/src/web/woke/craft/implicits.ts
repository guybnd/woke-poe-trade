// The implicits a Vaal Orb can give a PoE 1 item (public/data/corrupted-implicits.json,
// from the game files), with the chance of each. Pure.
import { gameClassOf } from './item'

export interface ImplicitFile { texts: string[], classes: Record<string, Array<[text: number, level: number, weight: number]>> }
/** One, and its share of what the Vaal Orb can give at that item level. */
export interface ImplicitRoll { text: string, chance: number }

// The copy's "Item Class:" where the data names the class otherwise.
const CLASS: Record<string, string> = { 'Abyss Jewels': 'AbyssJewel', 'Warstaves': 'Warstaff' }

/** Those this class can get at this item level, likeliest first. */
export function implicitsFor (file: ImplicitFile, itemClass: string, itemLevel: number): ImplicitRoll[] {
  const sum = new Map<string, number>()
  for (const [t, level, weight] of file.classes[CLASS[itemClass] ?? gameClassOf(itemClass)] ?? []) {
    if (level <= itemLevel) sum.set(file.texts[t], (sum.get(file.texts[t]) ?? 0) + weight)
  }
  const total = [...sum.values()].reduce((n, w) => n + w, 0)
  return [...sum].map(([text, w]) => ({ text, chance: w / total })).sort((a, b) => b.chance - a.chance || a.text.localeCompare(b.text))
}
