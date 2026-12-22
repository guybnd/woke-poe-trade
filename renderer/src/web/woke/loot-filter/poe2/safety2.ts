// PoE 2's "never hide value" (Guy's pick `safety`): PoE 1's safety net
// (../safety.ts) on PoE 2's filter. One rule group at the top of the written
// file shows anything poe.ninja prices at your line or more that the rest of
// the filter would hide: currency, omens, runes, fragments and the like by
// name, uniques by base (Rarity Unique), and stacks that are worth it together.
// What your own rules hide stays hidden. No prices (or only the first days'
// stand-ins, poe2/day1.ts): nothing is written. Pure, for the tests.
import type { FilterBlock, FilterDoc } from '../parse'
import { SAFETY_RULE_TYPE, safetyBlocks } from '../safety'
import type { NetList } from '../safety'
import { matchItem2 } from './match'
import { settleDoc } from '../match'
import { OWN_REST_TYPE } from '../own-base'
import type { ItemFacts2 } from './match'
import { sweepSamples } from './shadow/sweep'
import type { Sample2 } from './shadow/sweep'
import type { Lists2 } from './shadow/lists2'
import { POE2_LOOT } from '../loot-numbers2'

export interface Safety2 {
  on: boolean
  // The line, as a share of a divine (PoE 1's is in chaos; PoE 2's chaos orb
  // is a far bigger coin, so a divine share follows the economy).
  minDiv: number
}

export const DEFAULT_SAFETY2: Safety2 = { on: true, minDiv: POE2_LOOT.safetyMinDiv }

export function normalizeSafety2 (raw: unknown): Safety2 {
  const r = (raw && typeof raw === 'object' ? raw : {}) as Partial<Safety2>
  const minDiv = Number(r.minDiv)
  return {
    on: typeof r.on === 'boolean' ? r.on : DEFAULT_SAFETY2.on,
    minDiv: Number.isFinite(minDiv) && minDiv > 0 && minDiv <= 1000 ? minDiv : DEFAULT_SAFETY2.minDiv
  }
}

// poe.ninja's price (chaos) of a plain item by name, or of a unique by its
// name on a base; null when it has none (stand-ins count as none).
export interface Prices2 {
  item: (name: string) => number | null
  unique: (name: string, base: string) => number | null
  // Chaos per divine; null before prices are in.
  divine: number | null
}

export interface Safety2Input { lists: Lists2, prices: Prices2, line: Safety2 }

// The drop it judges: one item in an end-game waystone.
const AREA = 82
const STACK_SIZES = [5, 10, 20, 40]

// What the game does with it, walking every rule (safety blocks left out).
// A hide the walk can't rule out counts as hidden: a false alarm costs one
// click, a miss the item.
function verdict (doc: FilterDoc, facts: ItemFacts2): { hidden: boolean, mine: boolean } {
  const m = matchItem2(doc, facts)
  const about = (b: FilterBlock) => b.conditions.some(c =>
    (c.key === 'BaseType' && c.values.includes(facts.baseType!)) || (facts.rarity === 'Unique' && c.key === 'Rarity' && c.values.includes('Unique')))
  const unsure = m.visibility !== 'Hide' ? m.uncertain.find(u => u.block.visibility === 'Hide' && about(u.block)) : undefined
  const block = unsure?.block ?? m.final?.block ?? null
  // Your own rules, build rules, the Loot tab's priced rows, charms and
  // weights (woke->): you chose this. Our own filter's skeleton (woke->rest)
  // isn't a choice: what it hides the net still catches.
  const mine = Boolean(block?.type?.startsWith('woke->')) && block!.type !== OWN_REST_TYPE
  return { hidden: unsure != null || m.visibility === 'Hide', mine }
}

// The sweep's samples the net can price (no gear), once per item list.
const samplesOf = new WeakMap<Lists2, Sample2[]>()
function netSamples (lists: Lists2): Sample2[] {
  let out = samplesOf.get(lists)
  if (!out) {
    out = sweepSamples({ ...lists, gear: new Map(), jewels: [], uncut: [] }).filter(s => s.key.startsWith('item|') || s.key.startsWith('unique|'))
    samplesOf.set(lists, out)
  }
  return out
}

// What the net lists for this doc (empty when off or with no prices).
export function safetyNet2 (doc: FilterDoc, input: Safety2Input | null): NetList {
  const out: NetList = { plain: [], unique: [] }
  if (!input?.line.on) return out
  const { prices, lists } = input
  if (!prices.divine || !(prices.divine > 0)) return out
  const line = input.line.minDiv * prices.divine
  // A copy of its own, indexed for this walk (settleDoc): nothing changes it
  // while the net runs, and it's dropped after. Each price walked all ~4500
  // rules of Guy's own filter, about 3 s a rebuild, three rebuilds at launch.
  const walked: FilterDoc = settleDoc({ ...doc, blocks: doc.blocks.filter(b => b.type !== SAFETY_RULE_TYPE) })
  const stacks: Record<string, string[]> = {}
  for (const s of netSamples(lists)) {
    if (s.key.startsWith('item|') && s.priceName && s.facts.itemClass !== 'Waystones') {
      const chaos = prices.item(s.priceName)
      if (chaos == null || !(chaos > 0)) continue
      const facts = { ...s.facts, areaLevel: AREA }
      if (chaos >= line) {
        const v = verdict(walked, facts)
        if (v.hidden && !v.mine) out.plain.push(s.facts.baseType!)
        continue
      }
      // Too cheap alone: the smallest stack over the line, if that hides.
      if (s.facts.stackSize == null) continue
      const size = STACK_SIZES.find(n => chaos * n >= line)
      if (size == null) continue
      const v = verdict(walked, { ...facts, stackSize: size })
      if (v.hidden && !v.mine) (stacks[size] ??= []).push(s.facts.baseType!)
    } else if (s.key.startsWith('unique|')) {
      const base = s.facts.baseType!
      const best = Math.max(0, ...(lists.uniquesOn.get(base) ?? []).map(n => prices.unique(n, base) ?? 0))
      if (best < line) continue
      const v = verdict(walked, { ...s.facts, areaLevel: AREA })
      if (v.hidden && !v.mine) out.unique.push(base)
    }
  }
  out.plain = [...new Set(out.plain)].sort()
  out.unique = [...new Set(out.unique)].sort()
  for (const l of Object.values(stacks)) l.sort()
  if (Object.keys(stacks).length) out.stacks = stacks
  return out
}

// The net's rules for this doc, PoE 1's look and tags.
export function safetyBlocks2 (doc: FilterDoc, input: Safety2Input | null): FilterBlock[] {
  return safetyBlocks(safetyNet2(doc, input))
}
