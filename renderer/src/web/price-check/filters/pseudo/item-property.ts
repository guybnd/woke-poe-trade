// The item's own numbers as rows: defences, damage per second, base roll,
// memory strands. The trade site filters these by boxes of their own, not by stats.
import type { FiltersCreationContext } from '../create-stat-filters'
import { calculatedStatToFilter } from '../stat-row'
import { calcPropBounds, propAt20Quality, QUALITY_STATS } from '@/parser/calc-q20'
import { weaponDps } from '@/web/woke/price-insight/weapon-dps'
import { stat, StatBetter, isPoe2Data, type Stat } from '@/assets/data'
import { ARMOUR, WEAPON, ItemCategory } from '@/parser/meta'
import type { ParsedItem } from '@/parser'
import { ModifierType, type StatRoll, type StatSource } from '@/parser/modifiers'
import { FilterTag, type InternalTradeId, type StatFilter } from '../interfaces'

type RowState = Partial<Pick<StatFilter, 'disabled' | 'hidden'>>

/** A row for one of the item's own numbers. */
export function propToFilter ({ ref, tradeId, sources, ...look }: {
  ref: string
  tradeId: InternalTradeId
  roll: StatRoll | undefined
  sources: StatSource[]
  dp?: boolean
} & RowState, ctx: FiltersCreationContext): StatFilter {
  const pseudo: Stat = {
    ref,
    matchers: [{ string: ref }],
    trade: { ids: { [ModifierType.Pseudo]: [tradeId] } },
    better: StatBetter.PositiveRoll
  }
  return { ...noSourcePseudoToFilter({ pseudo, ...look }, ctx), tag: FilterTag.Property, sources }
}

/** A row for a stat no mod of the item gives by itself: nothing to list as its sources. */
export function noSourcePseudoToFilter ({ pseudo, roll, dp = false, disabled, hidden }: {
  pseudo: Stat
  roll: StatRoll | undefined
  dp?: boolean
} & RowState, ctx: FiltersCreationContext): StatFilter {
  const type = ModifierType.Pseudo
  const row = calculatedStatToFilter({
    stat: pseudo,
    type,
    sources: [{
      modifier: { info: { type, tags: [] }, stats: [] },
      stat: {
        stat: pseudo,
        translation: pseudo.matchers[0],
        roll: roll && { dp, unscalable: false, ...roll }
      },
      contributes: roll
    }]
  }, ctx.searchInRange, ctx.item)

  row.sources = []
  row.disabled = disabled ?? row.disabled
  if (hidden != null) row.hidden = hidden
  return row
}

export function filterEquipmentProps (ctx: FiltersCreationContext) {
  const { category } = ctx.item
  if (!category) return
  if (ARMOUR.has(category)) armourProps(ctx)
  if (WEAPON.has(category)) weaponProps(ctx)
}

export function filterBasePercentile (ctx: FiltersCreationContext, unticked = false) {
  const value = ctx.item.basePercentile
  if (value == null) return
  ctx.filters.push(propToFilter({
    ref: 'Base Percentile: #%',
    tradeId: 'item.base_percentile',
    roll: { min: 0, max: 100, value },
    sources: [],
    disabled: unticked || value < 50
  }, ctx))
}

export function filterMemoryStrands (ctx: FiltersCreationContext, hidden?: string) {
  const value = ctx.item.memoryStrands
  if (value == null) return
  ctx.filters.push(propToFilter({
    ref: 'Memory Strands: #',
    tradeId: 'item.memory_strands',
    roll: { min: 0, max: 100, value },
    sources: [],
    disabled: value < 60 || hidden !== undefined,
    hidden
  }, ctx))
}

// Facetor's Lens, read in millions ("Stored Experience: 512M"; decimals only
// under 10M). Rounded down, so the default search never asks for more than the
// lens holds. A lens under 10,000 reads 0: left unticked.
export function filterStoredExperience (ctx: FiltersCreationContext) {
  const stored = ctx.item.storedExperience
  if (stored == null) return
  const value = Math.floor(stored / 1e4) / 100
  ctx.filters.push(propToFilter({
    ref: 'Stored Experience: #M',
    tradeId: 'item.stored_experience',
    roll: { min: 0, max: value, value },
    dp: true,
    sources: [],
    disabled: value === 0
  }, ctx))
}

// ---- armour ----

type DefenceKey = 'armourAR' | 'armourEV' | 'armourES' | 'armourWARD'

const DEFENCES: Array<{
  key: DefenceKey
  base: 'ar' | 'ev' | 'es' | 'ward'
  mods: { flat: string[], incr: string[] }
  ref: string
  tradeId: InternalTradeId
}> = [
  { key: 'armourAR', base: 'ar', mods: QUALITY_STATS.ARMOUR, ref: 'Armour: #', tradeId: 'item.armour' },
  { key: 'armourEV', base: 'ev', mods: QUALITY_STATS.EVASION, ref: 'Evasion Rating: #', tradeId: 'item.evasion_rating' },
  { key: 'armourES', base: 'es', mods: QUALITY_STATS.ENERGY_SHIELD, ref: 'Energy Shield: #', tradeId: 'item.energy_shield' },
  { key: 'armourWARD', base: 'ward', mods: QUALITY_STATS.WARD, ref: 'Ward: #', tradeId: 'item.ward' }
]

/** The rows a base's own roll moves. */
export const BASE_PCTL_AFFECTED_IDS: string[] = DEFENCES.map(({ tradeId }) => tradeId)

// Block on armour also scales with "increased Chance to Block" (added in 3.25).
const BLOCK_MODS = {
  flat: [stat('+#% Chance to Block')],
  incr: [stat('#% increased Chance to Block')]
}

/** The local mods inside an armour's numbers. */
export const ARMOUR_STATS = new Set<string>(
  [...DEFENCES.map(({ mods }) => mods), BLOCK_MODS].flatMap(({ flat, incr }) => [...flat, ...incr]))

function armourProps (ctx: FiltersCreationContext) {
  const { item } = ctx
  // A PoE 2 base's defences don't roll: its base is what the copy's numbers
  // leave (the data's can disagree, which turned the range around).
  const ranges = isPoe2Data() ? undefined : (item.uniqueBase ?? item.info).armour
  // With several defences, each alone says little about the item.
  const hasOne = DEFENCES.filter(({ key }) => item[key] != null).length === 1

  const before = ctx.filters.length
  for (const { key, base, mods, ref, tradeId } of DEFENCES) {
    const total = item[key]
    if (total) {
      ctx.filters.push(propToFilter({
        ref, tradeId, ...propAt20Quality(total, mods, ranges?.[base], item), disabled: !hasOne
      }, ctx))
    }
  }
  if (item.armourBLOCK) {
    ctx.filters.push(propToFilter({
      ref: 'Block: #%', tradeId: 'item.block', ...calcPropBounds(item.armourBLOCK, BLOCK_MODS, item), disabled: true
    }, ctx))
  }
  if (ctx.filters.length > before) takeOutCounted(ctx, ARMOUR_STATS)
}

// ---- weapons ----

/** The local mods inside a weapon's numbers. Chaos damage keeps its own row. */
export const WEAPON_STATS = new Set<string>([
  ...QUALITY_STATS.PHYSICAL_DAMAGE.flat,
  ...QUALITY_STATS.PHYSICAL_DAMAGE.incr,
  stat('Adds # to # Fire Damage'),
  stat('Adds # to # Cold Damage'),
  stat('Adds # to # Lightning Damage'),
  stat('#% increased Attack Speed'),
  stat('#% increased Critical Strike Chance')
])

// PoE 2's local crit mod adds to the weapon's Critical Hit Chance.
const POE2_LOCAL_CRIT = '#% to Critical Hit Chance'
const POE2_WEAPON_STATS = new Set<string>([...WEAPON_STATS, POE2_LOCAL_CRIT])

/** Weapons whose physical damage is looked for. */
const PHYSICAL_WEAPONS = new Set([
  ItemCategory.OneHandedAxe, ItemCategory.TwoHandedAxe, ItemCategory.OneHandedSword, ItemCategory.TwoHandedSword,
  ItemCategory.Bow, ItemCategory.Warstaff, ItemCategory.Crossbow, ItemCategory.Spear, ItemCategory.Trap
])
const POE2_PHYSICAL_WEAPONS = new Set([
  ...PHYSICAL_WEAPONS,
  ItemCategory.OneHandedMace, ItemCategory.TwoHandedMace, ItemCategory.Flail, ItemCategory.Talisman
])

/** A kind of damage under this share of the total is folded away. */
const MAIN_SHARE = 0.67

function weaponProps (ctx: FiltersCreationContext) {
  const { item } = ctx
  const poe2 = isPoe2Data()
  // The parts come from weapon-dps.ts; Total DPS counts local chaos, as the trade site's does.
  const { aps, apsSources, phys, ele, chaos, total } = weaponDps(item)
  const add = (row: Parameters<typeof propToFilter>[0]) => { ctx.filters.push(propToFilter(row, ctx)) }

  // Shares of the two together, without chaos.
  const isSmall = (part: StatRoll) => part.value / (phys.value + ele.value) < MAIN_SHARE
  const elePicked = Boolean(item.weaponELEMENTAL) && !isSmall(ele)
  const physPicked = Boolean(item.weaponPHYSICAL) && !isSmall(phys) &&
    (poe2 ? POE2_PHYSICAL_WEAPONS : PHYSICAL_WEAPONS).has(item.category!)

  if ([item.weaponPHYSICAL, item.weaponELEMENTAL, chaos.value].filter(Boolean).length >= 2) {
    // One DPS row starts picked: the kind that makes up most of it, else the total.
    // With chaos as the second kind it waits unpicked.
    const picked = item.weaponPHYSICAL && item.weaponELEMENTAL && !elePicked && !physPicked
    add({ ref: 'Total DPS: #', tradeId: 'item.total_dps', roll: total, sources: [], disabled: !picked })
  }

  if (item.weaponELEMENTAL) {
    const small = isSmall(ele)
    add({
      ref: 'Elemental DPS: #',
      tradeId: 'item.elemental_dps',
      roll: ele,
      sources: [],
      disabled: !elePicked,
      hidden: small ? 'filters.hide_ele_dps' : undefined
    })
  }
  if (item.weaponPHYSICAL) {
    const small = isSmall(phys)
    add({
      ref: 'Physical DPS: #',
      tradeId: 'item.physical_dps',
      roll: phys,
      sources: [],
      disabled: !physPicked,
      hidden: small ? 'filters.hide_phys_dps' : undefined
    })
  }

  // A PoE 2 caster weapon (wand, sceptre, staff) has no attack speed.
  if (item.weaponAS || !poe2) {
    add({ ref: 'Attacks per Second: #', tradeId: 'item.aps', roll: aps, sources: apsSources, dp: true, disabled: true })
  }
  if (item.weaponCRIT) {
    const [ref, mods] = poe2
      ? ['Critical Hit Chance: #%', { flat: [POE2_LOCAL_CRIT], incr: [] }]
      : ['Critical Strike Chance: #%', { flat: [], incr: ['#% increased Critical Strike Chance'] }]
    add({ ref, tradeId: 'item.crit', ...calcPropBounds(item.weaponCRIT, mods, item), dp: true, disabled: true })
  }

  if (item.weaponPHYSICAL || item.weaponELEMENTAL || item.weaponAS || item.weaponCRIT) {
    takeOutCounted(ctx, poe2 ? POE2_WEAPON_STATS : WEAPON_STATS)
  }
}

/** The local mods behind a number are kept aside, so the list can still list
 *  them as the game's tooltip does (initUiModFilters adds them back). */
function takeOutCounted (ctx: FiltersCreationContext, counted: Set<string>) {
  // PoE 2's refs drop PoE 1's leading "+" ("# to Armour").
  const poe2 = isPoe2Data()
  const isCounted = ({ stat: { ref } }: ParsedItem['statsByType'][number]) => counted.has(ref) || (poe2 && counted.has('+' + ref))
  ctx.inTotal = [...ctx.inTotal ?? [], ...ctx.statsByType.filter(isCounted)]
  ctx.statsByType = ctx.statsByType.filter(mod => !isCounted(mod))
}
