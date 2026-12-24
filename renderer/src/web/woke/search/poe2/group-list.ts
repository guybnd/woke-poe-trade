// The groups a PoE 2 search can show, in the order they come: the palette's
// cog and Settings > Search list these (PoE 1's: SEARCH_GROUPS). Only names,
// so PoE 2's answers aren't loaded to list them.
import { MOD_GROUP, WEB_GROUP } from '../groups'
import type { GroupInfo } from '../groups'

const NAMES: Array<string | [name: string, note: string]> = [
  // items.ts
  'Uniques', 'Base types', 'Gems', 'Waystones', 'Runes and soul cores', 'Omens', 'Currency', 'More items',
  'Where to get gems', [MOD_GROUP, 'type part of a mod'], ['Runes and cores with this mod', 'type part of a mod'],
  'Mod tiers', 'Tools', 'Currency Exchange', 'Atlas', 'Maps', 'Uncut gems', 'Countdowns', 'Vendor recipes',
  'Omen guide', 'Essences', 'Vaal Orb outcomes', 'Socketables', 'Your sales', 'Juice', 'Deaths',
  'Bases', 'Mods', 'Trade', ['Items', 'charms and flasks'], 'Trials', ['Unidentified', 'what an unidentified unique can be'],
  ['Instilling', 'emotion cost, cheapest first'], ['Keywords', 'a tooltip keyword, and what mentions it'],
  'Quest items', 'Passives', 'Passive tree', 'Megalomaniac', 'Mageblood lookup', 'Campaign zones', 'Run timer',
  'Loot filter', 'Bosses', 'Where it drops', 'Your build', 'Your saved items', 'Do it now', 'Settings',
  [WEB_GROUP, 'poe2wiki and poe2db']
]
export const POE2_SEARCH_GROUPS: readonly GroupInfo[] = NAMES.map(n => {
  const [name, note] = typeof n === 'string' ? [n] : n
  return { id: name, name, mode: 'folded', note }
})
