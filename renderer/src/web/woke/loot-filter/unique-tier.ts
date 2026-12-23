// The price check's side list: which tier your loot filter puts a checked
// unique in, drawn in that tier's look.
import { ItemRarity } from '@/parser'
import type { ParsedItem } from '@/parser'
import type { LootFilterStore } from './store'
import { checkedItemFacts } from './checked-facts'
import { matchItem } from './match'
import type { FilterAction, FilterBlock } from './parse'
import { ruleLabel } from './parse'
import { SAFETY_RULE_TYPE } from './safety'
import type { RuleRef } from './open-rule'
import type { ItemFacts } from './item-facts'
import type { LootPlace } from './loot-place'
import { CSTEP_NAMES, CURRENCY_TYPE } from './currency-settings'
import { OWN_RULE_TYPE } from './edits'
import { RULE_TYPE } from './rules'

export interface UniqueTier {
  // The tier in a few words: "Decent", "Your rule", "Safety net".
  short: string
  // The rule in full: "Everything else › Uniques".
  where: string
  visibility: 'Show' | 'Hide' | 'Minimal'
  // The look the game draws, every matching rule's actions merged.
  actions: FilterAction[]
  rule?: RuleRef
  // The safety net shows what the filter would hide.
  safety: boolean
  // What decided, for its place on the Loot tab (loot-place.ts).
  facts: ItemFacts
  block?: FilterBlock
}

function shortName (b: FilterBlock | undefined): string {
  if (!b) return 'No rule'
  if (b.type === SAFETY_RULE_TYPE) return 'Safety net'
  if (b.type === OWN_RULE_TYPE || b.type === RULE_TYPE) return 'Your rule'
  const step = b.type === CURRENCY_TYPE ? /^s([0-5])$/.exec(b.tier ?? '') : null
  if (step) return CSTEP_NAMES[Number(step[1])]
  return ruleLabel(b.type ?? null, b.type?.startsWith('woke->') ? null : b.tier ?? null)
}

// With the item's place on the Loot tab: one step rule covers many sections,
// so it's named by the item's own and Go to rule opens its row, as the price
// check's filter chip does (FilterVerdictChip.vue).
export function atPlace (t: UniqueTier, p: LootPlace | null): UniqueTier {
  return p ? { ...t, where: p.label, rule: { type: CURRENCY_TYPE, tier: `cat:${p.cat}:${p.name}` } } : t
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
  return {
    short: shortName(b),
    where: ruleLabel(b?.type ?? null, b?.tier ?? null),
    visibility: m.visibility,
    actions: m.actions,
    // As the price check's filter chip goes to it (FilterVerdictChip.vue).
    rule: tagged ? { type: b!.type!, tier: b!.tier! } : undefined,
    safety,
    facts,
    block: b
  }
}
