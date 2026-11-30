// Which rule of a PoE 2 filter takes an item (Alt+F). PoE 1's matcher does the
// walking and most conditions; PoE 2 adds its own keys (WaystoneTier, rune
// Sockets by count, base defences) and drops PoE 1's socket colours and links.
import type { FilterAction, FilterBlock, FilterCondition, FilterDoc } from '../parse'
import { evalCondition } from '../match'
import type { BlockMatch, MatchResult } from '../match'
import { itemFacts } from '../item-facts'
import type { ItemFacts } from '../item-facts'
import type { ParsedItem } from '@/parser'

type Tri = boolean | null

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
  const tier = num(line('Waystone Tier:'))
  if (tier != null) facts.waystoneTier = tier
  // "Waystone (Tier 15)" is the base NeverSink's lists name, as the game does.
  if (facts.itemClass === 'Waystones' && tier != null) facts.baseType = `Waystone (Tier ${tier})`
  const sockets = line('Sockets:')
  facts.socketCount = sockets ? sockets.replace(/[^A-Za-z]/g, '').length : 0
  // PoE 1's colour groups mean nothing here.
  facts.socketGroups = undefined
  facts.twiceCorrupted = lines.includes('Twice Corrupted') || undefined
  if (facts.twiceCorrupted == null && facts.corrupted === false) facts.twiceCorrupted = false
  // Base defences aren't on the copy (only the rolled ones): left unknown.
  return facts
}

const compare = (op: string, a: number, b: number) => {
  switch (op) {
    case '<': return a < b
    case '<=': return a <= b
    case '>': return a > b
    case '>=': return a >= b
    case '!=': case '!': return a !== b
    default: return a === b
  }
}

function numeric (c: FilterCondition, actual: number | undefined): Tri {
  if (actual == null) return null
  const values = c.values.map(Number).filter(v => !Number.isNaN(v))
  if (!values.length) return null
  if (c.op === '!=' || c.op === '!') return values.every(v => actual !== v)
  return values.some(v => compare(c.op, actual, v))
}

function bool (c: FilterCondition, actual: boolean | undefined): Tri {
  if (actual == null) return null
  const want = (c.values[0] ?? 'True').toLowerCase() === 'true'
  return (actual === want) !== (c.op === '!=' || c.op === '!')
}

// Keys with no say over which rule takes the item.
const NO_SAY = new Set(['AlwaysShow'])

export function evalCondition2 (c: FilterCondition, item: ItemFacts2): Tri {
  switch (c.key) {
    case 'WaystoneTier': return item.itemClass != null && item.itemClass !== 'Waystones' ? false : numeric(c, item.waystoneTier)
    case 'Sockets': return numeric(c, item.socketCount)
    case 'TwiceCorrupted': return bool(c, item.twiceCorrupted)
    case 'BaseArmour': return numeric(c, item.baseArmour)
    case 'BaseEvasion': return numeric(c, item.baseEvasion)
    case 'BaseEnergyShield': return numeric(c, item.baseEnergyShield)
    case 'LinkedSockets': case 'SocketGroup': return null
    default: return NO_SAY.has(c.key) ? true : evalCondition(c, item)
  }
}

export function evalBlock2 (block: FilterBlock, item: ItemFacts2): BlockMatch {
  const conditions = block.conditions.map(condition => ({ condition, result: evalCondition2(condition, item) }))
  let result: Tri = true
  for (const c of conditions) {
    if (c.result === false) { result = false; break }
    if (c.result === null) result = null
  }
  return { block, result, conditions }
}

function mergeActions (base: FilterAction[], top: FilterAction[]): FilterAction[] {
  return [...base.filter(a => !top.some(t => t.key === a.key)), ...top]
}

// Walks the filter as the game does: the first block that takes the item wins,
// Continue blocks on the way add their look.
export function matchItem2 (doc: FilterDoc, item: ItemFacts2): MatchResult {
  const layers: BlockMatch[] = []
  const uncertain: BlockMatch[] = []
  let actions: FilterAction[] = []
  let visibility: MatchResult['visibility'] = 'Show'
  for (const block of doc.blocks) {
    if (block.disabled) continue
    const m = evalBlock2(block, item)
    if (m.result === false) continue
    if (m.result === null) {
      if (!block.continue) uncertain.push(m)
      continue
    }
    actions = mergeActions(actions, block.actions)
    visibility = block.visibility
    if (block.continue) {
      layers.push(m)
      continue
    }
    return { final: m, layers, uncertain, actions, visibility }
  }
  const last = layers.pop() ?? null
  return { final: last, layers, uncertain, actions, visibility }
}
