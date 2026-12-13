import { calculatedStatToFilter, FiltersCreationContext } from '../create-stat-filters'
import { calcPropBounds, propAt20Quality, QUALITY_STATS } from '@/parser/calc-q20'
import { weaponDps } from '@/web/woke/price-insight/weapon-dps'
import { stat, StatBetter, Stat, isPoe2Data } from '@/assets/data'
import { ARMOUR, WEAPON, ItemCategory } from '@/parser/meta'
import { ParsedItem } from '@/parser'
import { ModifierType, StatRoll, StatSource } from '@/parser/modifiers'
import { FilterTag, InternalTradeId, StatFilter } from '../interfaces'

export const BASE_PCTL_AFFECTED_IDS = ['item.armour', 'item.evasion_rating', 'item.energy_shield', 'item.ward']

export function filterEquipmentProps (ctx: FiltersCreationContext) {
  if (ARMOUR.has(ctx.item.category!)) {
    armourProps(ctx)
  }
  if (WEAPON.has(ctx.item.category!)) {
    weaponProps(ctx)
  }
}

export function filterBasePercentile (ctx: FiltersCreationContext, unticked = false) {
  if (ctx.item.basePercentile != null) {
    ctx.filters.push(propToFilter({
      ref: 'Base Percentile: #%',
      tradeId: 'item.base_percentile',
      roll: { min: 0, max: 100, value: ctx.item.basePercentile },
      sources: [],
      disabled: unticked || (ctx.item.basePercentile < 50)
    }, ctx))
  }
}

export function filterMemoryStrands (ctx: FiltersCreationContext, hidden?: string) {
  if (ctx.item.memoryStrands != null) {
    ctx.filters.push(propToFilter({
      ref: 'Memory Strands: #',
      tradeId: 'item.memory_strands',
      roll: { min: 0, max: 100, value: ctx.item.memoryStrands },
      sources: [],
      disabled: (ctx.item.memoryStrands < 60 || hidden !== undefined),
      hidden: hidden
    }, ctx))
  }
}

// woke: Facetor's Lens, read in millions ("Stored Experience: 512M"; decimals
// only under 10M). Rounded down, so the default search never asks for more
// than the lens holds. A lens under 10,000 reads 0: left unticked.
export function filterStoredExperience (ctx: FiltersCreationContext) {
  if (ctx.item.storedExperience != null) {
    const millions = Math.floor(ctx.item.storedExperience / 1e4) / 100
    ctx.filters.push(propToFilter({
      ref: 'Stored Experience: #M',
      tradeId: 'item.stored_experience',
      roll: { min: 0, max: millions, value: millions },
      dp: true,
      sources: [],
      disabled: millions === 0
    }, ctx))
  }
}

// Block on armour also scales with "increased Chance to Block" (added in 3.25).
const BLOCK_STATS = {
  flat: [stat('+#% Chance to Block')],
  incr: [stat('#% increased Chance to Block')]
}

export const ARMOUR_STATS = new Set<string>([
  ...QUALITY_STATS.ARMOUR.flat,
  ...QUALITY_STATS.EVASION.flat,
  ...QUALITY_STATS.ENERGY_SHIELD.flat,
  ...QUALITY_STATS.WARD.flat,
  ...QUALITY_STATS.ARMOUR.incr,
  ...QUALITY_STATS.EVASION.incr,
  ...QUALITY_STATS.ENERGY_SHIELD.incr,
  ...QUALITY_STATS.WARD.incr,
  ...BLOCK_STATS.flat,
  ...BLOCK_STATS.incr
])

function armourProps (ctx: FiltersCreationContext) {
  const { item } = ctx

  // woke: a PoE 2 base's defences don't roll: its base is what the copy's
  // numbers leave (the data's can disagree, which turned the range around).
  const baseArmour = isPoe2Data() ? undefined : (item.uniqueBase ?? item.info).armour

  if (item.armourAR) {
    const totalQ20 = propAt20Quality(item.armourAR, QUALITY_STATS.ARMOUR, baseArmour?.ar, item)

    ctx.filters.push(propToFilter({
      ref: 'Armour: #',
      tradeId: 'item.armour',
      roll: totalQ20.roll,
      sources: totalQ20.sources,
      disabled: !isSingleAttrArmour(item)
    }, ctx))
  }

  if (item.armourEV) {
    const totalQ20 = propAt20Quality(item.armourEV, QUALITY_STATS.EVASION, baseArmour?.ev, item)

    ctx.filters.push(propToFilter({
      ref: 'Evasion Rating: #',
      tradeId: 'item.evasion_rating',
      roll: totalQ20.roll,
      sources: totalQ20.sources,
      disabled: !isSingleAttrArmour(item)
    }, ctx))
  }

  if (item.armourES) {
    const totalQ20 = propAt20Quality(item.armourES, QUALITY_STATS.ENERGY_SHIELD, baseArmour?.es, item)

    ctx.filters.push(propToFilter({
      ref: 'Energy Shield: #',
      tradeId: 'item.energy_shield',
      roll: totalQ20.roll,
      sources: totalQ20.sources,
      disabled: !isSingleAttrArmour(item)
    }, ctx))
  }

  if (item.armourWARD) {
    const totalQ20 = propAt20Quality(item.armourWARD, QUALITY_STATS.WARD, baseArmour?.ward, item)

    ctx.filters.push(propToFilter({
      ref: 'Ward: #',
      tradeId: 'item.ward',
      roll: totalQ20.roll,
      sources: totalQ20.sources,
      disabled: !isSingleAttrArmour(item)
    }, ctx))
  }

  if (item.armourBLOCK) {
    const block = calcPropBounds(item.armourBLOCK, BLOCK_STATS, item)

    ctx.filters.push(propToFilter({
      ref: 'Block: #%',
      tradeId: 'item.block',
      roll: block.roll,
      sources: block.sources,
      disabled: true
    }, ctx))
  }

  if (
    item.armourAR ||
    item.armourEV ||
    item.armourES ||
    item.armourWARD ||
    item.armourBLOCK
  ) {
    removeUsedStats(ctx, ARMOUR_STATS)
  }
}

export const WEAPON_STATS = new Set<string>([
  ...QUALITY_STATS.PHYSICAL_DAMAGE.flat,
  ...QUALITY_STATS.PHYSICAL_DAMAGE.incr,
  stat('#% increased Attack Speed'),
  stat('#% increased Critical Strike Chance'),

  // stat('Adds # to # Chaos Damage'),
  stat('Adds # to # Lightning Damage'),
  stat('Adds # to # Cold Damage'),
  stat('Adds # to # Fire Damage')
])

// woke: PoE 2's local crit mod adds to the weapon's Critical Hit Chance.
const POE2_LOCAL_CRIT = '#% to Critical Hit Chance'
const POE2_WEAPON_STATS = new Set<string>([...WEAPON_STATS, POE2_LOCAL_CRIT])

function weaponProps (ctx: FiltersCreationContext) {
  const { item } = ctx
  const poe2 = isPoe2Data()

  // woke: the parts come from weapon-dps.ts; Total DPS counts local chaos, as the trade site's does.
  const parts = weaponDps(item)
  const attackSpeed = { roll: parts.aps, sources: parts.apsSources }
  const pdpsQ20 = parts.phys
  const edps = parts.ele
  // The phys/ele shares that pick and hide rows stay as before, without chaos.
  const dps: StatRoll = {
    value: pdpsQ20.value + edps.value,
    min: pdpsQ20.min + edps.min,
    max: pdpsQ20.max + edps.max
  }

  const partCount = [item.weaponPHYSICAL, item.weaponELEMENTAL, parts.chaos.value].filter(Boolean).length
  if (partCount >= 2) {
    ctx.filters.push(propToFilter({
      ref: 'Total DPS: #',
      tradeId: 'item.total_dps',
      roll: parts.total,
      sources: [],
      // Picked as before (phys and ele); a phys or ele weapon with chaos gets it unpicked.
      disabled: !(item.weaponELEMENTAL && item.weaponPHYSICAL)
    }, ctx))
  }

  if (item.weaponELEMENTAL) {
    ctx.filters.push(propToFilter({
      ref: 'Elemental DPS: #',
      tradeId: 'item.elemental_dps',
      roll: edps,
      sources: [],
      disabled: (edps.value / dps.value < 0.67),
      hidden: (edps.value / dps.value < 0.67) ? 'filters.hide_ele_dps' : undefined
    }, ctx))
  }

  if (item.weaponPHYSICAL) {
    ctx.filters.push(propToFilter({
      ref: 'Physical DPS: #',
      tradeId: 'item.physical_dps',
      roll: pdpsQ20,
      sources: [],
      disabled: !isPdpsImportant(item) || (pdpsQ20.value / dps.value < 0.67),
      hidden: (pdpsQ20.value / dps.value < 0.67) ? 'filters.hide_phys_dps' : undefined
    }, ctx))
  }

  // A PoE 2 caster weapon (wand, sceptre, staff) has no attack speed.
  if (!poe2 || item.weaponAS) {
    ctx.filters.push(propToFilter({
      ref: 'Attacks per Second: #',
      tradeId: 'item.aps',
      roll: attackSpeed.roll,
      sources: attackSpeed.sources,
      dp: true,
      disabled: true
    }, ctx))
  }

  if (item.weaponCRIT) {
    const critChance = poe2
      ? calcPropBounds(item.weaponCRIT, { incr: [], flat: [POE2_LOCAL_CRIT] }, item)
      : calcPropBounds(item.weaponCRIT, { incr: ['#% increased Critical Strike Chance'], flat: [] }, item)

    ctx.filters.push(propToFilter({
      ref: poe2 ? 'Critical Hit Chance: #%' : 'Critical Strike Chance: #%',
      tradeId: 'item.crit',
      roll: critChance.roll,
      sources: critChance.sources,
      dp: true,
      disabled: true
    }, ctx))
  }

  if (
    item.weaponAS ||
    item.weaponCRIT ||
    item.weaponELEMENTAL ||
    item.weaponPHYSICAL
  ) {
    removeUsedStats(ctx, poe2 ? POE2_WEAPON_STATS : WEAPON_STATS)
  }
}

function removeUsedStats (ctx: FiltersCreationContext, stats: Set<string>) {
  // woke: the local mods behind a property total are kept aside, so PoE mode can
  // still list them as the game's tooltip does (initUiModFilters adds them back).
  // PoE 2's refs drop PoE 1's leading "+" ("# to Armour").
  const poe2 = isPoe2Data()
  const has = (ref: string) => stats.has(ref) || (poe2 && stats.has('+' + ref))
  const used = ctx.statsByType.filter(m => has(m.stat.ref))
  ctx.inTotal = [...(ctx.inTotal ?? []), ...used]
  ctx.statsByType = ctx.statsByType.filter(m => !has(m.stat.ref))
}

function isSingleAttrArmour (item: ParsedItem) {
  return [
    item.armourAR,
    item.armourEV,
    item.armourES,
    item.armourWARD
  ].filter(value => value != null).length === 1
}

function isPdpsImportant (item: ParsedItem) {
  switch (item.category) {
    case ItemCategory.OneHandedAxe:
    case ItemCategory.TwoHandedAxe:
    case ItemCategory.OneHandedSword:
    case ItemCategory.TwoHandedSword:
    case ItemCategory.Bow:
    case ItemCategory.Warstaff:
    case ItemCategory.Crossbow:
    case ItemCategory.Spear:
    case ItemCategory.Trap:
      return true
    // woke: PoE 2's maces, flails and talismans are its physical weapons.
    case ItemCategory.OneHandedMace:
    case ItemCategory.TwoHandedMace:
    case ItemCategory.Flail:
    case ItemCategory.Talisman:
      return isPoe2Data()
    default:
      return false
  }
}

export function propToFilter (opts: {
  ref: string
  tradeId: InternalTradeId
  roll: StatRoll | undefined
  sources: StatSource[]
  dp?: boolean
  disabled?: StatFilter['disabled']
  hidden?: StatFilter['hidden']
}, ctx: FiltersCreationContext): StatFilter {
  const stat: Stat = {
    ref: opts.ref,
    matchers: [{ string: opts.ref }],
    trade: { ids: { pseudo: [opts.tradeId] } },
    better: StatBetter.PositiveRoll
  }
  const filter = noSourcePseudoToFilter({
    pseudo: stat,
    roll: opts.roll,
    dp: opts.dp,
    disabled: opts.disabled,
    hidden: opts.hidden
  }, ctx)

  filter.tag = FilterTag.Property
  filter.sources = opts.sources

  return filter
}

export function noSourcePseudoToFilter (opts: {
  pseudo: Stat
  roll: StatRoll | undefined
  dp?: boolean
  disabled?: StatFilter['disabled']
  hidden?: StatFilter['hidden']
}, ctx: FiltersCreationContext): StatFilter {
  const filter = calculatedStatToFilter({
    stat: opts.pseudo,
    type: ModifierType.Pseudo,
    sources: [{
      modifier: {
        info: { type: ModifierType.Pseudo, tags: [] },
        stats: []
      },
      stat: {
        stat: opts.pseudo,
        translation: opts.pseudo.matchers[0],
        roll: (opts.roll)
          ? {
              dp: opts.dp ?? false,
              unscalable: false,
              ...opts.roll
            }
          : undefined
      },
      contributes: opts.roll
    }]
  }, ctx.searchInRange, ctx.item)

  filter.sources = []
  if (opts.disabled != null) filter.disabled = opts.disabled
  if (opts.hidden != null) filter.hidden = opts.hidden

  return filter
}
