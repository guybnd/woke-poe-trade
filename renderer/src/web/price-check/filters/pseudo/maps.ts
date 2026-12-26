// Maps, waystones, charts and Valdo's maps: their own numbers as rows, and the
// mods they're avoided or bought for.
import { stat, pseudoStatByRef, isPoe2Data } from '@/assets/data'
import { ItemRarity, ItemCategory, type ParsedItem } from '@/parser'
import { ModifierType } from '@/parser/modifiers'
import type { FiltersCreationContext } from '../create-stat-filters'
import { FilterTag, type InternalTradeId, type StatFilter } from '../interfaces'
import { noSourcePseudoToFilter, propToFilter } from './item-property'
import { findAndResolveByRef, statToNotFilter } from './utils'
import { mapKindFilters } from './map-kind'
import { MANY_MODS } from '../waystone-tier'

/** One of a map's numbers: a filter box of the trade site, or one of its pseudo stats. */
type MapNumber = { ref: string, tradeId: InternalTradeId } | { pseudo: string }

const rollOf = (value: number, max = Number.MAX_SAFE_INTEGER) => ({ min: 0, max, value })

const numberRow = (number: MapNumber, value: number, disabled: boolean, ctx: FiltersCreationContext): StatFilter =>
  'pseudo' in number
    ? noSourcePseudoToFilter({ pseudo: pseudoStatByRef(number.pseudo)!, roll: rollOf(value), disabled }, ctx)
    : propToFilter({ ...number, roll: rollOf(value), sources: [], disabled }, ctx)

// ---- the first game's maps ----

const QUANTITY: MapNumber = { ref: 'Item Quantity: +#%', tradeId: 'item.map_item_quantity' }
const ATLAS_DROPS: MapNumber = { ref: 'Atlas Drops: +#%', tradeId: 'item.map_atlas_drops' }
const RARITY: MapNumber = { ref: 'Item Rarity: +#%', tradeId: 'item.map_item_rarity' }
const PACK_SIZE: MapNumber = { ref: 'Monster Pack Size: +#%', tradeId: 'item.map_pack_size' }
const MORE_CURRENCY: MapNumber = { pseudo: stat('More Currency: #%') }
const MORE_SCARABS: MapNumber = { pseudo: stat('More Scarabs: #%') }
const MORE_MAPS: MapNumber = { pseudo: stat('More Maps: #%') }
const MORE_CARDS: MapNumber = { pseudo: stat('More Divination Cards: #%') }

const MODIFIERS = stat('# Modifiers')

// All on: Atlas Drops works on the trade site as Rarity and Pack do, and a high
// Rarity left off, as it was on maps with More Currency, Scarabs or Divination
// Cards, looked like a mistake.
function areaRows (ctx: FiltersCreationContext) {
  const { areaItemQuantity, areaAtlasDrops, areaItemRarity, areaPackSize } = ctx.item
  addRows(ctx, [
    [QUANTITY, areaItemQuantity],
    [ATLAS_DROPS, areaAtlasDrops],
    [RARITY, areaItemRarity],
    [PACK_SIZE, areaPackSize]
  ])
}

function addRows (ctx: FiltersCreationContext, numbers: Array<[MapNumber, value: number | undefined, disabled?: boolean]>) {
  for (const [number, value, disabled = false] of numbers) {
    if (value) ctx.filters.push(numberRow(number, value, disabled, ctx))
  }
}

// Any map number can be searched, also one this map hasn't got: a More Maps
// minimum on a map without it. Each missing one is a filter that starts off,
// hidden from the rows; the map strip's + tile turns it on with a minimum.
// Item Quantity is left out: 3.30 maps have none (Atlas Drops took its
// place).
function missingNumbers (ctx: FiltersCreationContext) {
  const has = new Set(ctx.filters.map(row => row.tradeId[0]))
  for (const number of [ATLAS_DROPS, RARITY, PACK_SIZE, MORE_CURRENCY, MORE_SCARABS, MORE_MAPS, MORE_CARDS]) {
    const row = numberRow(number, 0, true, ctx)
    if (has.has(row.tradeId[0])) continue
    row.mapExtra = true
    if (row.roll) Object.assign(row.roll, { value: 0, min: 1, max: '' })
    ctx.filters.push(row)
  }
}

export function mapProps (bulk: boolean, ctx: FiltersCreationContext) {
  const { item } = ctx
  if (item.category !== ItemCategory.Map || item.rarity === ItemRarity.Unique || item.mapCompletionReward) return
  if (isPoe2Data()) {
    if (!bulk) waystoneRows(ctx)
    return
  }

  // The map's kind (map-kind.ts): three filters in place of its influence lines.
  if (item.info.refName === 'Map') ctx.filters.push(...mapKindFilters(item))
  if (!bulk) {
    areaRows(ctx)
    addRows(ctx, [
      [MORE_MAPS, item.mapMoreMaps, true],
      [MORE_SCARABS, item.mapMoreThreads],
      [MORE_CURRENCY, item.mapMoreCurrency],
      [MORE_CARDS, item.mapMoreDivCards]
    ])
    missingNumbers(ctx)
  }

  // An 8-mod map. 3.30 maps can carry a 9th, rare-only mod.
  const mods = item.newMods.filter(({ info }) => info.type === ModifierType.Explicit || info.type === ModifierType.Fractured)
  if (mods.length >= 8) {
    ctx.filters.push(noSourcePseudoToFilter({
      pseudo: pseudoStatByRef(MODIFIERS)!,
      roll: rollOf(mods.length, 9),
      disabled: false
    }, { ...ctx, searchInRange: 0 }))
  }
}

export function chartProps (bulk: boolean, ctx: FiltersCreationContext) {
  if (bulk || ctx.item.category !== ItemCategory.Chart) return
  areaRows(ctx)
  addRows(ctx, [[{ ref: "Dead Man's Sulphur: +#%", tradeId: 'item.chart_sulphur' }, ctx.item.chartSulphur]])
}

// ---- the second game's waystones ----

// Each searched on PoE 2's map filters. PoE 1's missing numbers and More Maps
// and the like aren't in PoE 2's data, so none of them are made. The Map mods strip, which owns Rarity and Pack rows on PoE 1 maps, is
// off in PoE 2 (ModuleDef.games), so these stay plain rows.
const WAYSTONE: Array<{ key: keyof NonNullable<ParsedItem['waystone']>, ref: string, tradeId: InternalTradeId, off?: true }> = [
  { key: 'itemRarity', ref: 'Item Rarity: +#%', tradeId: 'item.map_item_rarity' },
  { key: 'packSize', ref: 'Pack Size: +#%', tradeId: 'item.map_pack_size' },
  { key: 'dropChance', ref: 'Waystone Drop Chance: +#%', tradeId: 'item.map_drop_chance' },
  // The site's "Monster Rarity" is map_rare_monsters, "Monster Effectiveness" map_magic_monsters.
  { key: 'monsterRarity', ref: 'Monster Rarity: +#%', tradeId: 'item.map_rare_monsters', off: true },
  { key: 'effectiveness', ref: 'Monster Effectiveness: +#%', tradeId: 'item.map_magic_monsters', off: true },
  { key: 'revives', ref: 'Revives Available: #', tradeId: 'item.map_revives', off: true },
  { key: 'magicMonsters', ref: 'Magic Monsters: +#%', tradeId: 'item.map_magic_monsters', off: true },
  { key: 'rareMonsters', ref: 'Rare Monsters: +#%', tradeId: 'item.map_rare_monsters', off: true }
]

function waystoneRows (ctx: FiltersCreationContext) {
  const taken = new Set<string>()
  for (const { key, ref, tradeId, off = false } of WAYSTONE) {
    const value = ctx.item.waystone?.[key]
    if (!value || taken.has(tradeId)) continue
    taken.add(tradeId)
    ctx.filters.push(numberRow({ ref, tradeId }, value, off, ctx))
  }
  modCountRow(ctx)
}

// How many mods it has: on for one with eight or more, waiting on any other. A
// copy without mod headers doesn't say which lines are one mod, so it gets none.
function modCountRow (ctx: FiltersCreationContext) {
  const mods = ctx.item.newMods.filter(({ info }) => info.generation === 'prefix' || info.generation === 'suffix').length
  const pseudo = pseudoStatByRef(MODIFIERS)
  if (!mods || !pseudo) return
  ctx.filters.push(noSourcePseudoToFilter({ pseudo, roll: rollOf(mods), disabled: mods < MANY_MODS }, { ...ctx, searchInRange: 0 }))
}

// ---- mods ----

const VOID_MOD = stat('Players who Die in area are sent to the Void')

// One filter for the Void mod on every Valdo map: a void map searches void
// maps, any other searches maps without it. The Valdo strip (ValdoStrip.vue)
// switches it Any / Void / No void.
export function valdoBadMods (ctx: FiltersCreationContext) {
  const { item } = ctx
  if (!item.mapCompletionReward) return
  const type = ModifierType.Explicit
  const isVoid = item.statsByType.some(mod => mod.stat.ref === VOID_MOD)
  ctx.filters.push({
    ...statToNotFilter({ stat: findAndResolveByRef(VOID_MOD, type, item.category), type, disabled: false }),
    ...(isVoid ? { not: undefined } : {}),
    valdoVoid: true
  })
}

// 3.30 map mods that come in variants. Searched as "any of them" by default (any
// Evocator does the job); the map strip narrows it to this one.
const MAP_MOD_FAMILIES = [
  { label: 'Evocator', refs: ['Area contains an Evocator of Beidat', 'Area contains an Evocator of Ghorr', "Area contains an Evocator of K'Tash"] },
  { label: 'buried Sentinel', refs: ['Area contains a buried Apex Sentinel', 'Area contains a buried Stalker Sentinel', 'Area contains a buried Pandemonium Sentinel'] }
]

export function mapModFamilies (ctx: FiltersCreationContext) {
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
