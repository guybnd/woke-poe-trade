import { ItemCategory, ItemRarity, type ParsedItem } from '@/parser'
import { ModifierType } from '@/parser/modifiers'
import { FilterTag, type FilterGroup, type StatFilter } from './interfaces'
import { rarePicker } from './tick-settings'

// A rare's best mods are what sets its price, so they start ticked.
const MAX_TICKED_ON_RARE = 4

const CLUSTER_NOTABLE = '1 Added Passive Skill is '

// Rolls no buyer searches for, whatever their tier: a T1 reflect is still filler.
const FILLER_STAT = /^Reflects .+ to Melee Attackers$|^#% increased Light Radius$|^#% increased Stun Duration on Enemies$|^#% increased Attribute Requirements$|^#% increased Stun and Block Recovery$/

function isTopTierSource (filter: StatFilter, source: StatFilter['sources'][number], maxTier = 2, item?: ParsedItem) {
  const { type, tier } = source.modifier.info
  if (FILLER_STAT.test(source.stat.stat.ref)) return false
  // A mod its gear's wanted list says nobody searches for (wanted-mods.ts).
  if (item && rarePicker()?.isNever(item, source)) return false
  if (!(type === ModifierType.Explicit || type === ModifierType.Fractured) || tier == null || tier > maxTier) return false
  // A hybrid's tier is about its main stat, not the one along for the ride.
  const { stats } = source.modifier
  if (stats.length > 1 && stats[0].stat.ref !== source.stat.stat.ref) return false
  // Strength in a life total says nothing about the life.
  return !(/Life|Mana/.test(filter.statRef) && /Strength|Intelligence|Attributes/.test(source.stat.stat.ref))
}

export function isTopTierFilter (filter: StatFilter, item: ParsedItem): boolean {
  if (filter.tag === FilterTag.Property) return false
  // A cluster jewel's worth is in its notables; its other rolls are filler.
  if (item.category === ItemCategory.ClusterJewel) return filter.statRef.startsWith(CLUSTER_NOTABLE)
  return filter.sources.some(source => isTopTierSource(filter, source, 2, item))
}

function bestTier (filter: StatFilter): number {
  return Math.min(9, ...filter.sources.filter(source => isTopTierSource(filter, source)).map(s => s.modifier.info.tier!))
}

export function tickTopTierMods (filters: StatFilter[], groups: FilterGroup[], item: ParsedItem, fracLead: boolean) {
  // A fractured item starts as its fractured mod alone (untickBesideFractured).
  if (item.rarity !== ItemRarity.Rare || item.isVeiled || fracLead) return
  // The gear's wanted list and the setting (wanted-mods.ts), once loaded.
  if (rarePicker()?.tick(filters, groups, item, (f, s, maxTier) => isTopTierSource(f, s, maxTier, item))) return

  filters
    .filter(f => !f.hidden && isTopTierFilter(f, item))
    .sort((a, b) => (bestTier(a) - bestTier(b)) || ((b.roll?.goodness ?? 1) - (a.roll?.goodness ?? 1)))
    .slice(0, MAX_TICKED_ON_RARE)
    .forEach(f => { f.disabled = false })

  // Default totals give way to top mods. Properties like DPS don't count.
  const ticked = filters.filter(f => !f.disabled && !f.hidden && f.tag !== FilterTag.Property)
  const extra = ticked.filter(f => f.tag === FilterTag.Pseudo && !isTopTierFilter(f, item))
  extra.slice(0, Math.max(ticked.length - MAX_TICKED_ON_RARE, 0)).forEach(f => { f.disabled = true })
}
