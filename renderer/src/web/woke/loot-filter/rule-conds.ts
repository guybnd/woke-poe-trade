// The Alt+F card's "why": a rule's conditions, each with a tick, a cross or a
// "?" for what the item's copy can't tell. Game-neutral: PoE 1's card
// (SampleCard.vue) and PoE 2's (poe2/Loot2Card.vue) list them the same way.
import { conditionWords } from './ladder'
import { formatCondition } from './parse'
import type { FilterCondition } from './parse'
import type { BlockMatch, Tri } from './match'

export function tri (r: Tri): { icon: string, cls: string, title: string } {
  if (r === true) return { icon: '✓', cls: 'w-up', title: 'The item meets this' }
  if (r === false) return { icon: '✗', cls: 'w-down', title: 'The item fails this' }
  return { icon: '?', cls: 'w-faint', title: "The item's copy doesn't say" }
}

// One condition in words. A long item list names the item's own entry first.
export function conditionText (c: FilterCondition, base: string): string {
  if (c.key === 'BaseType' && c.values.length > 3) {
    const hit = c.values.find(v => v === base || base.includes(v))
    return `Item: ${hit ? `${hit} and ` : ''}${hit ? c.values.length - 1 : c.values.length} more`
  }
  // Every mod name, so the card shows which of the item's mods hit.
  return c.key === 'HasExplicitMod' ? formatCondition(c) : conditionWords(c)
}

// The keys a rule asks about that the copy doesn't say.
export function unknownKeys (m: BlockMatch): string[] {
  return [...new Set(m.conditions.filter(c => c.result === null).map(c => c.condition.key))]
}

// What the copy didn't say, in a player's words, for the Alt+F card's chip:
// "If Vaal: 2 earlier rules" (Guy 2026-12-16; it was two lines of "can't tell
// HasVaalUniqueMod from the copy").
const KEY_WORD: Record<string, string> = { HasVaalUniqueMod: 'Vaal', IsVaalUnique: 'Vaal', Corrupted: 'corrupted', Mirrored: 'mirrored', Identified: 'identified', Scourged: 'scourged', Foulborn: 'Foulborn' }
export function maybeLabel (matches: readonly BlockMatch[]): string {
  const words = [...new Set(matches.flatMap(m => unknownKeys(m)).map(k => KEY_WORD[k] ?? k))]
  return `If ${words.join(' / ')}: ${matches.length} earlier rule${matches.length === 1 ? '' : 's'}`
}
