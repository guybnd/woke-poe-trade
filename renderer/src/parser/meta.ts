export enum ItemCategory {
  Map = 'Map',
  CapturedBeast = 'Captured Beast',
  MetamorphSample = 'Metamorph Sample',
  Helmet = 'Helmet',
  BodyArmour = 'Body Armour',
  Gloves = 'Gloves',
  Boots = 'Boots',
  Shield = 'Shield',
  Amulet = 'Amulet',
  Belt = 'Belt',
  Ring = 'Ring',
  Flask = 'Flask',
  AbyssJewel = 'Abyss Jewel',
  Jewel = 'Jewel',
  Quiver = 'Quiver',
  Claw = 'Claw',
  Bow = 'Bow',
  Sceptre = 'Sceptre',
  Wand = 'Wand',
  FishingRod = 'Fishing Rod',
  Staff = 'Staff',
  Warstaff = 'Warstaff',
  Dagger = 'Dagger',
  RuneDagger = 'Rune Dagger',
  OneHandedAxe = 'One-Handed Axe',
  TwoHandedAxe = 'Two-Handed Axe',
  OneHandedMace = 'One-Handed Mace',
  TwoHandedMace = 'Two-Handed Mace',
  OneHandedSword = 'One-Handed Sword',
  TwoHandedSword = 'Two-Handed Sword',
  ClusterJewel = 'Cluster Jewel',
  HeistBlueprint = 'Heist Blueprint',
  HeistContract = 'Heist Contract',
  HeistTool = 'Heist Tool',
  HeistBrooch = 'Heist Brooch',
  HeistGear = 'Heist Gear',
  HeistCloak = 'Heist Cloak',
  Trinket = 'Trinket',
  Invitation = 'Invitation',
  ExpeditionLogbook = 'Expedition Logbook',
  Gem = 'Gem',
  Currency = 'Currency',
  DivinationCard = 'Divination Card',
  Voidstone = 'Voidstone',
  Sentinel = 'Sentinel',
  MemoryLine = 'Memory Line',
  SanctumRelic = 'Sanctum Relic',
  Tincture = 'Tincture',
  Charm = 'Charm',
  Idol = 'Idol',
  Graft = 'Graft',
  Chart = 'Chart',
  Viscera = 'Viscera',
  MercenaryWarrant = 'Mercenary Warrant',
  // PoE 2's own classes, named as its data names them.
  Crossbow = 'Crossbow',
  Spear = 'Spear',
  Flail = 'Flail',
  Talisman = 'Talisman',
  Focus = 'Focus',
  Buckler = 'Buckler',
  // 1.0's traps: two-handed weapons with their own damage (data names the class TrapTool).
  Trap = 'TrapTool'
}

export const WEAPON_ONE_HANDED_MELEE = new Set([
  ItemCategory.OneHandedAxe,
  ItemCategory.OneHandedMace,
  ItemCategory.OneHandedSword,
  ItemCategory.Claw,
  ItemCategory.Dagger,
  ItemCategory.RuneDagger,
  ItemCategory.Sceptre,
  ItemCategory.Spear,
  ItemCategory.Flail
])

export const WEAPON_ONE_HANDED = new Set([
  ItemCategory.Wand,
  ...WEAPON_ONE_HANDED_MELEE
])

export const WEAPONE_TWO_HANDED_MELEE = new Set([
  ItemCategory.TwoHandedAxe,
  ItemCategory.TwoHandedMace,
  ItemCategory.TwoHandedSword,
  ItemCategory.Staff,
  ItemCategory.Warstaff,
  ItemCategory.Talisman
])

export const WEAPON = new Set([
  ItemCategory.FishingRod,
  ItemCategory.Bow,
  ItemCategory.Crossbow,
  ItemCategory.Trap,
  ...WEAPON_ONE_HANDED,
  ...WEAPONE_TWO_HANDED_MELEE
])

export const ARMOUR = new Set([
  ItemCategory.BodyArmour,
  ItemCategory.Boots,
  ItemCategory.Gloves,
  ItemCategory.Helmet,
  ItemCategory.Shield,
  ItemCategory.Focus,
  ItemCategory.Buckler
])

export const JEWELLERY = new Set([
  ItemCategory.Amulet,
  ItemCategory.Belt,
  ItemCategory.Ring
])

export const HEIST_EQUIPMENT = new Set([
  ItemCategory.HeistTool,
  ItemCategory.HeistBrooch,
  ItemCategory.HeistGear,
  ItemCategory.HeistCloak
])

export const MAGIC_ONLY_OR_UNIQUE_ITEM = new Set([
  ItemCategory.Flask,
  ItemCategory.Tincture,
  ItemCategory.Voidstone,
  ItemCategory.SanctumRelic,
  ItemCategory.Charm
])

export const CONSUMABLE_CRAFTABLE_ITEM = new Set([
  ItemCategory.Map,
  ItemCategory.HeistBlueprint,
  ItemCategory.HeistContract,
  ItemCategory.Invitation,
  ItemCategory.MemoryLine,
  ItemCategory.ExpeditionLogbook,
  ItemCategory.Chart
])
