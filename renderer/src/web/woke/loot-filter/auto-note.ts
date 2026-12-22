// What a write nobody asked for brought, for the dock's Reload note and the
// town reminder (Guy 2026-12-22: a price write read "Safety net updated").
export type AutoWhy = 'prices' | 'net' | 'update' | 'cluster' | 'source'

const WORDS: Record<AutoWhy, string> = {
  prices: 'new prices',
  net: 'a new safety net list',
  update: 'an app update',
  cluster: 'new cluster jewel prices',
  source: 'a change to the filter you started from'
}

// "Loot filter updated with new prices and an app update."
export function autoNote (why: readonly AutoWhy[]): string {
  const words = why.map(w => WORDS[w])
  if (!words.length) return 'Loot filter updated.'
  const list = words.length === 1 ? words[0] : `${words.slice(0, -1).join(', ')} and ${words[words.length - 1]}`
  return `Loot filter updated with ${list}.`
}
