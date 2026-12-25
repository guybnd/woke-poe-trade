// The hovered item as the Craft tool sees it: rarity, item level, kind of
// gear and its prefixes and suffixes, read from the advanced copy (Ctrl+Alt+C,
// which the overlay's item key sends). Same reading in both games: the copy
// heads each mod with { Prefix Modifier "Name" (Tier: 3) — Tags }.
import type { ParsedItem } from '@/parser'
import { ItemRarity } from '@/parser'
import { POE1_JEWEL_KIND, tierClassKey } from '@/web/woke/ui/tooltip/mod-tiers'
import { implicitBlocks, type BlockedType } from './metamods'
import type { CraftGame, CraftMod, CraftModFile, Gen, ModPool } from './pool'
import { implicitLines } from './weapon'

export type Rarity = 'normal' | 'magic' | 'rare' | 'unique'

export interface ItemMod {
  gen: Gen
  name: string
  tier?: number
  // The mod's lines as the item shows them, "+94(85-99) to maximum Life".
  lines: string[]
  tags: string[]
  fractured: boolean
  crafted: boolean
  desecrated: boolean
  // An unrevealed desecrated mod (PoE 2): takes a slot, no stats yet.
  unrevealed: boolean
  // The data's mod, when found: its family keeps others of the family out.
  mod?: CraftMod
  // A unique's own modifier ("{ Unique Modifier }"): fixed, no tier, no side.
  unique?: boolean
  // An unrevealed mod the Craft tool's simulator added: what the bone allows at the Well.
  veil?: { lord?: string, minLevel?: number }
  // A Forgemark (PoE 2): what the Reforging Bench turns it into. forge and blood
  // replaced the mod (no lines); upgrade keeps it and raises its tier.
  mark?: { kind: 'forge' | 'upgrade' | 'blood', grade?: 'Greater' | 'Perfect', minLevel?: number, vial?: string }
}

export interface CraftItem {
  game: CraftGame
  name: string
  base: string
  itemClass: string
  rarity: Rarity
  itemLevel: number
  corrupted: boolean
  mirrored: boolean
  fractured: boolean
  // Quality in %, as the copy shows it.
  quality: number
  mods: ItemMod[]
  // The data's kind of gear ("Helmets_str_int"), null for one it has no list for.
  kind: string | null
  // More room than the rarity gives (a PoE 2 rune: "1 Suffix Modifier allowed").
  extraSlots?: Partial<Record<Gen, number>>
  // The room its base gives or takes, of an implicit ("-1 Prefix Modifier allowed" on a Gloam Ring).
  baseRoom?: Partial<Record<Gen, number>>
  // The mod types its implicit keeps off it (PoE 1: "Cannot roll Caster Modifiers" on a Kinetic Wand).
  cannotRoll?: BlockedType[]
}

// "1 Suffix Modifier allowed" (a PoE 2 rune), "+1 Prefix Modifier allowed" (a crafted Liquid
// Emotion mod), "-3 Suffix Modifiers allowed" (a base's implicit): more or less room on that side.
const ROOM = /^([+-]?\d+) (Prefix|Suffix) Modifiers? allowed$/

/** The room these lines give or take; undefined when they say nothing of it. */
export function roomIn (lines: readonly string[]): Partial<Record<Gen, number>> | undefined {
  let out: Partial<Record<Gen, number>> | undefined
  for (const line of lines) {
    const r = ROOM.exec(line.trim())
    if (!r) continue
    const side: Gen = r[2] === 'Prefix' ? 'prefix' : 'suffix'
    out = { ...out, [side]: (out?.[side] ?? 0) + Number(r[1]) }
  }
  return out
}

type Room = Partial<Record<Gen, number>> | undefined
/** Room taken back. */
export function lessRoom (has: Room, x: Room): Room {
  if (!x) return has
  const prefix = (has?.prefix ?? 0) - (x.prefix ?? 0)
  const suffix = (has?.suffix ?? 0) - (x.suffix ?? 0)
  return prefix || suffix ? { prefix, suffix } : undefined
}
/** With other mods, changed by hand: the room one gave goes with it, and it's
 *  a fractured item only while one of them is. */
export function changed<T extends CraftItem> (item: T, mods: ItemMod[]): T {
  const now = roomIn(mods.flatMap(m => m.lines))
  const gave = lessRoom(roomIn(item.mods.flatMap(m => m.lines)), now)
  return { ...item, mods, fractured: stillFractured(item, mods), extraSlots: lessRoom(item.extraSlots, gave) }
}

const RARITY: Partial<Record<ItemRarity, Rarity>> = {
  [ItemRarity.Normal]: 'normal',
  [ItemRarity.Magic]: 'magic',
  [ItemRarity.Rare]: 'rare',
  [ItemRarity.Unique]: 'unique'
}

// { Fractured Crafted Suffix Modifier "of Calamity" (Tier: 3) — Attack, Critical }
// { Master Crafted Prefix Modifier "Upgraded" (Rank: 2) — Life }
// { Desecrated Prefix Modifier "Abyssal" (Tier: 1) }, { Unrevealed Desecrated Suffix Modifier }
const HEADER = /^\{ (?<kinds>[^"{}]*?)\b(?<gen>Prefix|Suffix|Unique) Modifier(?: "(?<name>[^"]*)")?(?: \((?:Tier|Rank): (?<tier>\d+)\))?(?: [—-] (?<tags>[^}]*))? \}$/

// The copy's "Item Class:" -> the game's class name the data uses (PoE 2's runes, corruption list).
const CLASS_NAMES: Record<string, string> = {
  Quarterstaves: 'Warstaff', Staves: 'Staff', Foci: 'Focus', Boots: 'Boots', Gloves: 'Gloves', Traps: 'TrapTool'
}
export const gameClassOf = (copyClass: string) => CLASS_NAMES[copyClass] ?? copyClass.replace(/s$/, '')

/** The prefixes and suffixes in an advanced copy, in its order. */
export function readItemMods (text: string): ItemMod[] {
  const out: ItemMod[] = []
  let current: ItemMod | null = null
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim()
    if (line.startsWith('{')) {
      const m = HEADER.exec(line)
      current = null
      if (!m?.groups) continue
      const kinds = m.groups.kinds.toLowerCase()
      current = {
        gen: m.groups.gen === 'Suffix' ? 'suffix' : 'prefix',
        ...(m.groups.gen === 'Unique' ? { unique: true } : {}),
        name: m.groups.name ?? '',
        tier: m.groups.tier ? Number(m.groups.tier) : undefined,
        lines: [],
        tags: m.groups.tags ? m.groups.tags.split(',').map(t => t.trim()).filter(Boolean) : [],
        fractured: kinds.includes('fractured'),
        crafted: kinds.includes('crafted'),
        desecrated: kinds.includes('desecrated'),
        unrevealed: kinds.includes('unrevealed')
      }
      out.push(current)
      continue
    }
    if (line.startsWith('--------') || !line) { current = null; continue }
    // Reminder text "(Life Leech is ...)" is no mod line.
    if (current && !line.startsWith('(')) {
      if (/ \(fractured\)$/.test(line)) current.fractured = true
      if (/ \(desecrated\)$/.test(line)) current.desecrated = true
      // "— Unscalable Value": the copy's note on a fixed unique line, not its text.
      current.lines.push(line.replace(/ \((?:fractured|crafted|desecrated|augmented)\)$/, '').replace(/ — Unscalable Value$/, ''))
    }
  }
  return out
}

/** The corruption enchantments on a copy: a plain one's "(enchant)" lines, an
 *  advanced one's lines under "{ Corruption Enhancement }"; not an anointment's
 *  "Allocates" (its header is "{ Enhancement }"). */
export function enchantLines (text: string): string[] {
  const out: string[] = []
  let on = false
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim()
    if (line.startsWith('{')) { on = /^\{ Corruption Enhancement\b/.test(line); continue }
    if (line.startsWith('--------') || !line) { on = false; continue }
    if ((on || / \(enchant\)$/.test(line)) && !/^(?:Allocates |\()/.test(line)) out.push(line.replace(/ \(enchant\)$/, ''))
  }
  return out
}

/** Whether the item is still a fractured one with these mods: one of them is, or
 *  its copy says "Fractured Item" without marking which mod. */
export const stillFractured = (item: Pick<CraftItem, 'fractured' | 'mods'>, mods: readonly ItemMod[]) =>
  mods.some(m => m.fractured) || (item.fractured && mods.length > 0 && !item.mods.some(m => m.fractured))

/** An item's kind of gear in the data ("Helmets_str_int"), or null. PoE 2's
 *  is poe2/kind.ts, loaded on demand. */
export type KindOf = (item: ParsedItem, file: CraftModFile) => string | null

// PoE 1's jewels: one mod list per base (mod-tiers.ts, build-mod-tiers.mjs JEWEL_KINDS).
export { POE1_JEWEL_KIND }

/** PoE 1: the item's class and defences (the price check's tier tables do the same); a jewel by its base. */
export const poe1KindOf: KindOf = (item, file) => {
  const jewel = POE1_JEWEL_KIND[item.info.refName]
  if (jewel) return Object.prototype.hasOwnProperty.call(file.classes, jewel) ? jewel : null
  const key = tierClassKey(item.category, {
    ar: item.armourAR ? [1, 1] : undefined,
    ev: item.armourEV ? [1, 1] : undefined,
    es: item.armourES ? [1, 1] : undefined,
    wd: item.armourWARD ? [1, 1] : undefined
  })
  return key && Object.prototype.hasOwnProperty.call(file.classes, key) ? key : null
}

// The item's own name: the line after "Rarity:" ("Glyph Turn" on a rare,
// "Crackling Temple Maul of the Brute" on a magic item).
const nameOf = (text: string) => /^Rarity: .+\r?\n(.+)$/m.exec(text)?.[1]?.trim() ?? ''
// A unique's base: the line under its name ("Edyrn's Tusks" / "Ironclad Vestments").
const uniqueBaseOf = (text: string) => /^Rarity: Unique\r?\n.+\r?\n(.+)$/m.exec(text)?.[1]?.trim()
const itemClassOf = (text: string) => /^Item Class: (.+)$/m.exec(text)?.[1]?.trim() ?? ''
// PoE 2 1.0 names three kinds of shield on a copy; the data's runes,
// corruptions, bones and orbs all list them as one class, Shields.
const SHIELDS_2 = /^(?:Tower Shields|Targes|Crest Shields)$/

export function readCraftItem (game: CraftGame, text: string, item: ParsedItem, file: CraftModFile, kindOf: KindOf): CraftItem {
  const itemClass = itemClassOf(text) || (item.category ?? '')
  const implicits = implicitLines(text)
  const cannotRoll = implicitBlocks(game, implicits)
  const baseRoom = roomIn(implicits)
  return {
    game,
    name: nameOf(text) || item.info.refName,
    base: (item.rarity === ItemRarity.Unique ? uniqueBaseOf(text) : undefined) ?? item.info.refName,
    itemClass: game === 'poe2' && SHIELDS_2.test(itemClass) ? 'Shields' : itemClass,
    rarity: (item.rarity && RARITY[item.rarity]) ?? 'normal',
    itemLevel: item.itemLevel ?? 1,
    corrupted: item.isCorrupted,
    mirrored: item.isMirrored ?? false,
    fractured: item.isFractured ?? false,
    quality: Number(/^Quality: \+(\d+)%/m.exec(text)?.[1] ?? 0),
    mods: readItemMods(text),
    kind: kindOf(item, file),
    ...(cannotRoll.length ? { cannotRoll } : {}),
    ...(baseRoom ? { baseRoom } : {})
  }
}

/** Each item mod with the data's mod it is, where the data has it, and that
 *  mod's tier: the card, the lists and the rolls then say the same one. */
export function matchMods (item: CraftItem, pool: ModPool): CraftItem {
  return {
    ...item,
    mods: item.mods.map(m => {
      if (!m.name) return m
      const mod = pool.find(m.name, m.gen, m.tier, m.lines)
      if (mod) return { ...m, mod, tier: mod.tier }
      const forced = pool.essenceMod(m.gen, m.lines)
      return forced ? { ...m, mod: forced } : m
    })
  }
}
