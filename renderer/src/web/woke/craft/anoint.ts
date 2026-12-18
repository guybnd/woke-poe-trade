// Anointing an amulet in Craft (Guy, 18 Dec, pick A): pick a notable, see the
// three oils (PoE 1) or Distilled Emotions (PoE 2, instilling) it takes and
// their cost, and put "Allocates <notable>" on the card. The recipes are the
// ones Ctrl + Space lists (search/lookups/anoint-list.ts). Pure; the loader is
// anoint-load.ts.
import type { AnointRecipe } from '../search/lookups/anoint-list'

export type { AnointRecipe }

/** Only amulets take an anoint (PoE 1 talismans are amulets too). */
export const ANOINT_CLASS = /^Amulets?$/

/** The notables a copy already allocates: "Allocates X (enchant)", or an advanced copy's bare line. */
export function anointLines (text: string): string[] {
  return [...text.matchAll(/^Allocates (.+?)(?: \(enchant\))?\r?$/gm)].map(m => m[1].trim())
}

const norm = (s: string) => s.toLowerCase().replace(/[^a-z0-9%+ ]/g, ' ').replace(/\s+/g, ' ').trim()

/** The notables a search finds: name starts first, then name words, then what they do. */
export function findAnoints (list: readonly AnointRecipe[], query: string, limit = 8): AnointRecipe[] {
  const q = norm(query)
  if (!q) return []
  const words = q.split(' ')
  const rank = (r: AnointRecipe) => {
    const name = norm(r.name)
    if (name.startsWith(q)) return 0
    if (words.every(w => name.includes(w))) return 1
    const all = `${name} ${norm(r.stats.join(' '))} ${norm(r.oils.join(' '))}`
    return words.every(w => all.includes(w)) ? 2 : -1
  }
  return list.map(r => ({ r, k: rank(r) })).filter(x => x.k >= 0)
    .sort((a, b) => a.k - b.k || a.r.name.localeCompare(b.r.name)).slice(0, limit).map(x => x.r)
}

/** Why the item can't take one now, or null. */
export function anointRefusal (item: { itemClass: string, corrupted: boolean, mirrored?: boolean }): string | null {
  if (!ANOINT_CLASS.test(item.itemClass)) return 'Only amulets take an anoint.'
  if (item.corrupted) return 'The amulet is corrupted: it can\'t be anointed.'
  if (item.mirrored) return 'The amulet is mirrored: it can\'t be changed.'
  return null
}
