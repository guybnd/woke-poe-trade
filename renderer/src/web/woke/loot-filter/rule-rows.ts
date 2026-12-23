// What the Rules tab says and shows about a tier: a sample item for its label,
// what it catches in words, its place in the filter, why it's off.
import { readStyle } from './edits'
import type { FilterEdit, StylePatch } from './edits'
import { exampleItem } from './example-item'
import type { GroupNode, TierNode } from './groups'
import { itemCatalog } from './item-search'
import { baseIcon, cssColour } from './label-style'
import { conditionWords, rangeText } from './ladder'
import type { Ladder } from './ladder'
import { ownActions } from './look'
import { numberChecks } from './numbers'
import { tierName } from './parse'
import type { FilterDoc } from './parse'
import { LEVEL_NAMES } from './strictness'
import { levelsOn } from './widget'
import type { LootFilterWidget } from './widget'

export function firstLive (t: TierNode) {
  return t.blocks.find(b => !b.disabled) ?? t.blocks[0]
}

// A rule with no item list previews a real item it can catch, when the game
// data has one that fits; else its class name.
export function previewName (doc: FilterDoc | null, t: TierNode): string {
  const example = doc ? exampleItem(firstLive(t), doc) : null
  if (example) return example
  const cls = firstLive(t).conditions.find(c => c.key === 'Class')
  return cls?.values[0] ?? 'Item'
}

export function rowTitle (t: TierNode): string {
  const lines = firstLive(t).conditions.map(conditionWords)
  if (t.bases.length) lines.push(t.bases.slice(0, 15).join(' · ') + (t.bases.length > 15 ? ` +${t.bases.length - 15}` : ''))
  return lines.join('\n')
}

export function rowBases (tiers: TierNode[]): string[] {
  return tiers.length === 1 ? tiers[0].bases : [...new Set(tiers.flatMap(t => t.bases))]
}

export function basesText (bases: string[]): string {
  if (bases.length <= 2) return bases.filter(b => !baseIcon(b)).join(', ')
  return `${bases.length} items`
}

export function markSwatch (look: StylePatch) {
  return {
    background: look.background ? cssColour(look.background) : 'var(--w-panel)',
    borderColor: look.border ? cssColour(look.border) : 'transparent',
    color: look.text ? cssColour(look.text) : undefined
  }
}

// Rows whose order label is the same ("item level 82+" twice): they get
// their rule's name under it, so they can be told apart.
export function rangeTwins (lad: Ladder): Set<string> {
  const seen = new Set<string>()
  const twice = new Set<string>()
  for (const r of lad.rows) {
    const k = rangeText(lad.axis, r.range)
    if (seen.has(k)) twice.add(k)
    seen.add(k)
  }
  return twice
}

// A rule with no numbers among rules that have them: it takes what's left.
export function catchAllText (lad: Ladder, r: { tiers: TierNode[], section: string | null }): string {
  const others = lad.rows.filter(x => x.section === r.section && x.tiers[0] !== r.tiers[0])
  return others.some(x => numberChecks(firstLive(x.tiers[0]).conditions).length) ? 'Everything else' : tierName(firstLive(r.tiers[0]))
}

// A rule that catches a whole class (Tinctures, Utility Flasks): its bases,
// so each can be hidden on its own with an own rule. Not for big classes.
// Null: the game data isn't there yet.
const CLASS_BASES_MAX = 60
export function classBasesOf (t: TierNode | null): string[] | null {
  // Off or hidden: nothing of it shows, so there's nothing to pick from.
  if (!t || t.bases.length || t.disabled || firstLive(t).visibility === 'Hide') return []
  const cls = firstLive(t).conditions.find(c => c.key === 'Class' && c.op === '==')?.values
  if (!cls?.length) return []
  const catalog = itemCatalog()
  if (!catalog.length) return null
  const names = [...new Set(catalog.filter(i => i.kind === 'Base' && i.itemClass && cls.includes(i.itemClass)).map(i => i.baseType))].sort()
  return names.length <= CLASS_BASES_MAX ? names : []
}

// Where a rule sits: the game checks rules top to bottom and the first match
// wins, so the useful facts are its place and how many above list its items.
export function placeText (doc: FilterDoc | null, type: string | null, t: TierNode): string {
  if (!doc) return ''
  const live = doc.blocks.filter(b => !b.disabled && !b.continue)
  const first = t.blocks[0]
  const at = live.findIndex(b => b.index >= first.index)
  const place = t.disabled
    ? `Off, would sit at rule ${at < 0 ? live.length + 1 : at + 1} of ${live.length}`
    : `Rule ${at + 1} of ${live.length}${t.blocks.length > 1 ? ` (${t.blocks.length} rules)` : ''}`
  if (!t.bases.length) return `${place} · checked top to bottom, first match wins`
  const mine = new Set(t.bases)
  const above = live.filter(b => b.index < first.index && !(b.type === type && b.tier === t.tier) &&
    b.conditions.some(c => c.key === 'BaseType' && c.op === '==' && c.values.some(v => mine.has(v)))).length
  return above ? `${place} · ${above} rule${above === 1 ? '' : 's'} above list some of these items and are checked first` : `${place} · no rule above lists these items`
}

// Every item was moved out (by you or by prices): turning it on would leave a
// rule with an empty item list, which the game rejects.
export function emptied (t: TierNode): boolean {
  return t.blocks.some(b => b.conditions.some(c => c.key === 'BaseType' && !c.values.length))
}

// Why a rule is commented out, in the words a player knows.
export function offWhy (config: LootFilterWidget, type: string | null, t: TierNode): string {
  if (emptied(t)) return 'Every item was moved out of it'
  if (type && config.edits.some(e => e.kind === 'visibility' && e.type === type && e.tier === t.tier && e.on === false)) return 'You turned this off'
  if (levelsOn(config)) return `Our filter leaves this out at ${LEVEL_NAMES[config.neversink.level]}`
  return 'Off in the filter file'
}

// The group's other tiers, to copy a look from.
export function copyLooks (group: GroupNode | null, tier: string | null) {
  return group
    ? group.tiers.filter(t => t.tier !== tier && !t.tier.startsWith('#')).map(t => ({ tier: t.tier, look: readStyle(ownActions(firstLive(t))) as StylePatch }))
    : []
}

export function touchesTier (e: FilterEdit, t: string): boolean {
  switch (e.kind) {
    case 'move': return e.from === t || e.to === t
    case 'style': case 'visibility': case 'item': case 'stack': case 'number': return e.tier === t
    default: return false
  }
}
