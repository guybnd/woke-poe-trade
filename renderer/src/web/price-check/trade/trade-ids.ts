// What the trade site calls each kind of item, in both games.
import { ItemCategory } from '@/parser/meta'
import type { VisceraSlot } from '@/parser/ParsedItem'

const IDS_BY_KIND: Record<string, Record<string, ItemCategory>> = {
  weapon: {
    bow: ItemCategory.Bow,
    claw: ItemCategory.Claw,
    dagger: ItemCategory.Dagger,
    runedagger: ItemCategory.RuneDagger,
    oneaxe: ItemCategory.OneHandedAxe,
    onemace: ItemCategory.OneHandedMace,
    onesword: ItemCategory.OneHandedSword,
    sceptre: ItemCategory.Sceptre,
    staff: ItemCategory.Staff,
    warstaff: ItemCategory.Warstaff,
    twoaxe: ItemCategory.TwoHandedAxe,
    twomace: ItemCategory.TwoHandedMace,
    twosword: ItemCategory.TwoHandedSword,
    wand: ItemCategory.Wand,
    rod: ItemCategory.FishingRod,
    // PoE 2 only.
    crossbow: ItemCategory.Crossbow,
    spear: ItemCategory.Spear,
    flail: ItemCategory.Flail,
    talisman: ItemCategory.Talisman,
    trap: ItemCategory.Trap
  },
  armour: {
    helmet: ItemCategory.Helmet,
    chest: ItemCategory.BodyArmour,
    gloves: ItemCategory.Gloves,
    boots: ItemCategory.Boots,
    shield: ItemCategory.Shield,
    quiver: ItemCategory.Quiver,
    // PoE 2 only.
    focus: ItemCategory.Focus,
    buckler: ItemCategory.Buckler
  },
  accessory: {
    amulet: ItemCategory.Amulet,
    belt: ItemCategory.Belt,
    ring: ItemCategory.Ring,
    trinket: ItemCategory.Trinket
  },
  jewel: {
    '': ItemCategory.Jewel,
    'abyss': ItemCategory.AbyssJewel,
    'cluster': ItemCategory.ClusterJewel
  },
  heistmission: {
    blueprint: ItemCategory.HeistBlueprint,
    contract: ItemCategory.HeistContract
  },
  heistequipment: {
    heisttool: ItemCategory.HeistTool,
    heistreward: ItemCategory.HeistBrooch,
    heistweapon: ItemCategory.HeistGear,
    heistutility: ItemCategory.HeistCloak
  },
  sanctum: { relic: ItemCategory.SanctumRelic },
  azmeri: { charm: ItemCategory.Charm },
  // Kinds with nothing under them.
  map: { '': ItemCategory.Map },
  chart: { '': ItemCategory.Chart },
  flask: { '': ItemCategory.Flask },
  tincture: { '': ItemCategory.Tincture },
  idol: { '': ItemCategory.Idol },
  graft: { '': ItemCategory.Graft },
  viscera: { '': ItemCategory.Viscera }
}

export const CATEGORY_TO_TRADE_ID: ReadonlyMap<ItemCategory, string> = new Map(
  Object.entries(IDS_BY_KIND).flatMap(([kind, parts]) =>
    Object.entries(parts).map(([part, category]) => [category, part ? `${kind}.${part}` : kind] as const)))

// The trade site splits Viscera by the Wickerman slot the item text names.
export const VISCERA_SLOT_TRADE_ID: Record<VisceraSlot, string> = {
  'Head': 'viscera.head',
  'Torso': 'viscera.body',
  'Upper Limb': 'viscera.arm',
  'Lower Limb': 'viscera.leg'
}
