// The rule builder's "Catches N of M test items" in PoE 2: PoE 1 counts its
// pretend map drops; PoE 2 counts the item data's samples (the Preview page's
// and shadow mode's, one of every item), at a map's area level. Your rules sit
// at the top of the filter, so only the blocks down to the rule are walked:
// an item caught there is the rule's, whatever NeverSink says below.
import type { FilterDoc } from '../parse'
import { RULE_TYPE } from '../rules'
import { walkBlocks } from '../match'
import { evalBlock2 } from './match'
import type { Sample2 } from './shadow/sweep'

export interface RuleCatch { count: number, total: number, examples: string[] }

export const CATCH_AREA_LEVEL2 = 80

export function ruleCatches2 (doc: FilterDoc, tier: string, samples: readonly Sample2[], areaLevel = CATCH_AREA_LEVEL2): RuleCatch {
  const at = doc.blocks.findIndex(b => b.type === RULE_TYPE && b.tier === tier && !b.disabled)
  if (at < 0) return { count: 0, total: samples.length, examples: [] }
  const rule = doc.blocks[at]
  const above = doc.blocks.slice(0, at + 1)
  const names: string[] = []
  let count = 0
  for (const s of samples) {
    const facts = { ...s.facts, areaLevel }
    // Most items fail the rule itself: skip the walk for them.
    if (evalBlock2(rule, facts).result !== true) continue
    if (walkBlocks(above, b => evalBlock2(b, facts)).final?.block !== rule) continue
    count++
    const f = s.facts
    const lead = f.rarity === 'Normal' || !f.rarity || f.stackSize != null ? '' : `${f.rarity.toLowerCase()} `
    const name = `${lead}${f.baseType ?? s.label}`
    if (!names.includes(name)) names.push(name)
  }
  return { count, total: samples.length, examples: names.slice(0, 4) }
}
