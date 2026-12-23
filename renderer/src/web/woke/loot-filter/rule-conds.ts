// Rules above the deciding one that may catch the Alt+F item first: what its
// copy doesn't say, in a player's words.
import type { BlockMatch } from './match'

// The keys a rule asks about that the copy doesn't say.
export function unknownKeys (m: BlockMatch): string[] {
  return [...new Set(m.conditions.filter(c => c.result === null).map(c => c.condition.key))]
}

// "If Vaal: 2 earlier rules" (Guy 2026-12-16; it was two lines of "can't tell
// HasVaalUniqueMod from the copy").
const KEY_WORD: Record<string, string> = { HasVaalUniqueMod: 'Vaal', IsVaalUnique: 'Vaal', Corrupted: 'corrupted', Mirrored: 'mirrored', Identified: 'identified', Scourged: 'scourged', Foulborn: 'Foulborn' }
export function maybeLabel (matches: readonly BlockMatch[]): string {
  const words = [...new Set(matches.flatMap(m => unknownKeys(m)).map(k => KEY_WORD[k] ?? k))]
  return `If ${words.join(' / ')}: ${matches.length} earlier rule${matches.length === 1 ? '' : 's'}`
}
