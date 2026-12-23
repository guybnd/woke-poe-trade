// PoE 1's crafting bench mods that change what a currency may touch:
// "Prefixes / Suffixes Cannot Be Changed" and "Cannot roll Attack / Caster
// Modifiers". Which currency respects which is poewiki's Metamod table (3.30):
// - Chaos, Alteration, Scouring, Annulment, Divine and a Vaal Orb's reroll keep
//   the locked side; its open slots can still fill.
// - Augmentation, Regal and Exalted never add a blocked type. A reroll does
//   once the block itself is rerolled away: it is a suffix, so only
//   "Suffixes Cannot Be Changed" keeps it.
// - Removing a mod, or corrupting, takes no notice of the blocks.
// - Essences refuse the item.
// The lock sits on the other side, so a currency it holds back takes it off.
// "1 / 2 Prefix Modifiers cannot be changed" (3.30) lock mods picked at
// random: which ones isn't shown, so a reroll doesn't follow them; an essence
// refuses them as it does the rest. PoE 2 has none of these.
import type { CraftItem, ItemMod } from './item'
import type { CraftMod, Gen } from './pool'

export type BlockedType = 'attack' | 'caster'

export interface Metamods {
  // The sides whose mods stay.
  keeps: Gen[]
  // The mod types that can't be added.
  blocks: BlockedType[]
}

const NONE: Metamods = { keeps: [], blocks: [] }

// 3.30's wording ("Prefix Modifiers cannot be changed") and the one before it.
const LOCK = /^(?:(Prefix|Suffix)es|(Prefix|Suffix) Modifiers) Cannot Be Changed$/i
const COUNTED_LOCK = /^\d+ (?:Prefix|Suffix) Modifiers? Cannot Be Changed$/i
const BLOCK = /^Cannot roll (Attack|Caster) Mod(?:ifier)?s$/i

/** The locks and blocks among these mods. */
export function metamodsOf (game: CraftItem['game'], mods: readonly ItemMod[]): Metamods {
  if (game !== 'poe1') return NONE
  const keeps = new Set<Gen>()
  const blocks = new Set<BlockedType>()
  for (const line of mods.flatMap(m => m.lines)) {
    const lock = LOCK.exec(line)
    if (lock) keeps.add((lock[1] ?? lock[2]).toLowerCase() as Gen)
    const block = BLOCK.exec(line)
    if (block) blocks.add(block[1].toLowerCase() as BlockedType)
  }
  return keeps.size || blocks.size ? { keeps: [...keeps], blocks: [...blocks] } : NONE
}

/** The types a base's implicit keeps off it ("Cannot roll Caster Modifiers" on a
 *  Kinetic Wand). Unlike the bench's, no currency takes these away. */
export function implicitBlocks (game: CraftItem['game'], lines: readonly string[]): BlockedType[] {
  if (game !== 'poe1') return []
  return lines.flatMap(l => { const m = BLOCK.exec(l); return m ? [m[1].toLowerCase() as BlockedType] : [] })
}

/** The types the item can't roll with these mods on it: its implicit's, and its bench mod's. */
export function blocksOn (item: Pick<CraftItem, 'game' | 'mods' | 'cannotRoll'>, mods: readonly ItemMod[] = item.mods): BlockedType[] {
  return [...new Set([...item.cannotRoll ?? [], ...metamodsOf(item.game, mods).blocks])]
}

/** Whether a mod is one of the two "Cannot roll ..." ones. */
export const isBlock = (m: ItemMod) => m.lines.some(l => BLOCK.test(l))

/** The mods a currency can't take off or change: fractured ones, and a locked side's. */
export function keptMods (item: Pick<CraftItem, 'game' | 'mods'>): ItemMod[] {
  const { keeps } = metamodsOf(item.game, item.mods)
  return item.mods.filter(m => m.fractured || keeps.includes(m.gen))
}

/** The type that keeps a mod from being added, if one does. */
export const blockedBy = (mod: CraftMod, blocks: readonly BlockedType[]): BlockedType | undefined => blocks.find(b => mod[b])

/** The item's line that stops an essence, as the item words it. */
export function essenceStopper (item: Pick<CraftItem, 'game' | 'mods'>): string | undefined {
  if (item.game !== 'poe1') return undefined
  return item.mods.flatMap(m => m.lines).find(l => LOCK.test(l) || COUNTED_LOCK.test(l) || BLOCK.test(l))
}

/** "prefixes", "suffixes", or "prefixes and suffixes". */
export const sidesText = (sides: readonly Gen[]) => sides.map(s => `${s}es`).join(' and ')
/** "attack modifiers", or "attack and caster modifiers". */
export const typesText = (types: readonly BlockedType[], join = 'and') => `${types.join(` ${join} `)} modifiers`
