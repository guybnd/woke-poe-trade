// A copied quest item's name, read by the price check window at every check:
// kept apart from quest-items.ts so the window's startup code stays small.
const QUEST_RARITY = /^Rarity: Quest\s*$/

/** The name of a copied quest item (English item text), or null. */
export function questItemName (clipboard: string): string | null {
  const lines = clipboard.split(/\r?\n/)
  const at = lines.findIndex(l => QUEST_RARITY.test(l))
  if (at < 0) return null
  const name = lines[at + 1]?.trim()
  return name && !name.startsWith('--') ? name : null
}
