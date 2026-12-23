// The order an item copy is read in. A section goes to the first step that
// takes it, so what a line looks like matters less the later its step is.
import * as name from './name-steps'
import * as number from './number-steps'
import * as mod from './mod-steps'
import type { ParserStep } from './steps'

/** The item's numbers and marks, in both games. */
export const NUMBER_STEPS: ParserStep[] = [
  number.itemLevel,
  number.talismanTier,
  number.visceraSlot,
  number.visceraHelp,
  number.gem,
  number.vaalGem,
  number.defences,
  number.weapon,
  mod.accessory,
  number.flask,
  number.tincture,
  number.stackSize,
  number.storedExperience,
  number.corrupted,
  mod.imbuedGem,
  number.foil,
  number.influence
]

/** Items with sections of their own, then the mods, in both games. */
export const MOD_STEPS: ParserStep[] = [
  mod.chart,
  mod.areaLevel,
  mod.templeRooms,
  mod.mirroredTablet,
  mod.filledCoffin,
  number.mirrored,
  number.split,
  number.sentinelCharge,
  mod.scryingOrb,
  mod.mercenary,
  mod.logbookAreas,
  mod.mercenarySkills,
  number.requirements,
  mod.mods,
  mod.corruptedByImplicit,
  mod.synthesisImplicits,
  mod.outOfRangeRolls,
  mod.totals,
  mod.fracturedByMod,
  name.pickVariant
]

export const POE1_STEPS: readonly ParserStep[] = [
  name.unidentified,
  name.superior,
  name.foulborn,
  name.fated,
  name.vestigial,
  name.synthesised,
  name.helpText,
  name.mapTier,
  name.plainName,
  name.findBase,
  ...NUMBER_STEPS,
  mod.map,
  number.sockets,
  mod.heistContract,
  mod.heistBlueprint,
  ...MOD_STEPS,
  number.dustValue,
  number.basePercentile
]
