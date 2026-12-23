// Base ranks, the paper doll (Guy's pick B, 2026-12-01): which bases a view
// shows, in what order, and which moves a rank choice makes. Kept apart from
// BaseRanks.vue so it can be tested.
import type { GearMove } from './gear-drop'
import { isPoe2Loot } from './loot-game'

// A base's place: a rank, an exotic lane, no rank, or Never.
export type RankLane = 'exotichi' | 'exotic' | 'r1' | 'r2' | 'r3' | 'none' | 'never'
export const LANE_ORDER: RankLane[] = ['exotichi', 'exotic', 'r1', 'r2', 'r3', 'none', 'never']

export interface LaneDef { key: RankLane, label: string, colour: string, glyph: 'star' | 'star2' | 'hex1' | 'hex2' | 'hex3' | 'dash' | 'cross', key1?: string }
// Classic colours: exotic pink as the filter paints it, ranks gold to bronze.
export const LANES: LaneDef[] = [
  { key: 'exotichi', label: 'Exotic, valuable', colour: '#ff4fd0', glyph: 'star', key1: 'Shift+1' },
  { key: 'exotic', label: 'Exotic', colour: '#ff8fc0', glyph: 'star2', key1: 'Shift+2' },
  { key: 'r1', label: 'Rank 1', colour: '#f0d27a', glyph: 'hex1', key1: '1' },
  { key: 'r2', label: 'Rank 2', colour: '#d2cab6', glyph: 'hex2', key1: '2' },
  { key: 'r3', label: 'Rank 3', colour: '#c8925e', glyph: 'hex3', key1: '3' },
  { key: 'none', label: 'Unranked', colour: '#8a8070', glyph: 'dash', key1: '0' },
  { key: 'never', label: 'Never', colour: '#d46a5a', glyph: 'cross', key1: 'X' }
]
export const LANE_BY_KEY = Object.fromEntries(LANES.map(l => [l.key, l])) as Record<RankLane, LaneDef>

// A lane in a tooltip, Never with what it does: levelling and special gear
// (PoE 1's) keep their own rules, which come first.
const NEVER_TIP = () => isPoe2Loot() ? 'Hides the base in maps.' : 'Hides the base in maps, except special ones such as white influenced gear.'
export const laneTip = (l: LaneDef, first = l.label): string => l.key === 'never' ? `${first}\n${NEVER_TIP()}` : first

// The ranks a base can take: exotic bases have the two exotic lanes and no
// Unranked (an unranked exotic base is just Exotic); the rest have no exotic.
export function choicesFor (exotic: boolean): RankLane[] {
  return exotic ? ['exotichi', 'exotic', 'r1', 'r2', 'r3', 'never'] : ['r1', 'r2', 'r3', 'none', 'never']
}

const isExotic = (l: string) => l === 'exotic' || l === 'exotichi'

// The moves (as Base ranks' applyMove takes them) that put a base from one
// lane into another. Into an exotic lane from a rank it first drops the rank,
// so the Exotic rules' own list shows it again.
export function movesFor (from: RankLane, to: RankLane, exotic: boolean): GearMove[] {
  if (from === to) return []
  if (isExotic(to)) {
    if (!exotic) return []
    return isExotic(from) ? [to] : ['none', to]
  }
  if (exotic && to === 'none') return []
  return [to]
}

// Keys on a picked set: 1 2 3 ranks, 0 unranked, X or Delete never, Shift+1
// and Shift+2 the exotic lanes.
export function laneOfKey (code: string, shift: boolean): RankLane | null {
  if (shift && code === 'Digit1') return 'exotichi'
  if (shift && code === 'Digit2') return 'exotic'
  if (shift) return null
  return ({ Digit1: 'r1', Digit2: 'r2', Digit3: 'r3', Digit0: 'none', KeyX: 'never', Delete: 'never' } as Record<string, RankLane>)[code] ?? null
}

// The doll's slots, each one or more game categories.
export interface DollSlot { key: string, label: string, cats: string[], x: number, y: number, w: number, h: number }
export const ONE_HAND = ['Claw', 'Dagger', 'Rune Dagger', 'One-Handed Sword', 'One-Handed Axe', 'One-Handed Mace', 'Sceptre', 'Wand']
export const TWO_HAND = ['Bow', 'Staff', 'Warstaff', 'Two-Handed Sword', 'Two-Handed Axe', 'Two-Handed Mace']
export const WEAPONS = [...ONE_HAND, ...TWO_HAND]
// Inventory cells: the weapon left, body in the middle, rings beside it.
export const DOLL: DollSlot[] = [
  { key: 'weapon', label: 'Weapons', cats: WEAPONS, x: 0, y: 1, w: 2, h: 4 },
  { key: 'helm', label: 'Helmets', cats: ['Helmet'], x: 3, y: 0, w: 2, h: 2 },
  { key: 'amulet', label: 'Amulets', cats: ['Amulet'], x: 5, y: 1.5, w: 1, h: 1 },
  { key: 'ringL', label: 'Rings', cats: ['Ring'], x: 2, y: 3, w: 1, h: 1 },
  { key: 'body', label: 'Body armours', cats: ['Body Armour'], x: 3, y: 2, w: 2, h: 3 },
  { key: 'ringR', label: 'Rings', cats: ['Ring'], x: 5, y: 3, w: 1, h: 1 },
  { key: 'shield', label: 'Shields', cats: ['Shield'], x: 6, y: 1, w: 2, h: 4 },
  { key: 'gloves', label: 'Gloves', cats: ['Gloves'], x: 0, y: 5.2, w: 2, h: 2 },
  { key: 'belt', label: 'Belts', cats: ['Belt'], x: 3, y: 5.2, w: 2, h: 1 },
  { key: 'boots', label: 'Boots', cats: ['Boots'], x: 6, y: 5.2, w: 2, h: 2 }
]
// Both ring cells are one slot.
export const slotKey = (k: string) => k.startsWith('ring') ? 'ring' : k
export const KIND_LABEL: Record<string, string> = {
  'Claw': 'Claws',
  'Dagger': 'Daggers',
  'Rune Dagger': 'Rune daggers',
  'One-Handed Sword': 'One hand swords',
  'One-Handed Axe': 'One hand axes',
  'One-Handed Mace': 'One hand maces',
  'Sceptre': 'Sceptres',
  'Wand': 'Wands',
  'Bow': 'Bows',
  'Staff': 'Staves',
  'Warstaff': 'Warstaves',
  'Two-Handed Sword': 'Two hand swords',
  'Two-Handed Axe': 'Two hand axes',
  'Two-Handed Mace': 'Two hand maces',
  'Quiver': 'Quivers',
  // PoE 2's categories (its item data names them "One Hand Sword").
  'One Hand Sword': 'One hand swords',
  'One Hand Axe': 'One hand axes',
  'One Hand Mace': 'One hand maces',
  'Flail': 'Flails',
  'Spear': 'Spears',
  'Talisman': 'Talismans',
  'Crossbow': 'Crossbows',
  'Two Hand Sword': 'Two hand swords',
  'Two Hand Axe': 'Two hand axes',
  'Two Hand Mace': 'Two hand maces',
  'Focus': 'Foci',
  'Buckler': 'Bucklers',
  'TrapTool': 'Traps'
}
// All gear's categories, folded, in doll order then each weapon kind.
export const GROUPS: Array<{ key: string, label: string, cats: string[] }> = [
  { key: 'helm', label: 'Helmets', cats: ['Helmet'] },
  { key: 'body', label: 'Body armours', cats: ['Body Armour'] },
  { key: 'gloves', label: 'Gloves', cats: ['Gloves'] },
  { key: 'boots', label: 'Boots', cats: ['Boots'] },
  { key: 'shield', label: 'Shields', cats: ['Shield'] },
  { key: 'amulet', label: 'Amulets', cats: ['Amulet'] },
  { key: 'ring', label: 'Rings', cats: ['Ring'] },
  { key: 'belt', label: 'Belts', cats: ['Belt'] },
  { key: 'quiver', label: 'Quivers', cats: ['Quiver'] },
  ...WEAPONS.map(c => ({ key: c, label: KIND_LABEL[c], cats: [c] }))
]

// The categories a view shows: a weapon kind, a slot, or everything.
export function catsOf (slot: string | null, kind: string | null): string[] | null {
  if (kind) return [kind]
  if (!slot) return null
  const v = gearView()
  if (slot === 'weapon') return v.weapons
  return v.doll.find(d => slotKey(d.key) === slot)?.cats ?? v.groups.find(g => g.key === slot)?.cats ?? null
}

// PoE 2's weapon kinds (Guy 2026-12-12: the doll's weapon slot and most kind
// tiles were empty, PoE 1's "One-Handed Sword" isn't a PoE 2 category). Off
// hands: shields, bucklers and foci share the right hand cell.
export const ONE_HAND2 = ['Dagger', 'One Hand Sword', 'One Hand Axe', 'One Hand Mace', 'Flail', 'Spear', 'Sceptre', 'Wand', 'TrapTool']
export const TWO_HAND2 = ['Bow', 'Crossbow', 'Staff', 'Warstaff', 'Talisman', 'Two Hand Sword', 'Two Hand Axe', 'Two Hand Mace']
const WEAPONS2 = [...ONE_HAND2, ...TWO_HAND2]
const OFF_HAND2 = ['Shield', 'Buckler', 'Focus']
const DOLL2: DollSlot[] = DOLL.map(d => d.key === 'weapon' ? { ...d, cats: WEAPONS2 } : d.key === 'shield' ? { ...d, label: 'Off hands', cats: OFF_HAND2 } : d)
const GROUPS2 = [
  ...GROUPS.filter(g => g.key !== 'shield' && !WEAPONS.includes(g.key)).flatMap(g => g.key === 'amulet' ? [...OFF_HAND2.map(c => ({ key: c, label: KIND_LABEL[c], cats: [c] })), g] : [g]),
  ...WEAPONS2.map(c => ({ key: c, label: c === 'Warstaff' ? 'Quarterstaves' : KIND_LABEL[c], cats: [c] }))
]
const VIEW1 = { oneHand: ONE_HAND, twoHand: TWO_HAND, weapons: WEAPONS, doll: DOLL, groups: GROUPS, kindRow: [...ONE_HAND, ...TWO_HAND, 'Quiver'], weaponArt: 'Two-Handed Sword' }
const VIEW2 = { oneHand: ONE_HAND2, twoHand: TWO_HAND2, weapons: WEAPONS2, doll: DOLL2, groups: GROUPS2, kindRow: [...ONE_HAND2, ...TWO_HAND2, 'Quiver'], weaponArt: 'Two Hand Sword' }
// The doll, kinds and folds for the game the loot filter runs for.
export const gearView = () => isPoe2Loot() ? VIEW2 : VIEW1
// A kind's label: PoE 2 calls its warstaves quarterstaves.
export const kindLabel = (k: string): string => isPoe2Loot() && k === 'Warstaff' ? 'Quarterstaves' : KIND_LABEL[k] ?? k

// Rows in rank order, then highest drop level first, then by name.
export function sortBases (bases: readonly string[], lane: (b: string) => RankLane, level: (b: string) => number): string[] {
  return [...bases].sort((a, b) => LANE_ORDER.indexOf(lane(a)) - LANE_ORDER.indexOf(lane(b)) || level(b) - level(a) || a.localeCompare(b))
}
