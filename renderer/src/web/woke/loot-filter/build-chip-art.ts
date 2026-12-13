// Your build chips (Loot › Levelling): a game base's art on every weapon,
// off-hand and armour chip, and the weapons grouped by hands (Guy 2026-12-13:
// "put some icons here and maybe group it more better"). The art is a starter
// base of each class, looked up in the loaded game's item data (WIcon item=).
import { isPoe2Loot } from './loot-game'

export type WeaponGroup = 'one' | 'two' | 'ranged'
// flat: art that isn't a long weapon (talismans, traps) keeps its own angle;
// the rest is tilted onto the diagonal so a 1x3 sword fills the chip's icon.
export interface ChipArt { art: string, short: string, group?: WeaponGroup, flat?: true }

export const WEAPON_GROUPS: ReadonlyArray<{ key: WeaponGroup, label: string }> = [
  { key: 'one', label: 'One hand' },
  { key: 'two', label: 'Two hand' },
  { key: 'ranged', label: 'Ranged' }
]

// Keys are the filter's weapon classes (build-rules.ts WEAPON_CLASSES / WEAPON_CLASSES2).
const WEAPONS1: Record<string, ChipArt> = {
  'Claws': { art: 'Nailed Fist', short: 'Claws', group: 'one' },
  'Daggers': { art: 'Glass Shank', short: 'Daggers', group: 'one' },
  'Rune Daggers': { art: 'Carving Knife', short: 'Rune daggers', group: 'one' },
  'One Hand Axes': { art: 'Rusted Hatchet', short: 'Axes', group: 'one' },
  'One Hand Maces': { art: 'Driftwood Club', short: 'Maces', group: 'one' },
  'One Hand Swords': { art: 'Rusted Sword', short: 'Swords', group: 'one' },
  'Thrusting One Hand Swords': { art: 'Rusted Spike', short: 'Thrusting', group: 'one' },
  'Sceptres': { art: 'Driftwood Sceptre', short: 'Sceptres', group: 'one' },
  'Wands': { art: 'Driftwood Wand', short: 'Wands', group: 'one' },
  'Staves': { art: 'Gnarled Branch', short: 'Staves', group: 'two' },
  'Warstaves': { art: 'Iron Staff', short: 'Warstaves', group: 'two' },
  'Two Hand Axes': { art: 'Stone Axe', short: 'Axes', group: 'two' },
  'Two Hand Maces': { art: 'Driftwood Maul', short: 'Maces', group: 'two' },
  'Two Hand Swords': { art: 'Corroded Blade', short: 'Swords', group: 'two' },
  'Bows': { art: 'Short Bow', short: 'Bows', group: 'ranged' }
}
const WEAPONS2: Record<string, ChipArt> = {
  'Daggers': { art: 'Arcane Dirk', short: 'Daggers', group: 'one' },
  'Flails': { art: 'Guarded Flail', short: 'Flails', group: 'one' },
  'One Hand Axes': { art: 'Bandit Hatchet', short: 'Axes', group: 'one' },
  'One Hand Maces': { art: 'Wooden Club', short: 'Maces', group: 'one' },
  'One Hand Swords': { art: 'Cutlass', short: 'Swords', group: 'one' },
  'Sceptres': { art: 'Rattling Sceptre', short: 'Sceptres', group: 'one' },
  'Spears': { art: 'Hardwood Spear', short: 'Spears', group: 'one' },
  'Wands': { art: 'Withered Wand', short: 'Wands', group: 'one' },
  'Quarterstaves': { art: 'Wrapped Quarterstaff', short: 'Quarterstaves', group: 'two' },
  'Staves': { art: 'Ashen Staff', short: 'Staves', group: 'two' },
  'Talismans': { art: 'Alpha Talisman', short: 'Talismans', group: 'two', flat: true },
  'Two Hand Axes': { art: 'Jagged Greataxe', short: 'Axes', group: 'two' },
  'Two Hand Maces': { art: 'Felled Greatclub', short: 'Maces', group: 'two' },
  'Two Hand Swords': { art: 'Arming Longsword', short: 'Swords', group: 'two' },
  'Bows': { art: 'Crude Bow', short: 'Bows', group: 'ranged' },
  'Crossbows': { art: 'Makeshift Crossbow', short: 'Crossbows', group: 'ranged' },
  'Traps': { art: 'Clay Trap', short: 'Traps', group: 'ranged', flat: true }
}
// Off-hand kinds (levelling-gear.ts offHandKinds keys).
const OFF1: Record<string, ChipArt> = {
  Shields: { art: 'Splintered Tower Shield', short: 'Shields' },
  Quivers: { art: 'Serrated Arrow Quiver', short: 'Quivers' }
}
const OFF2: Record<string, ChipArt> = {
  Shields: { art: 'Splintered Tower Shield', short: 'Shields' },
  Bucklers: { art: 'Wooden Buckler', short: 'Bucklers' },
  Foci: { art: 'Twig Focus', short: 'Foci' },
  Quivers: { art: 'Broadhead Quiver', short: 'Quivers' }
}
// Defences (levelling-gear.ts DEFENCE_CHIPS labels): a plain body armour of each.
const DEF1: Record<string, string> = { 'Armour': 'Plate Vest', 'Evasion': 'Shabby Jerkin', 'Energy shield': 'Simple Robe' }
const DEF2: Record<string, string> = { 'Armour': 'Rusted Cuirass', 'Evasion': 'Leather Vest', 'Energy shield': 'Tattered Robe' }

const weapons = (): Record<string, ChipArt> => isPoe2Loot() ? WEAPONS2 : WEAPONS1
export const weaponArt = (cls: string): ChipArt => weapons()[cls] ?? { art: cls, short: cls, group: 'one' }
export const offHandArt = (key: string): ChipArt => (isPoe2Loot() ? OFF2 : OFF1)[key] ?? { art: key, short: key }
export const defenceArt = (label: string): string => (isPoe2Loot() ? DEF2 : DEF1)[label] ?? label

// This game's weapon classes split by hands, in the game's own order; empty groups left out.
export function groupWeapons (classes: string[]): Array<{ key: WeaponGroup, label: string, classes: string[] }> {
  return WEAPON_GROUPS
    .map(g => ({ ...g, classes: classes.filter(c => weaponArt(c).group === g.key) }))
    .filter(g => g.classes.length)
}

// Exposed for the art test: every class and kind of both games.
export const CHIP_ART_TABLES = { WEAPONS1, WEAPONS2, OFF1, OFF2, DEF1, DEF2 }
