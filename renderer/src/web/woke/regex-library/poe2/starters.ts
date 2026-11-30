// PoE 2's starter search strings: waystones, rares and runes, in a "PoE 2"
// folder of the library. Loaded only in PoE 2 (WidgetRegexLibrary imports it).
// No "+" in the strings, as a sign or a repeat: "." stands for the sign.
import type { RegexEntry, RegexLibraryWidget } from '../widget'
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
  { name: 'No max res, no less recovery', text: '"!um player res|ry rate of l"', category: W, tags: ['safe'], notes: 'Highlights waystones without "-#% maximum Player Resistances" or "Players have #% less Recovery Rate of Life and Energy Shield".' },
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
  { name: 'All runes', text: '"[a-z] rune|rune of"', category: U, tags: [], notes: 'Every rune. Gear with a rune in it shows "(rune)", which this skips.' },
  { name: 'Greater and Perfect', text: '"(greater|perfect) [a-z ]*rune"', category: U, tags: ['keep'], notes: 'The runes worth selling or keeping.' },
  { name: 'Lesser', text: '"lesser [a-z]* rune"', category: U, tags: ['vendor'], notes: 'Lesser runes, to vendor or combine.' }
]

// Adds the starters the library doesn't hold yet (same string anywhere counts),
// once: after that, ones you delete stay deleted. Returns whether it changed.
export function addPoe2Starters (lib: RegexLibraryWidget): boolean {
  if (lib.poe2Starters) return false
  if (!Array.isArray(lib.entries)) lib.entries = []
  const have = new Set(lib.entries.map(e => e.text.trim()))
  const added: RegexEntry[] = []
  for (const s of POE2_STARTERS) {
    if (have.has(s.text)) continue
    added.push({ ...emptyEntry([...lib.entries, ...added]), ...s, tags: [...s.tags] })
  }
  lib.entries = [...lib.entries, ...added]
  lib.poe2Starters = true
  return true
}
