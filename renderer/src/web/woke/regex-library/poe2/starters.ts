// PoE 2's starter search strings: waystones, rares and runes, in a "PoE 2"
// folder of PoE 2's own list (game-list.ts). Loaded only in PoE 2 (WidgetRegexLibrary imports it).
// No "+" in the strings, as a sign or a repeat: "." stands for the sign.
import type { RegexEntry, RegexLibraryWidget, RegexList } from '../widget'
import { emptyEntry } from '../widget'

export const POE2_FOLDER = 'PoE 2'

type Starter = Pick<RegexEntry, 'name' | 'text' | 'category' | 'tags' | 'notes'>

const W = `${POE2_FOLDER}/Waystones`
const R = `${POE2_FOLDER}/Rares`
const U = `${POE2_FOLDER}/Runes`

export const POE2_STARTERS: readonly Starter[] = [
  // Waystone lines: "Waystone (Tier 15)", "Pack Size: +34%",
  // "Waystone Drop Chance: +75%", "Item Rarity: +17%".
  { name: 'Tier 15-16', text: '"tier 1[56]"', category: W, tags: ['juice'], notes: 'Waystones of tier 15 and 16.' },
  { name: 'No max res, no less recovery', text: '"!um player res|ss recovery rate"', category: W, tags: ['safe'], notes: 'Highlights waystones without "-#% maximum Player Resistances" or "Players have #% less Recovery Rate of Life and Energy Shield".' },
  { name: 'Pack size 30%+', text: '"ze: .([3-9]\\d|\\d{3})%"', category: W, tags: ['juice'], notes: 'Pack Size of 30% or more.' },
  { name: 'Waystone drops 100%+', text: '"nce: .\\d{3}%"', category: W, tags: ['juice'], notes: 'Waystone Drop Chance of 100% or more, to keep your maps going.' },
  { name: 'Item rarity 50%+', text: '"m rarity: .([5-9]\\d|\\d{3})%"', category: W, tags: ['juice'], notes: 'Item Rarity of 50% or more.' },
  // Rare gear worth a second look before the vendor.
  { name: 'Item level 82+', text: '"m level: (8[2-9]|9\\d)"', category: R, tags: ['craft'], notes: 'Bases that can roll the top tiers.' },
  { name: 'Movement speed 25%+', text: '"(2[5-9]|3\\d)% increased mov"', category: R, tags: ['keep'], notes: 'Boots with 25% movement speed or more.' },
  { name: '+ skill levels', text: '"level of all"', category: R, tags: ['keep'], notes: '"+# to Level of all Spell / Minion / Melee / Projectile Skills".' },
  { name: 'Spirit', text: '"to spirit"', category: R, tags: ['keep'], notes: '"+# to Spirit" on sceptres, body armours and amulets.' },
  { name: 'Unidentified', text: 'unidentified', category: R, tags: ['vendor'], notes: '' },
  // Rune names: "Iron Rune", "Lesser Iron Rune", "Greater Rune of Alacrity".
  { name: 'All runes', text: '"[a-z] rune\\b|rune of"', category: U, tags: [], notes: 'Every rune. Skips gear with a rune in it ("(rune)"), the Runes gems and "Socketed Runes".' },
  { name: 'Greater, Perfect and named', text: '"(greater|perfect|ancient) [a-z ]*rune|\'s? rune of"', category: U, tags: ['keep'], notes: 'Greater, Perfect and Ancient runes, and named ones like "Farrul’s Rune of Grace".' },
  { name: 'Lesser', text: '"lesser [a-z]* rune"', category: U, tags: ['vendor'], notes: 'Lesser runes, to vendor or combine.' }
]

// Adds the starters PoE 2's list (game-list.ts) doesn't hold yet (same string
// anywhere counts), once: after that, ones you delete stay deleted. With
// several library windows (`others`: their PoE 2 lists), only the first to
// get them does. Returns whether it changed.
export function addPoe2Starters (list: RegexList, others: readonly RegexList[] = []): boolean {
  if (list.starters || others.some(l => l !== list && l.starters)) return false
  if (!Array.isArray(list.entries)) list.entries = []
  const have = new Set(list.entries.map(e => e.text.trim()))
  const added: RegexEntry[] = []
  for (const s of POE2_STARTERS) {
    if (have.has(s.text)) continue
    added.push({ ...emptyEntry([...list.entries, ...added]), ...s, tags: [...s.tags] })
  }
  list.entries = [...list.entries, ...added]
  list.starters = true
  return true
}

// Before PoE 2 had a list of its own, its starters went into PoE 1's (the
// shared list). They come over to PoE 2's (game-list.ts newPoe2List); this
// takes the untouched ones (same string, folder and name, no hotkey) out of
// PoE 1's list, once. A starter you changed stays. Returns whether it changed.
export function dropOldPoe2Starters (lib: RegexLibraryWidget): boolean {
  if (!lib.poe2Starters || lib.poe2StartersMoved) return false
  // Only once the PoE 2 list holds what PoE 1's had.
  if (!lib.poe2 || !Array.isArray(lib.poe2.entries)) return false
  const shipped = new Set(POE2_STARTERS.map(s => `${s.category}
${s.name}
${s.text}`))
  const before = Array.isArray(lib.entries) ? lib.entries : []
  const kept = before.filter(e => !(e.hotkey == null && shipped.has(`${e.category}
${e.name}
${e.text}`)))
  if (kept.length !== before.length) lib.entries = kept
  lib.poe2StartersMoved = true
  return true
}
