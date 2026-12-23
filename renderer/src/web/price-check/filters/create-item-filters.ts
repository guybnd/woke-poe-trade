import type { ItemFilters } from './interfaces'
import { ParsedItem, ItemCategory, ItemRarity, type SocketColours } from '@/parser'
import { MAGIC_ONLY_OR_UNIQUE_ITEM, CONSUMABLE_CRAFTABLE_ITEM, JEWELLERY, WEAPON, ARMOUR, HEIST_EQUIPMENT } from '@/parser/meta'
import { getPropQuality } from '@/parser/calc-q20'
import { tradeTag } from '../trade/common'
import { ModifierType, ModifierMechanic } from '@/parser/modifiers'
import { BaseType, ITEM_BY_REF, isPoe2Data } from '@/assets/data'
import { CATEGORY_TO_TRADE_ID, VISCERA_SLOT_TRADE_ID } from '../trade/pathofexile-trade'
import { PERMANENT_SC } from '../../background/Leagues'
import { isCorpse } from '@/web/woke/shared/corpses'

// The unique line that locks an item's sockets (Skin of the Loyal / Lords).
const SOCKETS_LOCKED = 'Sockets cannot be modified'

// The gear that can have 5 or 6 links: body armour and two-handed weapons.
const FIVE_LINK_GEAR = new Set<ItemCategory | undefined>([
  ItemCategory.BodyArmour, ItemCategory.Bow, ItemCategory.Staff, ItemCategory.Warstaff,
  ItemCategory.TwoHandedAxe, ItemCategory.TwoHandedMace, ItemCategory.TwoHandedSword
])

// "R-G B": three sockets; the largest linked group is two.
// Only gem sockets (R G B W): abyssal (A) and delve (D) sockets take no links.
export function socketCount (layout: string): number {
  return layout.split(/[ -]/).filter(s => /^[RGBW]$/.test(s)).length
}
export function maxLinks (layout: string): number {
  return Math.max(0, ...layout.trim().split(/ +/).map(g => g.split('-').filter(Boolean).length))
}

/** The R / G / B tiles (no white, Guy 23 Dec) at the item's own counts; `on` switches on each colour it has.
 *  A colour the item lacks waits at 1, dashed, so switching it on asks for one. */
export function socketColourFilters (colours: SocketColours, on: boolean): NonNullable<ItemFilters['socketColours']> {
  const tile = (n: number) => n > 0
    ? { value: n, disabled: !on }
    : { value: 1, disabled: true, suggested: true }
  return { r: tile(colours.r), g: tile(colours.g), b: tile(colours.b) }
}

export const SPECIAL_SUPPORT_GEM = ['Empower Support', 'Enlighten Support', 'Enhance Support']

export interface CreateOptions {
  league: string
  merchantOnly: boolean
  currency: string | null
  collapseListings: 'app' | 'api'
  activateStockFilter: boolean
  exact: boolean
  useEn: boolean
}

const NO_REQ_LEVEL = new Set<ItemCategory>([ItemCategory.Gem, ItemCategory.Chart, ItemCategory.Viscera, ItemCategory.Charm, ItemCategory.SanctumRelic])

export function createFilters (
  item: ParsedItem,
  opts: CreateOptions
): ItemFilters {
  const filters: ItemFilters = {
    searchExact: {},
    trade: {
      offline: false,
      onlineInLeague: false,
      merchantOnly: opts.merchantOnly &&
        // these are Divination Cards, and some items at start of league
        // that are on Currency Exchange but was not added to Bulk section of site yet
        !(item.info.exchangeable && !item.info.tradeTag),
      listed: null,
      currency: opts.currency,
      league: opts.league,
      collapseListings: opts.collapseListings,
      collapseMerchant: false
    }
  }

  if (
    (!item.info.craftable || CONSUMABLE_CRAFTABLE_ITEM.has(item.category!)) &&
    item.rarity !== ItemRarity.Unique
  ) {
    if (!opts.currency) {
      filters.trade.currency = 'chaos_divine'
    }
    if (item.info.refName !== 'Mercenary Warrant') {
      filters.trade.collapseMerchant = true
    }
  }

  if (item.category === ItemCategory.Gem) {
    return createGemFilters(item, filters, opts)
  }
  if (item.category === ItemCategory.CapturedBeast) {
    filters.searchExact = {
      baseType: item.info.name,
      baseTypeTrade: t(opts, item.info)
    }
    return filters
  }
  if (item.stackSize || tradeTag(item) || item.info.exchangeable) {
    filters.stackSize = {
      value: item.stackSize?.value || 1,
      disabled: !(item.stackSize && item.stackSize.value > 1 && opts.activateStockFilter)
    }
  }
  if (item.category === ItemCategory.Invitation) {
    filters.searchExact = {
      baseType: item.info.name,
      baseTypeTrade: t(opts, item.info)
    }
    return filters
  }
  if (item.category === ItemCategory.MetamorphSample) {
    filters.searchExact = {
      baseType: item.info.name,
      baseTypeTrade: t(opts, item.info)
    }
    filters.itemLevel = {
      value: item.itemLevel!,
      disabled: false
    }
    return filters
  }
  if (item.info.refName === 'Scrying Orb') {
    filters.searchExact = {
      baseType: item.info.name,
      baseTypeTrade: t(opts, item.info),
      // woke: a copy that names no area searches every orb.
      sub: item.mapArea && {
        baseType: item.mapArea.name,
        baseTypeTrade: item.mapArea.tradeDisc!,
        discriminatorTrade: item.info.tradeDisc!,
        disabled: false
      }
    }
    return filters
  }
  if (
    item.category === ItemCategory.DivinationCard ||
    item.category === ItemCategory.Currency ||
    item.info.refName === 'Charged Compass' ||
    // woke: a Chronicle has no category in the data, so its area level
    // brackets below were never reached (it searched by item level instead).
    item.info.refName === 'Chronicle of Atzoatl'
  ) {
    filters.searchExact = {
      baseType: item.info.name,
      baseTypeTrade: t(opts, item.info)
    }
    if (item.info.refName === 'Chronicle of Atzoatl') {
      filters.areaLevel = {
        value: floorToBracket(item.areaLevel!, [1, 68, 73, 75, 78, 80, 84]),
        disabled: false
      }
    } else if (item.info.refName === 'Mirrored Tablet') {
      filters.areaLevel = {
        value: item.areaLevel!,
        disabled: false
      }
    } else if (item.info.refName === 'Forbidden Tome') {
      filters.areaLevel = {
        value: item.areaLevel!,
        disabled: false
      }
      if (item.areaLevel! < 83) {
        filters.areaLevel.max = item.areaLevel!
      }
    } else if (item.itemLevel) {
      // Incubators, Wombgifts
      filters.itemLevel = {
        value: item.itemLevel,
        // woke: a corpse's item level doesn't change its price (Guy, 2026-11-26): the chip starts off.
        disabled: isCorpse(item.info.refName)
      }
    }
    return filters
  }

  if (item.category === ItemCategory.Map) {
    if (item.info.area?.blighted) {
      filters.searchExact = {
        baseType: item.info.name,
        baseTypeTrade: t(opts, ITEM_BY_REF('ITEM', 'Map')![0]),
        discriminatorTrade: 'map',
        // woke: a copy can come without its area (a white Tier 16): searched as
        // any blighted map of its tier.
        sub: item.mapArea && {
          baseType: item.mapArea.name,
          baseTypeTrade: item.mapArea.tradeDisc!,
          discriminatorTrade: item.info.tradeDisc!,
          disabled: false
        }
      }
    } else if (item.rarity === ItemRarity.Unique && item.uniqueBase) {
      filters.searchExact = {
        name: item.info.name,
        nameTrade: t(opts, item.info),
        baseTypeTrade: t(opts, item.uniqueBase)
      }
    } else {
      filters.searchExact = {
        baseType: item.info.name,
        baseTypeTrade: t(opts, item.info)
      }
    }

    if (item.info.refName === 'Map' || item.uniqueBase?.refName === 'Map') {
      filters.searchExact.discriminatorTrade = 'map'
    }

    if (item.info.refName === 'Blighted Map') {
      filters.mapBlighted = { value: 'Blighted' }
    } else if (item.info.refName === 'Blight-ravaged Map') {
      filters.mapBlighted = { value: 'Blight-ravaged' }
    } else if (item.info.refName === 'Map') {
      filters.mapBlighted = { value: false }
    }

    if (item.mapCompletionReward) {
      filters.mapCompletionReward = {
        name: item.mapCompletionReward.name,
        nameTrade: t(opts, item.mapCompletionReward)
      }
    }

    if (item.mapTier) {
      filters.mapTier = {
        value: item.mapTier,
        disabled: false
      }
    }
  // woke: a PoE 2 0.5 Logbook has no area level; it trades by name in bulk.
  } else if (item.info.refName === 'Expedition Logbook' && item.areaLevel != null) {
    filters.searchExact = {
      baseType: item.info.name,
      baseTypeTrade: t(opts, item.info)
    }
    filters.areaLevel = {
      value: floorToBracket(item.areaLevel!, [1, 68, 73, 78, 81, 83]),
      disabled: false
    }
  } else if (item.category === ItemCategory.Chart) {
    filters.searchExact = {
      baseType: item.info.name,
      baseTypeTrade: t(opts, item.info)
    }
    filters.searchRelaxed = {
      category: item.category,
      disabled: false,
      sub: {
        baseType: item.mapArea!.name,
        baseTypeTrade: item.mapArea!.tradeDisc!,
        discriminatorTrade: item.info.tradeDisc!,
        disabled: false
      }
    }
  } else if (item.rarity === ItemRarity.Unique && item.uniqueBase) {
    filters.searchExact = {
      name: item.info.name,
      nameTrade: t(opts, item.info),
      baseTypeTrade: t(opts, item.uniqueBase)
    }
  } else {
    filters.searchExact = {
      baseType: item.info.name,
      baseTypeTrade: t(opts, item.info)
    }
    if (item.category && CATEGORY_TO_TRADE_ID.has(item.category)) {
      // woke: a fractured item is priced as a base (Guy, 2026-11-16): the
      // fractured mod only means something on that base, so base type starts ticked.
      let disabled = opts.exact || item.isFractured === true
      if (
        item.category === ItemCategory.ClusterJewel ||
        item.category === ItemCategory.Idol ||
        item.category === ItemCategory.Graft ||
        item.category === ItemCategory.HeistBlueprint
      ) {
        disabled = true
      } else if (
        item.category === ItemCategory.SanctumRelic ||
        item.category === ItemCategory.Charm ||
        item.category === ItemCategory.HeistContract
      ) {
        disabled = false
      }
      filters.searchRelaxed = {
        category: item.category,
        disabled: disabled
      }
      if (item.category === ItemCategory.Viscera && item.visceraSlot) {
        filters.searchRelaxed.categoryTrade = VISCERA_SLOT_TRADE_ID[item.visceraSlot]
      }
    }
  }

  if (item.sentinelCharge != null) {
    filters.sentinelCharge = {
      value: item.sentinelCharge,
      disabled: false
    }
  }

  // Jewellery without catalyst quality: a chip to find only uncatalysed copies.
  // Off by default (Guy's pick; upstream has it on).
  if (JEWELLERY.has(item.category!) && !item.quality) {
    filters.notCatalysed = { disabled: true }
  }
  // woke: PoE 2 catalysed jewellery. trade2 has no catalyst stats, only the
  // item's quality: an off chip to find copies with at least this much.
  if (JEWELLERY.has(item.category!) && item.catalystKind && item.quality) {
    filters.quality = { value: item.quality, disabled: true }
  }

  if (item.quality && item.quality >= 20 && !JEWELLERY.has(item.category!)) {
    if (
      item.category === ItemCategory.Flask || item.category === ItemCategory.Tincture ||
      (getPropQuality(item) === 0) || opts.exact // for Weapons & Armour
    ) {
      filters.quality = {
        value: item.quality,
        disabled: (item.quality <= 20)
      }
    }
  }
  // Any item that takes quality gets the box, so you can ask for more than it has (a 27% Twilight Regalia).
  if (!filters.quality && takesQuality(item) && !item.mapCompletionReward) {
    filters.quality = suggestedQuality(item.quality ?? 0)
  }

  // woke: socket colours, only where nothing can change them: on for "Sockets cannot be
  // modified" (Skin of the Loyal / Lords), offered off on corrupted 5L and 6L items.
  const colours = item.sockets?.colours
  if (colours && (colours.r + colours.g + colours.b) > 0) {
    const locked = item.statsByType.some(calc => calc.stat.ref === SOCKETS_LOCKED)
    if (locked || (item.isCorrupted && (item.sockets?.linked ?? 0) >= 5)) {
      filters.socketColours = socketColourFilters(colours, locked)
    }
  }

  if (item.sockets?.linked) {
    filters.linkedSockets = {
      value: item.sockets.linked,
      disabled: false
    }
  } else if (item.sockets?.layout && FIVE_LINK_GEAR.has(item.category) && socketCount(item.sockets.layout) >= 2) {
    // woke: under 5 links the box shows the item's own links, off, so a 4-link
    // can ask for 6 (Guy's pick A, 22 Dec), on gear that can be 5+ linked only.
    filters.linkedSockets = {
      value: maxLinks(item.sockets.layout),
      disabled: true
    }
  }

  const forAdornedJewel = (
    item.rarity === ItemRarity.Magic &&
    // item.isCorrupted && -- let the buyer corrupt
    (item.category === ItemCategory.Jewel || item.category === ItemCategory.AbyssJewel))

  if (!item.isUnmodifiable && (item.info.craftable || item.rarity === ItemRarity.Unique)) {
    // woke: a corruption implicit only comes from corrupting, so an item that
    // has one is priced against other corrupted items.
    const corruptImplicit = item.newMods.some(mod => mod.info.mechanic === ModifierMechanic.Corruption)
    filters.corrupted = {
      search: !item.isCorrupted ? 'not-corrupted' : (forAdornedJewel || corruptImplicit) ? 'corrupted' : 'any',
      ...(item.isTwiceCorrupted ? { twice: true as const } : {})
    }
  }

  if (forAdornedJewel) {
    filters.rarity = {
      value: 'magic',
      disabled: false
    }
  } else if (!opts.exact && !item.isFractured && item.rarity === ItemRarity.Magic && hasRarityChip(item)) {
    // woke: magic gear is priced against magic gear. Rares with the same two
    // mods ask far more, and magic bases sell for crafting in both games.
    // The rarity chip steps on to Rare and Any. Base searches (exact: Base
    // item, unidentified) and fractured bases keep Any: there the rarity
    // doesn't set the price.
    filters.rarity = {
      value: 'magic',
      disabled: false
    }
  } else if (
    opts.exact &&
    item.rarity === ItemRarity.Magic &&
    !CONSUMABLE_CRAFTABLE_ITEM.has(item.category!) &&
    !MAGIC_ONLY_OR_UNIQUE_ITEM.has(item.category!)
  ) {
    filters.rarity = {
      value: 'magic',
      disabled: true
    }
  } else if (item.rarity === ItemRarity.Normal && hasRarityChip(item) && !KEEP_ANY_WHITE.has(item.category!)) {
    // woke (Guy's pick B, 2026-12-21): a white base is priced against white
    // bases. Crafted rares and junk magic copies of the same base would bury
    // it (a white ilvl 86 Helical Ring: 2 div rares first, the white at 22 div).
    // The rarity chip steps on to Magic, Rare and Any.
    filters.rarity = {
      value: 'normal',
      disabled: false
    }
  } else if (item.info.craftable && (
    item.rarity === ItemRarity.Normal ||
    item.rarity === ItemRarity.Magic ||
    item.rarity === ItemRarity.Rare
  )) {
    filters.rarity = {
      value: 'nonunique',
      disabled: false
    }
  }

  // woke: PoE 2's copy of an unidentified unique names only its base, which
  // rares share: the search keeps to uniques.
  if (!filters.rarity && item.rarity === ItemRarity.Unique && item.isUnidentified && isPoe2Data()) {
    filters.rarity = { value: 'unique', disabled: false }
  }

  // woke: gear and rolled items always get the rarity chip (Any / Normal / Magic / Rare).
  if (!filters.rarity && hasRarityChip(item)) {
    filters.rarity = { value: 'nonunique', disabled: false }
  }

  if (item.isMirrored) {
    filters.mirrored = { disabled: false, hidden: false }
  } else if (
    item.info.craftable && !item.isCorrupted
  ) {
    filters.mirrored = { disabled: true, hidden: true }
  }

  if (item.isSplit) {
    filters.split = { disabled: false, hidden: false }
  } else if (
    (!PERMANENT_SC.includes(opts.league) || opts.exact) &&
    item.info.craftable && !item.isCorrupted && !item.isMirrored &&
    !item.isSynthesised && !item.isFractured && !item.influences.length
  ) {
    filters.split = { disabled: true, hidden: true }
  }

  if (!item.isFractured &&
    (item.info.craftable && !item.isCorrupted && !item.isMirrored)
  ) {
    filters.fractured = { value: false }
  } else if (item.isFractured && !item.newMods.some(mod => mod.info.type === ModifierType.Fractured)) {
    // woke: a PoE 2 copy can say "Fractured Item" with no mod marked: no row can
    // search the fractured mod, so the search asks for a fractured item instead.
    filters.fractured = { value: true }
  }

  if (item.isFoil) {
    filters.foil = { disabled: false }
  }

  if (item.influences.length && item.influences.length <= 2) {
    filters.influences = item.influences.map(influence => ({
      value: influence,
      disabled: !opts.exact
    }))
  }

  // woke (Guy, 2026-12-22): a rare's level requirement, to find what a levelling
  // character can wear. Off at first; a unique's is the same on every copy, and
  // a gem, chart, viscera, charm or relic isn't bought by what it needs.
  if (item.requiredLevel && item.rarity !== ItemRarity.Unique && !NO_REQ_LEVEL.has(item.category!)) {
    filters.requiredLevel = { value: item.requiredLevel, disabled: true }
  }

  if (item.itemLevel) {
    if (
      item.rarity !== ItemRarity.Unique &&
      item.category !== ItemCategory.Map &&
      item.category !== ItemCategory.Jewel && /* https://pathofexile.gamepedia.com/Jewel#Affixes */
      item.category !== ItemCategory.HeistBlueprint &&
      item.category !== ItemCategory.HeistContract &&
      item.category !== ItemCategory.Chart &&
      item.category !== ItemCategory.MemoryLine &&
      item.category !== ItemCategory.SanctumRelic &&
      item.category !== ItemCategory.Charm &&
      item.category !== ItemCategory.Idol &&
      item.info.refName !== 'Expedition Logbook'
    ) {
      if (item.category === ItemCategory.ClusterJewel) {
        filters.itemLevel = {
          value: floorToBracket(item.itemLevel, [1, 50, 68, 75, 84]),
          max: ceilToBracket(item.itemLevel, [100, 74, 67, 49]),
          disabled: !opts.exact
        }
      } else {
        // TODO limit level by item type
        filters.itemLevel = {
          value: Math.min(item.itemLevel, 86),
          disabled: (!opts.exact || item.category === ItemCategory.Flask || item.category === ItemCategory.Tincture)
        }
      }
    }

    if (item.rarity === ItemRarity.Unique) {
      if (item.isUnidentified && item.info.refName === "Watcher's Eye") {
        filters.itemLevel = {
          value: item.itemLevel,
          disabled: false
        }
      }

      if (item.itemLevel >= 75 && [
        'Agnerod', 'Agnerod East', 'Agnerod North', 'Agnerod South', 'Agnerod West'
      ].includes(item.info.refName)) {
        // https://pathofexile.gamepedia.com/The_Vinktar_Square
        const normalizedLvl =
          item.itemLevel >= 82 ? 82
            : item.itemLevel >= 80 ? 80
              : item.itemLevel >= 78 ? 78
                : 75

        filters.itemLevel = {
          value: normalizedLvl,
          disabled: false
        }
      }
    }
  }

  if (item.isUnidentified) {
    filters.unidentified = {
      value: true,
      disabled: (item.rarity !== ItemRarity.Unique)
    }
  } else if (item.unidUnticked) {
    // woke: a rolled unique by name with its chip unticked (rolled-unique-swap.ts).
    filters.unidentified = { value: true, disabled: true }
  }

  if (item.isVeiled) {
    filters.veiled = {
      statRefs: item.statsByType
        .filter(calc => calc.type === ModifierType.Veiled)
        .map(calc => calc.stat.ref),
      disabled: false
    }

    if (item.rarity !== ItemRarity.Unique) {
      if (filters.itemLevel) {
        filters.itemLevel.disabled = false
      }
    }
  }

  if (item.rarity === ItemRarity.Unique) {
    filters.foulborn = {
      value: Boolean(item.isFoulborn)
    }

    filters.vestigial = {
      value: Boolean(item.isVestigial)
    }
  }

  if (
    item.category === ItemCategory.HeistContract ||
    item.category === ItemCategory.HeistBlueprint ||
    item.category === ItemCategory.Chart
  ) {
    if (item.rarity !== ItemRarity.Unique) {
      filters.areaLevel = {
        value: item.areaLevel!,
        disabled: false
      }
    }
  }

  return filters
}

function createGemFilters (
  item: ParsedItem,
  filters: ItemFilters,
  opts: CreateOptions
) {
  if (!item.info.gem!.transfigured) {
    filters.searchExact = {
      baseType: item.info.name,
      baseTypeTrade: t(opts, item.info)
    }
  } else {
    const normalGem = ITEM_BY_REF('GEM', item.info.gem!.normalVariant!)![0]
    filters.searchExact = {
      baseType: item.info.name,
      baseTypeTrade: t(opts, normalGem),
      discriminatorTrade: item.info.tradeDisc!
    }
  }

  if (item.vaalGem) {
    filters.searchExact.sub = {
      baseType: item.vaalGem.name,
      baseTypeTrade: t(opts, item.vaalGem),
      discriminatorTrade: item.info.tradeDisc,
      disabled: false
    }
  }

  filters.corrupted = {
    search: item.isCorrupted ? 'any' : 'not-corrupted',
    ...(item.isTwiceCorrupted ? { twice: true as const } : {})
  }

  if (!item.imbuedGem && item.isCorrupted && item.gemLevel! >= 20) {
    filters.imbuedGem = {
      disabled: true
    }
  }

  // A PoE 2 lineage support has no Level line.
  if (item.gemLevel != null) {
    filters.gemLevel = {
      value: item.gemLevel,
      disabled: (item.gemLevel < item.info.gem!.maxLevel)
    }
  }

  if (!item.quality) {
    // Empower, Enlighten and Enhance take no quality, Awakened ones included.
    if (!SPECIAL_SUPPORT_GEM.includes(item.info.refName.replace(/^Awakened /, ''))) {
      filters.quality = suggestedQuality(0)
    }
  } else {
    filters.quality = {
      value: item.quality,
      disabled: (item.info.gem!.maxLevel === 1) ? false
        : (item.info.gem!.maxLevel === 20 && !item.info.gem!.transfigured)
            ? (item.quality < 16)
            : (item.quality < 20)
    }
  }

  return filters
}

const TAKES_QUALITY = new Set<ItemCategory>([
  ...WEAPON,
  ...ARMOUR,
  // Quivers are left out: like rings, their quality is catalyst quality, searched on the mod.
  ItemCategory.Flask,
  ItemCategory.Tincture,
  ItemCategory.Map
])

function takesQuality (item: ParsedItem): boolean {
  // PoE 2's charms take quality too (PoE 1's Azmeri charms don't).
  return TAKES_QUALITY.has(item.category!) || (item.category === ItemCategory.Charm && isPoe2Data())
}

// Off, and waiting at 20: the usual question is what a 20% copy is worth. More than 20 keeps its own value.
function suggestedQuality (quality: number) {
  return (quality >= 20)
    ? { value: quality, disabled: true }
    : { value: 20, disabled: true, suggested: true }
}

function t (opts: CreateOptions, info: BaseType) {
  return (opts.useEn) ? info.refName : info.name
}

export function floorToBracket (value: number, brackets: readonly number[]) {
  let prev = brackets[0]
  for (const num of brackets) {
    if (num > value) {
      return prev
    } else {
      prev = num
    }
  }
  return prev
}

function ceilToBracket (value: number, brackets: readonly number[]) {
  let prev = brackets[0]
  for (const num of brackets) {
    if (num < value) {
      return prev
    } else {
      prev = num
    }
  }
  return prev
}

// woke: items that get the rarity chip (Any / Normal / Magic / Rare, RarityChip.vue):
// gear and jewels, and the other rolled items the trade site sorts by rarity:
// maps, waystones, PoE 2 tablets, flasks, charms, relics (Guy, 22 Dec: "I can't
// search a normal tablet"). Flasks, charms, relics and tinctures are never rare,
// so their chip has no Rare step (rarityStepsFor in rarity-chip.ts).
const RARITY_CHIP_ITEM = new Set<string>([
  ...ARMOUR,
  ...WEAPON,
  ...JEWELLERY,
  ...HEIST_EQUIPMENT,
  ...MAGIC_ONLY_OR_UNIQUE_ITEM,
  ItemCategory.Quiver,
  ItemCategory.Jewel,
  ItemCategory.AbyssJewel,
  ItemCategory.ClusterJewel,
  ItemCategory.Map,
  ItemCategory.Chart,
  ItemCategory.Idol,
  ItemCategory.HeistContract,
  ItemCategory.HeistBlueprint,
  // PoE 2's data names tablets' class its own way (create-stat-filters.ts POE2_TABLET).
  'TowerAugment'
])
// A Voidstone carries no rolled mods to search by.
RARITY_CHIP_ITEM.delete(ItemCategory.Voidstone)

// White maps, waystones, charts, heist contracts and flask-like items still open
// on Any: they sell in bulk or by base with no regard to rarity, so a white-only
// search would be thin. The chip steps to Normal when wanted. White tablets do
// open on Normal (Guy, 22 Dec), as white gear does.
const KEEP_ANY_WHITE = new Set<string>([
  ItemCategory.Map,
  ItemCategory.Chart,
  ItemCategory.HeistContract,
  ItemCategory.HeistBlueprint,
  ...MAGIC_ONLY_OR_UNIQUE_ITEM
])

export function hasRarityChip (item: ParsedItem): boolean {
  return item.category != null && RARITY_CHIP_ITEM.has(item.category) && (
    item.rarity === ItemRarity.Normal ||
    item.rarity === ItemRarity.Magic ||
    item.rarity === ItemRarity.Rare
  )
}
