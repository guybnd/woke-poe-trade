// The PoE 2 Preview page's pile: one drop for every step of NeverSink's
// filter that lists items (PoE 1's "Every step" pile), made from the shadow
// sweep's samples of the app's PoE 2 item data, judged by the filter as the
// game would. Pure, so the tests build the same pile the page does.
import type { FilterAction, FilterBlock, FilterCondition, FilterDoc } from '../parse'
import type { Colour } from '../edits'
import { LOOK_RULE_TYPE } from '../look'
import { evalBlock2, matchItem2 } from './match'
import type { ItemFacts2 } from './match'
import type { Section2 } from './sections'
import { stepItems } from './store'
import { facts2 } from './shadow/sweep'
import type { Sample2 } from './shadow/sweep'

export interface Drop2 {
  key: string
  // The label's text, and the item for its tooltip.
  text: string
  item: string
  facts: ItemFacts2
  // The step it came from (null: one you dropped from the search).
  from: { type: string, tier: string } | null
}

export interface Judged2 extends Drop2 {
  visibility: 'Show' | 'Hide' | 'Minimal'
  actions: FilterAction[]
  // The rule that decides it, when it's one of NeverSink's tagged steps or yours.
  rule: { type: string, tier: string } | null
}

// A name's samples: the sweep has several for a gear base (rarity, item level).
export function samplesByName (samples: Sample2[]): Map<string, Sample2[]> {
  const out = new Map<string, Sample2[]>()
  for (const s of samples) {
    const name = s.item.name
    const list = out.get(name)
    if (list) list.push(s)
    else out.set(name, [s])
  }
  return out
}

// What a drop of `name` is when the data has no sample: a plain stackable.
const plain = (name: string): ItemFacts2 => facts2({ name, baseType: name, rarity: 'Normal', stackSize: 1, identified: true, corrupted: false })

const RARITIES = ['Normal', 'Magic', 'Rare', 'Unique'] as const

// A number the condition takes (the smallest above a floor, the biggest under
// a ceiling), or null for an operator this doesn't know.
function numberFor (c: FilterCondition): number | null {
  const v = Number(c.values[0])
  if (!Number.isFinite(v)) return null
  switch (c.op) {
    case '>': return v + 1
    case '<': return v - 1
    case '!=': case '!': return v + 1
    default: return v
  }
}

function rarityFor (c: FilterCondition): ItemFacts2['rarity'] | null {
  const at = RARITIES.indexOf(c.values[0] as typeof RARITIES[number])
  if (at < 0) return null
  switch (c.op) {
    case '<': return RARITIES[Math.max(0, at - 1)]
    case '>': return RARITIES[Math.min(3, at + 1)]
    case '!=': case '!': return RARITIES[at === 2 ? 1 : 2]
    default: return RARITIES[at]
  }
}

const NUMBER_FACTS: Record<string, keyof ItemFacts2> = {
  ItemLevel: 'itemLevel',
  Quality: 'quality',
  AreaLevel: 'areaLevel',
  StackSize: 'stackSize',
  GemLevel: 'gemLevel',
  WaystoneTier: 'waystoneTier',
  Sockets: 'socketCount',
  UnidentifiedItemTier: 'unidentifiedItemTier'
}
const BOOL_FACTS: Record<string, keyof ItemFacts2> = {
  Identified: 'identified',
  Corrupted: 'corrupted',
  Mirrored: 'mirrored',
  TwiceCorrupted: 'twiceCorrupted',
  FracturedItem: 'fractured'
}

// The drop shaped to a rule's own conditions: its rarity, item level,
// quality, stack and so on, so the step's sample is one it really takes.
export function fitTo (block: FilterBlock, base: ItemFacts2): ItemFacts2 {
  const f: ItemFacts2 = { ...base }
  const rec = f as unknown as Record<string, unknown>
  for (const c of block.conditions) {
    if (c.key === 'Rarity') {
      const r = rarityFor(c)
      if (r) f.rarity = r
    } else if (c.key === 'Class' && (c.op === '==' || c.op === '=' || c.op === '') && c.values[0] && !f.itemClass) {
      f.itemClass = c.values[0]
    } else if (NUMBER_FACTS[c.key]) {
      const n = numberFor(c)
      if (n != null) rec[NUMBER_FACTS[c.key]] = Math.max(0, n)
    } else if (BOOL_FACTS[c.key]) {
      rec[BOOL_FACTS[c.key]] = !/^false$/i.test(c.values[0] ?? 'True')
    }
  }
  if (f.unidentifiedItemTier != null) f.identified = false
  return f
}

// One drop per step with a list of items: its first item, shaped to the
// step's own conditions, so the drop is one the step really takes.
export function everyStep (sections: Section2[], byName: Map<string, Sample2[]>, areaLevel: number): Drop2[] {
  const out: Drop2[] = []
  for (const sec of sections) {
    for (const step of sec.steps) {
      if (step.disabled) continue
      const name = stepItems(sec, step)[0]
      if (!name) continue
      const live = step.blocks.filter(b => !b.disabled)
      // The data's samples of it (a unique's base sample last: an unidentified
      // unique isn't the base the step lists), else a plain stackable.
      const samples = (byName.get(name) ?? []).slice().sort((a, b) => Number(a.facts.rarity === 'Unique') - Number(b.facts.rarity === 'Unique'))
      const cands = [...samples.map(s => ({ ...s.facts, areaLevel })), { ...plain(name), areaLevel }]
      const takes = (f: ItemFacts2) => live.some(b => evalBlock2(b, f).result === true)
      let facts: ItemFacts2 | undefined = cands.find(takes)
      if (!facts) {
        // Shaped to each rule of the step in turn; the area level the page
        // shows wins unless the rule asks for another.
        for (const b of live) {
          for (const c of cands) {
            const fit = fitTo(b, c)
            if (takes(fit)) { facts = fit; break }
          }
          if (facts) break
        }
      }
      out.push({ key: step.key, text: name, item: name, facts: facts ?? cands[0], from: { type: step.type, tier: step.tier } })
    }
  }
  return out
}

export function judge (doc: FilterDoc, drops: Drop2[]): Judged2[] {
  return drops.map(d => {
    const m = matchItem2(doc, d.facts)
    const b = m.final?.block
    // The Style page's own defaults rule isn't a rule you can open.
    if (b?.type === LOOK_RULE_TYPE) return { ...d, visibility: m.visibility, actions: m.actions, rule: null }
    return { ...d, visibility: m.visibility, actions: m.actions, rule: b?.type && b.tier ? { type: b.type, tier: b.tier } : null }
  })
}

// The game's text colour for an item when no rule sets one.
export function rarityColour (f: ItemFacts2): Colour | undefined {
  if (f.itemClass === 'Stackable Currency' || f.itemClass === 'Omen' || f.itemClass === 'Augment') return [170, 158, 130, 255]
  switch (f.rarity) {
    case 'Magic': return [136, 136, 255, 255]
    case 'Rare': return [255, 255, 119, 255]
    case 'Unique': return [175, 96, 37, 255]
    default: return undefined
  }
}
