// Rules above the deciding one that may catch the Alt+F item first: what its
// copy doesn't say, in a player's words.
import type { BlockMatch } from './match'

// The keys a rule asks about that the copy doesn't say.
export function unknownKeys (m: BlockMatch): string[] {
  return [...new Set(m.conditions.filter(c => c.result === null).map(c => c.condition.key))]
}

// "If Vaal: 2 earlier rules" (it was two lines of "can't tell
// HasVaalUniqueMod from the copy").
const KEY_WORD: Record<string, string> = { HasVaalUniqueMod: 'Vaal', IsVaalUnique: 'Vaal', Corrupted: 'corrupted', Mirrored: 'mirrored', Identified: 'identified', Scourged: 'scourged', Foulborn: 'Foulborn', HasExplicitMod: 'certain mods', AnyEnchantment: 'enchanted', TwiceCorrupted: 'twice corrupted', FracturedItem: 'fractured', SynthesisedItem: 'synthesised', HasInfluence: 'influence', UnidentifiedItemTier: 'item tier' }
// A condition's name in words: "WaystoneTier" is waystone tier.
export const keyWord = (k: string): string => KEY_WORD[k] ?? k.replace(/([a-z])([A-Z])/g, '$1 $2').toLowerCase()
export function maybeLabel (matches: readonly BlockMatch[]): string {
  const words = [...new Set(matches.flatMap(m => unknownKeys(m)).map(keyWord))]
  return `If ${words.join(' / ')}: ${matches.length} earlier rule${matches.length === 1 ? '' : 's'}`
}
