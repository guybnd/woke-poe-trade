// Which rule of a PoE 2 filter takes an item (Alt+F). PoE 1's matcher does the
// walking and most conditions; PoE 2 adds its own keys (WaystoneTier, rune
// Sockets by count, base defences) and drops PoE 1's socket colours and links.
import type { FilterBlock, FilterCondition, FilterDoc } from '../parse'
import { bool, evalBlockWith, evalCondition, numeric, walkBlocks } from '../match'
import type { BlockMatch, MatchResult, Tri } from '../match'
import { itemFacts } from '../item-facts'
import type { ItemFacts } from '../item-facts'
import type { ParsedItem } from '@/parser'

export interface ItemFacts2 extends ItemFacts {
  waystoneTier?: number
  // Rune sockets: PoE 2 sockets have no colours or links.
  socketCount?: number
  twiceCorrupted?: boolean
  baseArmour?: number
  baseEvasion?: number
  baseEnergyShield?: number
}

function sections (text: string): string[] {
  return text.split(/\r?\n/).map(l => l.trim()).filter(Boolean)
}

function num (text: string | undefined): number | undefined {
  if (text == null) return undefined
  const m = /-?\d[\d,]*/.exec(text)
  return m ? Number(m[0].replace(/,/g, '')) : undefined
}

// PoE 1's facts, plus what PoE 2's copy says that PoE 1's doesn't.
export function itemFacts2 (clipboard: string, parsed: ParsedItem | null): ItemFacts2 {
  const facts: ItemFacts2 = itemFacts(clipboard, parsed)
  const lines = sections(clipboard)
  const line = (prefix: string) => lines.find(l => l.startsWith(prefix))?.slice(prefix.length).trim()
  // The copy names the tier in its base line, "Waystone (Tier 14)"; some
  // copies add a "Waystone Tier:" line too.
  const tier = num(line('Waystone Tier:')) ?? num(/^Waystone \(Tier (\d+)\)$/.exec(lines.find(l => /^Waystone \(Tier \d+\)$/.test(l)) ?? '')?.[1])
  if (tier != null) facts.waystoneTier = tier
  // "Waystone (Tier 15)" is the base NeverSink's lists name, as the game does.
  if (facts.itemClass === 'Waystones' && tier != null) facts.baseType = `Waystone (Tier ${tier})`
  // "Uncut Skill Gem (Level 19)": filters name the base "Uncut Skill Gem" and
  // read the level as GemLevel.
  const uncut = facts.itemClass?.startsWith('Uncut') ? /^(Uncut .+ Gem) \(Level (\d+)\)$/.exec(facts.baseType ?? '') : null
  if (uncut) {
    if (facts.name === facts.baseType) facts.name = uncut[1]
    facts.baseType = uncut[1]
    facts.gemLevel = Number(uncut[2])
  }
  const sockets = line('Sockets:')
  facts.socketCount = sockets ? sockets.replace(/[^A-Za-z]/g, '').length : 0
  // PoE 1's colour groups mean nothing here.
  facts.socketGroups = undefined
  facts.twiceCorrupted = lines.includes('Twice Corrupted') || undefined
  if (facts.twiceCorrupted == null && facts.corrupted === false) facts.twiceCorrupted = false
  // Base defences aren't on the copy (only the rolled ones): left unknown.
  return facts
}

export function evalCondition2 (c: FilterCondition, item: ItemFacts2): Tri {
  switch (c.key) {
    case 'WaystoneTier': return item.itemClass != null && item.itemClass !== 'Waystones' ? false : numeric(c, item.waystoneTier)
    case 'Sockets': return numeric(c, item.socketCount)
    case 'TwiceCorrupted': return bool(c, item.twiceCorrupted)
    case 'BaseArmour': return numeric(c, item.baseArmour)
    case 'BaseEvasion': return numeric(c, item.baseEvasion)
    case 'BaseEnergyShield': return numeric(c, item.baseEnergyShield)
    case 'LinkedSockets': case 'SocketGroup': return null
    // Only items the game itself flags to always show, which the copy doesn't
    // say: unknown, so NeverSink's rule for it no longer takes every piece of
    // gear (Alt+F named it for plain bases in maps).
    case 'AlwaysShow': return null
    default: return evalCondition(c, item)
  }
}

export function evalBlock2 (block: FilterBlock, item: ItemFacts2): BlockMatch {
  return evalBlockWith(block, c => evalCondition2(c, item))
}

// Walks the filter as the game does (PoE 1's walker, every condition checked).
export function matchItem2 (doc: FilterDoc, item: ItemFacts2): MatchResult {
  return walkBlocks(doc.blocks, block => evalBlock2(block, item))
}
