// woke: the rarity chip on non-unique gear (RarityChip.vue, loaded on demand): search any non-unique, white
// (normal) only, magic only (bases to craft or recombine) or rare only. White items open on Normal: crafted
// rares of the same base would bury a valuable white's price.
import type { FilterOrGroup, ItemFilters, StatFilter } from './interfaces'
import { ModifierType } from '@/parser/modifiers'
import { MAGIC_ONLY_OR_UNIQUE_ITEM } from '@/parser/meta'
import type { ParsedItem } from '@/parser'

type ParsedModifier = StatFilter['sources'][number]['modifier']

export type RarityStep = 'nonunique' | 'normal' | 'magic' | 'rare'

export const RARITY_STEPS: Array<{ value: RarityStep, label: string, what: string }> = [
  { value: 'nonunique', label: 'Any', what: 'any non-unique item' },
  { value: 'normal', label: 'Normal', what: 'white (normal) items only' },
  { value: 'magic', label: 'Magic', what: 'magic items only' },
  { value: 'rare', label: 'Rare', what: 'rare items only' }
]

type Step = typeof RARITY_STEPS[number]
const NO_RARE = RARITY_STEPS.filter(step => step.value !== 'rare')

// The steps an item's chip offers: flasks, charms, relics and tinctures are
// never rare, so their chip skips Rare.
export function rarityStepsFor (item: Pick<ParsedItem, 'category'>): Step[] {
  return item.category && MAGIC_ONLY_OR_UNIQUE_ITEM.has(item.category) ? NO_RARE : RARITY_STEPS
}

// The chip's orb shows the step (Guy, 21 Dec): Chaos for Any, Scouring for Normal,
// Alteration for Magic, Alchemy for Rare. PoE 2 has no Scouring or Alteration:
// Annulment and Transmutation stand in.
const STEP_ICON: Record<RarityStep, [poe1: string, poe2: string]> = {
  nonunique: ['Chaos Orb', 'Chaos Orb'],
  normal: ['Orb of Scouring', 'Orb of Annulment'],
  magic: ['Orb of Alteration', 'Orb of Transmutation'],
  rare: ['Orb of Alchemy', 'Orb of Alchemy']
}

export function rarityStepIcon (step: RarityStep, poe2: boolean): string {
  return STEP_ICON[step][poe2 ? 1 : 0]
}

// What the search sends: a turned-off filter is any non-unique.
export function rarityStep (rarity: NonNullable<ItemFilters['rarity']>): RarityStep {
  if (rarity.disabled) return 'nonunique'
  return (rarity.value === 'normal' || rarity.value === 'magic' || rarity.value === 'rare') ? rarity.value : 'nonunique'
}

export function nextRarityStep (from: RarityStep, steps: Step[] = RARITY_STEPS): RarityStep {
  const at = steps.findIndex(step => step.value === from)
  return steps[(at + 1) % steps.length].value
}

export function nextRarity (rarity: NonNullable<ItemFilters['rarity']>, steps: Step[] = RARITY_STEPS) {
  rarity.value = nextRarityStep(rarityStep(rarity), steps)
  rarity.disabled = false
}

// A magic item holds one prefix and one suffix. Counts the ticked rows that
// come from one known mod each (a hybrid mod's two rows count once); totals
// summed from several mods can't be told apart, so they don't count.
export function magicAffixClash (stats: FilterOrGroup[] | undefined): string | null {
  if (!stats) return null
  const prefixes = new Set<ParsedModifier>()
  const suffixes = new Set<ParsedModifier>()
  for (const filter of stats) {
    if (filter.group || filter.disabled || filter.not || filter.hidden) continue
    if (filter.sources.length !== 1) continue
    const mod = filter.sources[0].modifier
    if (mod.info.generation === 'prefix') prefixes.add(mod)
    else if (mod.info.generation === 'suffix') suffixes.add(mod)
  }
  const over: string[] = []
  if (prefixes.size > 1) over.push(`${prefixes.size} prefixes`)
  if (suffixes.size > 1) over.push(`${suffixes.size} suffixes`)
  if (!over.length) return null
  return `Magic items have one prefix and one suffix, but ${over.join(' and ')} are ticked, so few or no magic items will match.`
}

// A white item has no prefixes or suffixes: a ticked explicit mod row means
// Normal finds nothing.
export function normalModClash (stats: FilterOrGroup[] | undefined): string | null {
  if (!stats) return null
  let n = 0
  for (const filter of stats) {
    if (filter.group || filter.disabled || filter.not || filter.hidden) continue
    // A fractured mod survives a scour: fractured whites exist.
    if (filter.fracLead || filter.sources.some(s => s.modifier.info.type === ModifierType.Fractured)) continue
    const gen = filter.sources[0]?.modifier.info.generation
    if (gen === 'prefix' || gen === 'suffix') n++
  }
  if (!n) return null
  return `White items have no prefixes or suffixes, but ${n} ${n === 1 ? 'mod is' : 'mods are'} ticked, so no white item will match.`
}
