// The price check's side list: which tier your loot filter puts a checked
// unique in, drawn in that tier's look.
import { ItemRarity } from '@/parser'
import type { ParsedItem } from '@/parser'
import type { LootFilterStore } from './store'
import { checkedItemFacts } from './checked-facts'
import { matchItem } from './match'
import type { FilterAction } from './parse'
import { ruleLabel } from './parse'
import { SAFETY_RULE_TYPE } from './safety'
import type { RuleRef } from './open-rule'

export interface UniqueTier {
  // The tier in a few words: "Your rule", "Safety net".
  short: string
  // The rule in full: "Everything else › Uniques".
  where: string
  visibility: 'Show' | 'Hide' | 'Minimal'
  // The look the game draws, every matching rule's actions merged.
  actions: FilterAction[]
  rule?: RuleRef
  // The safety net shows what the filter would hide.
  safety: boolean
}

export function uniqueTier (store: LootFilterStore | null, item: ParsedItem | null): UniqueTier | null {
  const doc = store?.doc.value
  if (!store || !doc || !item || item.rarity !== ItemRarity.Unique) return null
  // A unique checked by name (a side list row, Search) has no copied text:
  // its base comes from the item data, which is what a base tier needs.
  const facts = checkedItemFacts(item.rawText === 'VIRTUAL_ITEM' ? '' : item.rawText, item)
  if (!facts.baseType) return null
  const m = matchItem(doc, { ...facts, areaLevel: store.areaLevel.value ?? store.config.fallbackAreaLevel })
  const b = m.final?.block
  const tagged = Boolean(b?.type && b.tier && !b.tier.startsWith('#'))
  const safety = b?.type === SAFETY_RULE_TYPE
  const own = Boolean(b?.type?.startsWith('woke->'))
  const short = !b ? 'No rule' : safety ? 'Safety net' : own ? 'Your rule' : ruleLabel(b.type ?? null, b.tier ?? null)
  return {
    short,
    where: ruleLabel(b?.type ?? null, b?.tier ?? null),
    visibility: m.visibility,
    actions: m.actions,
    // As the price check's filter chip goes to it (FilterVerdictChip.vue).
    rule: tagged ? { type: b!.type!, tier: b!.tier! } : undefined,
    safety
  }
}
