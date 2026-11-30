import { stat, pseudoStatByRef, isPoe2Data } from '@/assets/data'
import { ItemRarity, ItemCategory } from '@/parser'
import { ModifierType } from '@/parser/modifiers'
import { FiltersCreationContext } from '../create-stat-filters'
import { FilterTag } from '../interfaces'
import { noSourcePseudoToFilter, propToFilter } from './item-property'
import { findAndResolveByRef, statToNotFilter } from './utils'
import { mapKindFilters } from './map-kind'

const PSEUDO = {
  MORE_THREADS: stat('More Scarabs: #%'),
  MORE_MAPS: stat('More Maps: #%'),
  MORE_DIVINATION_CARDS: stat('More Divination Cards: #%'),
  MORE_CURRENCY: stat('More Currency: #%'),
  EXPLICIT_MODIFIERS: stat('# Modifiers')
}

const VALDO_LETHAL_STATS = [
  stat('Players who Die in area are sent to the Void')
]

function areaProps (
  { disabled }: { disabled: { itemQuantity?: boolean, itemRarity?: boolean, packSize?: boolean } },
  ctx: FiltersCreationContext
): void {
  const { item } = ctx

  if (item.areaItemQuantity) {
    ctx.filters.push(propToFilter({
      ref: 'Item Quantity: +#%',
      tradeId: 'item.map_item_quantity',
      roll: { min: 0, max: Number.MAX_SAFE_INTEGER, value: item.areaItemQuantity },
      sources: [],
      disabled: disabled.itemQuantity
    }, ctx))
  }
  if (item.areaAtlasDrops) {
    // woke: searched like Rarity and Pack (Guy, 2026-11-24: the trade site's filter works).
    ctx.filters.push(propToFilter({
      ref: 'Atlas Drops: +#%',
      tradeId: 'item.map_atlas_drops',
      roll: { min: 0, max: Number.MAX_SAFE_INTEGER, value: item.areaAtlasDrops },
      sources: [],
      disabled: false
    }, ctx))
  }
  if (item.areaItemRarity) {
    ctx.filters.push(propToFilter({
      ref: 'Item Rarity: +#%',
      tradeId: 'item.map_item_rarity',
      roll: { min: 0, max: Number.MAX_SAFE_INTEGER, value: item.areaItemRarity },
      sources: [],
      disabled: disabled.itemRarity
    }, ctx))
  }
  if (item.areaPackSize) {
    ctx.filters.push(propToFilter({
      ref: 'Monster Pack Size: +#%',
      tradeId: 'item.map_pack_size',
      roll: { min: 0, max: Number.MAX_SAFE_INTEGER, value: item.areaPackSize },
      sources: [],
      disabled: disabled.packSize
    }, ctx))
  }
}

// woke: Guy (2026-11-24): any map number can be searched, also one this map hasn't got
// (a Quantity or More Maps minimum on a map with neither). Each missing one is a filter
// that starts off, hidden from the rows; the map strip's + tile turns it on with a minimum.
// Item Quantity is left out: 3.30 maps have none (Atlas Drops took its place).
const EXTRA_PROPS: Array<{ ref: string, tradeId: 'item.map_atlas_drops' | 'item.map_item_rarity' | 'item.map_pack_size' } | { pseudo: string }> = [
  { ref: 'Atlas Drops: +#%', tradeId: 'item.map_atlas_drops' },
  { ref: 'Item Rarity: +#%', tradeId: 'item.map_item_rarity' },
  { ref: 'Monster Pack Size: +#%', tradeId: 'item.map_pack_size' },
  { pseudo: PSEUDO.MORE_CURRENCY },
  { pseudo: PSEUDO.MORE_THREADS },
  { pseudo: PSEUDO.MORE_MAPS },
  { pseudo: PSEUDO.MORE_DIVINATION_CARDS }
]
function extraProps (ctx: FiltersCreationContext): void {
  const have = new Set(ctx.filters.map(f => f.tradeId[0]))
  const roll = { min: 0, max: Number.MAX_SAFE_INTEGER, value: 0 }
  for (const x of EXTRA_PROPS) {
    const f = 'pseudo' in x
      ? noSourcePseudoToFilter({ pseudo: pseudoStatByRef(x.pseudo)!, roll, disabled: true }, ctx)
      : propToFilter({ ref: x.ref, tradeId: x.tradeId, roll, sources: [], disabled: true }, ctx)
    if (have.has(f.tradeId[0])) continue
    f.mapExtra = true
    f.disabled = true
    if (f.roll) { f.roll.value = 0; f.roll.min = 1; f.roll.max = '' }
    ctx.filters.push(f)
  }
}

// woke: a PoE 2 waystone's numbers (Rarity, Pack Size, Drop Chance...), each
// searched on PoE 2's map filters. PoE 1's map extras and pseudo stats (More
// Maps, # Modifiers) aren't in PoE 2's data, so none of them are made.
const WAYSTONE_PROPS: Array<{ key: keyof NonNullable<FiltersCreationContext['item']['waystone']>, ref: string, tradeId: 'item.map_item_rarity' | 'item.map_pack_size' | 'item.map_drop_chance' | 'item.map_magic_monsters' | 'item.map_rare_monsters' | 'item.map_revives', on: boolean }> = [
  { key: 'itemRarity', ref: 'Item Rarity: +#%', tradeId: 'item.map_item_rarity', on: true },
  { key: 'packSize', ref: 'Pack Size: +#%', tradeId: 'item.map_pack_size', on: true },
  { key: 'dropChance', ref: 'Waystone Drop Chance: +#%', tradeId: 'item.map_drop_chance', on: true },
  // The site's "Monster Rarity" is map_rare_monsters, "Monster Effectiveness" map_magic_monsters.
  { key: 'monsterRarity', ref: 'Monster Rarity: +#%', tradeId: 'item.map_rare_monsters', on: false },
  { key: 'effectiveness', ref: 'Monster Effectiveness: +#%', tradeId: 'item.map_magic_monsters', on: false },
  { key: 'revives', ref: 'Revives Available: #', tradeId: 'item.map_revives', on: false },
  { key: 'magicMonsters', ref: 'Magic Monsters: +#%', tradeId: 'item.map_magic_monsters', on: false },
  { key: 'rareMonsters', ref: 'Rare Monsters: +#%', tradeId: 'item.map_rare_monsters', on: false }
]
// The Map mods strip, which owns Rarity and Pack rows on PoE 1 maps, is off in
// PoE 2 (game.ts POE2_TOOLS), so these stay plain rows.
function waystoneProps (bulk: boolean, ctx: FiltersCreationContext): void {
  const ws = ctx.item.waystone
  if (bulk || !ws) return
  const have = new Set<string>()
  for (const p of WAYSTONE_PROPS) {
    const value = ws[p.key]
    if (!value || have.has(p.tradeId)) continue
    have.add(p.tradeId)
    ctx.filters.push(propToFilter({
      ref: p.ref,
      tradeId: p.tradeId,
      roll: { min: 0, max: Number.MAX_SAFE_INTEGER, value },
      sources: [],
      disabled: !p.on
    }, ctx))
  }
}

export function mapProps (bulk: boolean, ctx: FiltersCreationContext): void {
  const { item } = ctx
  if (item.category !== ItemCategory.Map || item.mapCompletionReward || item.rarity === ItemRarity.Unique) return
  if (isPoe2Data()) { waystoneProps(bulk, ctx); return }

  // woke: the map's kind (pseudo/map-kind.ts): three filters in place of its influence lines.
  if (item.info.refName === 'Map') ctx.filters.push(...mapKindFilters(item))

  if (!bulk) {
    // woke: Rarity starts on like Pack size, More X or not (Guy, 2026-11-23: a
    // high Rarity left off looked like a mistake). APT left it off when the map
    // had More Currency / Scarabs / Div cards.
    areaProps({
      disabled: {
        itemQuantity: false,
        itemRarity: false,
        packSize: false
      }
    }, ctx)

    if (item.mapMoreMaps) {
      ctx.filters.push(noSourcePseudoToFilter({
        pseudo: pseudoStatByRef(PSEUDO.MORE_MAPS)!,
        roll: { min: 0, max: Number.MAX_SAFE_INTEGER, value: item.mapMoreMaps },
        disabled: true
      }, ctx))
    }
    if (item.mapMoreThreads) {
      ctx.filters.push(noSourcePseudoToFilter({
        pseudo: pseudoStatByRef(PSEUDO.MORE_THREADS)!,
        roll: { min: 0, max: Number.MAX_SAFE_INTEGER, value: item.mapMoreThreads },
        disabled: false
      }, ctx))
    }
    if (item.mapMoreCurrency) {
      ctx.filters.push(noSourcePseudoToFilter({
        pseudo: pseudoStatByRef(PSEUDO.MORE_CURRENCY)!,
        roll: { min: 0, max: Number.MAX_SAFE_INTEGER, value: item.mapMoreCurrency },
        disabled: false
      }, ctx))
    }
    if (item.mapMoreDivCards) {
      ctx.filters.push(noSourcePseudoToFilter({
        pseudo: pseudoStatByRef(PSEUDO.MORE_DIVINATION_CARDS)!,
        roll: { min: 0, max: Number.MAX_SAFE_INTEGER, value: item.mapMoreDivCards },
        disabled: false
      }, ctx))
    }
  }

  if (!bulk) extraProps(ctx)

  // 3.30 maps can carry a 9th, rare-only mod.
  const explicitMods = item.newMods.filter(mod =>
    mod.info.type === ModifierType.Explicit ||
    mod.info.type === ModifierType.Fractured)
  if (explicitMods.length >= 8) {
    ctx.filters.push(noSourcePseudoToFilter({
      pseudo: pseudoStatByRef(PSEUDO.EXPLICIT_MODIFIERS)!,
      roll: { min: 0, max: 9, value: explicitMods.length },
      disabled: false
    }, { ...ctx, searchInRange: 0 }))
  }
}

export function chartProps (bulk: boolean, ctx: FiltersCreationContext): void {
  const { item } = ctx
  if (bulk || item.category !== ItemCategory.Chart) return

  areaProps({
    disabled: {
      itemQuantity: false,
      itemRarity: false,
      packSize: false
    }
  }, ctx)

  if (item.chartSulphur) {
    ctx.filters.push(propToFilter({
      ref: "Dead Man's Sulphur: +#%",
      tradeId: 'item.chart_sulphur',
      roll: { min: 0, max: Number.MAX_SAFE_INTEGER, value: item.chartSulphur },
      sources: [],
      disabled: false
    }, ctx))
  }
}

// woke: one filter for the Void mod on every Valdo map: a void map searches
// void maps, any other searches maps without it. The Valdo strip (ValdoStrip.vue)
// switches it Any / Void / No void.
export function valdoBadMods (ctx: FiltersCreationContext): void {
  if (!ctx.item.mapCompletionReward) return

  for (const lethalStatRef of VALDO_LETHAL_STATS) {
    const has = ctx.item.statsByType.some(calc => calc.stat.ref === lethalStatRef)
    const lethalStat = findAndResolveByRef(lethalStatRef, ModifierType.Explicit, ctx.item.category)
    const filter = statToNotFilter({
      stat: lethalStat,
      type: ModifierType.Explicit,
      disabled: false
    })
    if (has) filter.not = undefined
    filter.valdoVoid = true
    ctx.filters.push(filter)
  }
}

// woke: 3.30 map mods that come in variants. Searched as "any of them" by default
// (Guy, 2026-11-24: any Evocator does the job); the map strip narrows it to this one.
const MAP_MOD_FAMILIES = [
  { label: 'Evocator', refs: ['Area contains an Evocator of Beidat', 'Area contains an Evocator of Ghorr', "Area contains an Evocator of K'Tash"] },
  { label: 'buried Sentinel', refs: ['Area contains a buried Apex Sentinel', 'Area contains a buried Stalker Sentinel', 'Area contains a buried Pandemonium Sentinel'] }
]

export function mapModFamilies (ctx: FiltersCreationContext): void {
  for (const f of ctx.filters) {
    if (!f.mapMod && !f.mapLine) continue
    const family = MAP_MOD_FAMILIES.find(fam => fam.refs.includes(f.statRef))
    if (!family) continue
    // Two kinds on one map: each stays its own, or one Evocator would match both.
    if (ctx.filters.filter(g => (g.mapMod || g.mapLine) && family.refs.includes(g.statRef)).length > 1) continue
    // An Evocator can be a mod or (on an Originator map) an enchant: search its siblings of the same kind.
    if (!f.mapMod && f.tag !== FilterTag.Enchant && f.tag !== FilterTag.Implicit) continue
    const type = f.mapMod ? ModifierType.Explicit : f.tag as ModifierType
    const ids = family.refs.flatMap(ref => {
      try { return findAndResolveByRef(ref, type, ctx.item.category).trade.ids[type] ?? [] } catch { return [] }
    })
    if (ids.length < 2) continue
    f.anyOf = { label: family.label, ids, exact: f.tradeId }
    f.tradeId = ids
  }
}
