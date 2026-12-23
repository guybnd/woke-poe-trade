// The area levels the Preview tab offers. PoE 1 maps run from area level 68
// (T1) to 83 (T16); PoE 2 waystones from 65 (T1) to 80 (T16).
import { isPoe2Loot } from './loot-game'

const TOP = { poe1: 83, poe2: 80 }
const levelOf = (tier: number): number => (isPoe2Loot() ? TOP.poe2 : TOP.poe1) - 16 + tier

export function previewTiers (): Array<{ value: string, label: string }> {
  return [1, 10, 16].map(t => ({ value: String(levelOf(t)), label: `T${t}` }))
}

// Where the pile drops with no area known: the widget's level. Its default is
// PoE 1's T16, which in PoE 2 is T16 as well, not a level of its own.
export function previewLevel (fallback: number): number {
  return isPoe2Loot() && fallback === TOP.poe1 ? TOP.poe2 : fallback
}
