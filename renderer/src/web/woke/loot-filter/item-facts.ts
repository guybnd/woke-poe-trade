// What a loot filter can see about an item, read from APT's Ctrl+C copy.
//
// Since 3.29 the game always copies the advanced description, which carries
// "Item Class:" and the `{ Prefix Modifier "Name" }` mod names that filters
// match on. Anything the copy cannot tell (e.g. DropLevel for an unknown base)
// stays undefined, and the matcher treats conditions on it as unknown.
import type { ParsedItem } from '@/parser'
import { ItemRarity } from '@/parser'
import { baseFacts } from './base-facts'
import { clusterNodeOf, clusterSizeOfBase } from './cluster-node-text'
import { isFated, isFoulborn, isReplica, unfatedBase } from '../shared/item-identity'
import { isPoe2Loot } from './loot-game'

export type FilterRarity = 'Normal' | 'Magic' | 'Rare' | 'Unique'

export interface ItemFacts {
  name: string
  itemClass?: string
  baseType?: string
  rarity?: FilterRarity
  itemLevel?: number
  dropLevel?: number
  quality?: number
  stackSize?: number
  mapTier?: number
  gemLevel?: number
  width?: number
  height?: number
  memoryStrands?: number
  // Socket colours, one letter each, grouped by link: ["RGB", "B"].
  socketGroups?: string[]
  identified?: boolean
  corrupted?: boolean
  mirrored?: boolean
  fractured?: boolean
  synthesised?: boolean
  replica?: boolean
  foulborn?: boolean
  // 3.30's Fated mark (NeverSink's `Fated True` rules).
  fated?: boolean
  vestigial?: boolean
  transfigured?: boolean
  // What a loot filter's BaseType calls it, when that isn't baseType: a
  // transfigured gem goes by its base gem there.
  filterBase?: string
  imbued?: boolean
  zanaMemory?: boolean
  exceptional?: boolean
  crucibleTree?: boolean
  blightedMap?: boolean
  uberBlightedMap?: boolean
  anyEnchantment?: boolean
  hasImplicitMod?: boolean
  // Tier (1-6) of the Searing Exarch / Eater of Worlds implicit, 0 for none.
  exarchTier?: number
  eaterTier?: number
  // 3.30's drop tier of unidentified magic and rare gear (UnidentifiedItemTier).
  // The copy doesn't show it yet, so it stays unknown there.
  unidentifiedItemTier?: number
  corruptedMods?: number
  enchantmentPassiveNum?: number
  enchantPassiveNodes?: string[]
  enchantments?: string[]
  influences: string[]
  explicitModNames: string[]
  // Filled in by the caller from Client.txt; the item's own zone.
  areaLevel?: number
  // PoE 2 only (poe2Facts): a waystone's tier, rune sockets by count (no
  // colours or links), Twice Corrupted; base defences aren't on the copy.
  waystoneTier?: number
  socketCount?: number
  twiceCorrupted?: boolean
  // PoE 2: a Vaal unique (IsVaalUnique), or one with a Vaal unique mod
  // (HasVaalUniqueMod). The copy doesn't say; an uncorrupted item is neither.
  vaalUnique?: boolean
  vaalUniqueMod?: boolean
  baseArmour?: number
  baseEvasion?: number
  baseEnergyShield?: number
}

const RARITY: Partial<Record<string, FilterRarity>> = {
  [ItemRarity.Normal]: 'Normal',
  [ItemRarity.Magic]: 'Magic',
  [ItemRarity.Rare]: 'Rare',
  [ItemRarity.Unique]: 'Unique'
}

function sections (text: string): string[][] {
  return text.split(/\r?\n--------\r?\n/).map(s => s.split(/\r?\n/).map(l => l.trim()).filter(Boolean))
}

// Eldritch implicit ranks as the copy names them, tier 1 to 6.
const ELDRITCH_RANKS = ['Lesser', 'Greater', 'Grand', 'Exceptional', 'Exquisite', 'Perfect']

function num (text: string | undefined): number | undefined {
  if (text == null) return undefined
  // The game writes big stacks with a separator: "Stack Size: 1,234/20".
  const m = /-?\d[\d,]*/.exec(text)
  return m ? Number(m[0].replace(/,/g, '')) : undefined
}

// Item Class lines a copy spells otherwise than the game's own class list,
// which is what a filter's Class names (data/poe2/filter-names.json, from the
// game's ItemClasses): PoE 2's Inscribed Ultimatum copies as "Inscribed
// Ultimatums". The filter can't name the copy's spelling (the game refuses an
// unknown class), so the copy is read as the list's name.
const COPY_CLASS: Record<string, string> = { 'Inscribed Ultimatums': 'Inscribed Ultimatum' }

// Reads the facts straight from the clipboard text, using APT's parsed item
// for the base type when it has one (it knows magic item affixes and unique bases).
export function itemFacts (clipboard: string, parsed: ParsedItem | null): ItemFacts {
  const secs = sections(clipboard)
  const head = secs[0] ?? []
  const all = secs.flat()
  const line = (prefix: string) => all.find(l => l.startsWith(prefix))?.slice(prefix.length).trim()

  const copyClass = head.find(l => l.startsWith('Item Class:'))?.slice('Item Class:'.length).trim()
  const itemClass = copyClass != null ? COPY_CLASS[copyClass] ?? copyClass : undefined
  const rarityText = head.find(l => l.startsWith('Rarity:'))?.slice('Rarity:'.length).trim()
  const nameLines = head.filter(l => !l.startsWith('Item Class:') && !l.startsWith('Rarity:'))

  let baseType: string | undefined
  if (parsed) {
    baseType = parsed.info.namespace === 'UNIQUE'
      ? parsed.uniqueBase?.refName
      : parsed.info.refName
  }
  if (!baseType) baseType = nameLines[nameLines.length - 1]?.replace(/^Superior /, '')
  // "Fated Lathi": the mark, then the base the filter's BaseType names.
  const fated = parsed ? !!parsed.isFated : rarityText !== 'Unique' && isFated(baseType ?? '')
  if (!parsed && fated) baseType = unfatedBase(baseType!)
  // The parser's unique maps are just "Map"; filters match "Map (Tier 16)".
  const tier = parsed?.mapTier ?? num(all.find(l => l.startsWith('Map Tier:')))
  // So are blighted ones, whose copy says "Blighted Map (Tier 16)". The tier in
  // a magic map's name stands between its affixes.
  if (/^(Blighted |Blight-ravaged )?Map$/.test(baseType ?? '') && tier != null) baseType = `Map (Tier ${tier})`
  else if (itemClass === 'Maps') baseType = /Map \(Tier \d+\)/.exec(baseType ?? '')?.[0] ?? baseType

  // Currency, gems and cards count as Normal for Rarity conditions.
  const textRarity = ['Normal', 'Magic', 'Rare', 'Unique'].includes(rarityText ?? '') ? rarityText as FilterRarity : 'Normal'
  const rarity: FilterRarity = (parsed?.rarity && RARITY[parsed.rarity]) || textRarity

  const socketsText = line('Sockets:')
  const socketGroups = socketsText
    ? socketsText.split(/\s+/).map(g => g.replace(/-/g, '').toUpperCase())
    : undefined

  const explicitModNames: string[] = []
  const enchantments: string[] = []
  let hasImplicit = false
  let corruptedMods = 0
  let exarchTier = 0
  let eaterTier = 0
  for (const l of all) {
    // Fractured and 3.30 rare-only mods are explicit mods too ("{ Fractured Prefix Modifier "Merciless" … }").
    const mod = /^\{ (?:Fractured |Rare-only )?(Prefix|Suffix) Modifier "([^"]+)"/.exec(l)
    if (mod) explicitModNames.push(mod[2])
    // Corrupted, eldritch, vestigial and synthesised implicits count as well.
    if (/^\{ (?:[\w' ]+ )?Implicit Modifier\b/.test(l)) hasImplicit = true
    const eldritch = /^\{ (Searing Exarch|Eater of Worlds) Implicit Modifier \((\w+)\)/.exec(l)
    if (eldritch) {
      const tier = ELDRITCH_RANKS.indexOf(eldritch[2]) + 1
      if (eldritch[1] === 'Searing Exarch') exarchTier = Math.max(exarchTier, tier)
      else eaterTier = Math.max(eaterTier, tier)
    }
    if (/\(enchant\)$/.test(l)) enchantments.push(l.replace(/\s*\(enchant\)$/, ''))
    if (/^\{ Corruption Implicit Modifier/.test(l)) corruptedMods++
  }

  const enchantPassiveNodes: string[] = []
  let enchantmentPassiveNum: number | undefined
  for (const e of enchantments) {
    const added = /^Adds (\d+) Passive Skills?/.exec(e)
    if (added) enchantmentPassiveNum = Number(added[1])
    // The filter tests the passive type's name ("Lightning Damage"), not the
    // line the item shows ("12% increased Lightning Damage"). A two-line type
    // (Axe and Sword Damage) counts once.
    const grant = /^Added Small Passive Skills grant: (.*)$/.exec(e)
    if (grant) {
      const node = clusterNodeOf(grant[1], clusterSizeOfBase(baseType)) ?? grant[1]
      if (!enchantPassiveNodes.includes(node)) enchantPassiveNodes.push(node)
    }
  }

  const name = nameLines.join(' ')
  const known = baseType != null ? baseFacts(baseType) : undefined
  const isGem = /Gem/.test(itemClass ?? '')
  const facts: ItemFacts = {
    name,
    itemClass,
    baseType,
    rarity,
    itemLevel: parsed?.itemLevel ?? num(line('Item Level:')),
    dropLevel: known?.[0],
    quality: parsed?.quality ?? num(line('Quality:')) ?? 0,
    stackSize: parsed?.stackSize?.value ?? num(line('Stack Size:')),
    mapTier: parsed?.mapTier ?? num(line('Map Tier:')),
    // Not from "Level:" on other items: that's the requirement.
    gemLevel: parsed?.gemLevel ?? (isGem ? num(line('Level:')) : undefined),
    width: parsed?.info.w ?? known?.[1],
    height: parsed?.info.h ?? known?.[2],
    memoryStrands: parsed?.memoryStrands ?? num(line('Memory Strands:')) ?? 0,
    socketGroups,
    identified: parsed ? !parsed.isUnidentified : !all.some(l => /^Unidentified( \(Tier \d+\))?$/.test(l)),
    unidentifiedItemTier: parsed?.unidentifiedTier ?? num(/^Unidentified \(Tier (\d+)\)$/.exec(all.find(l => l.startsWith('Unidentified (')) ?? '')?.[1]),
    corrupted: parsed ? parsed.isCorrupted : all.includes('Corrupted'),
    mirrored: parsed ? !!parsed.isMirrored : all.includes('Mirrored'),
    fractured: parsed ? !!parsed.isFractured : all.includes('Fractured Item'),
    synthesised: parsed ? !!parsed.isSynthesised : all.includes('Synthesised Item'),
    replica: rarity === 'Unique' && isReplica(nameLines[0] ?? ''),
    foulborn: parsed ? !!parsed.isFoulborn : isFoulborn(name),
    fated,
    vestigial: parsed ? !!parsed.isVestigial : all.some(l => /^Vestigial\b/.test(l)),
    // Without the parser's data only a gem can be unsure.
    transfigured: parsed ? Boolean(parsed.info.gem?.transfigured) : (isGem ? undefined : false),
    filterBase: parsed?.info.gem?.transfigured ? parsed.info.gem.normalVariant : undefined,
    zanaMemory: all.some(l => /\bZana'?s? Memory\b|\bOriginator's Memories\b/i.test(l)),
    exceptional: isGem && all.some(l => /(^|, )Exceptional(,|$)/.test(l)),
    // Only a gem's: Imbued Wand is a base, Imbued Catalyst a currency.
    imbued: isGem && (parsed?.imbuedGem ?? all.some(l => /^Imbued\b/.test(l))),
    // The copy doesn't show crucible trees; they only exist on legacy items.
    crucibleTree: false,
    blightedMap: itemClass === 'Maps' ? /\bBlighted\b/.test(name) && !/Blight-ravaged/.test(name) : false,
    uberBlightedMap: itemClass === 'Maps' ? /Blight-ravaged/.test(name) : false,
    anyEnchantment: enchantments.length > 0,
    hasImplicitMod: hasImplicit,
    exarchTier,
    eaterTier,
    corruptedMods,
    enchantmentPassiveNum,
    enchantPassiveNodes,
    enchantments,
    influences: parsed?.influences.map(i => String(i)) ??
      all.flatMap(l => /^(Shaper|Elder|Crusader|Hunter|Redeemer|Warlord) Item$/.exec(l)?.[1] ?? []),
    explicitModNames
  }
  if (isPoe2Loot()) poe2Facts(facts, all)
  return facts
}

// A PoE 2 waystone's tier. 0.x copies had a "Waystone Tier:" line; 1.0's
// don't, and name it only in the base, "Waystone (Tier 14)": its own line on
// a rare, inside the name on a magic one ("Puncturing Waystone (Tier 2) of
// Smothering"; Guy 2026-12-15: Alt+F couldn't tell its tier).
export function waystoneTierOf (lines: readonly string[], itemClass: string | undefined): number | undefined {
  const line = lines.find(l => l.startsWith('Waystone Tier:'))
  if (line) return num(line.slice('Waystone Tier:'.length))
  const own = lines.find(l => /^Waystone \(Tier \d+\)$/.test(l))
  if (own) return num(own)
  if (itemClass !== 'Waystones') return undefined
  const named = lines.map(l => /\bWaystone \(Tier (\d+)\)/.exec(l)).find(m => m)
  return named ? Number(named[1]) : undefined
}

// What PoE 2's copy says that PoE 1's doesn't (and PoE 1's facts that mean
// nothing there).
export function poe2Facts (facts: ItemFacts, lines: readonly string[]): void {
  const line = (prefix: string) => lines.find(l => l.startsWith(prefix))?.slice(prefix.length).trim()
  const tier = waystoneTierOf(lines, facts.itemClass)
  if (tier != null) facts.waystoneTier = tier
  if (facts.itemClass === 'Waystones' && tier != null) facts.baseType = `Waystone (Tier ${tier})`
  // "Uncut Skill Gem (Level 19)": the game has a base per level, which is what
  // our filter's per-level rules name; the level also counts as GemLevel.
  const uncut = facts.itemClass?.startsWith('Uncut') ? /^Uncut .+ Gem \(Level (\d+)\)$/.exec(facts.baseType ?? '') : null
  if (uncut) facts.gemLevel = Number(uncut[1])
  const sockets = line('Sockets:')
  facts.socketCount = sockets ? sockets.replace(/[^A-Za-z]/g, '').length : 0
  facts.socketGroups = undefined
  facts.twiceCorrupted = lines.includes('Twice Corrupted') || undefined
  if (facts.twiceCorrupted == null && facts.corrupted === false) facts.twiceCorrupted = false
  if (facts.corrupted === false) { facts.vaalUnique = false; facts.vaalUniqueMod = false }
}
