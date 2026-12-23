// What the price check asks about the item itself: its name or kind, and the
// chips under it (rarity, links, quality, corrupted...).
import { ITEM_BY_REF, isPoe2Data, type BaseType } from '@/assets/data'
import { ItemCategory, ItemRarity, type ParsedItem, type SocketColours } from '@/parser'
import { getPropQuality } from '@/parser/calc-q20'
import { ARMOUR, CONSUMABLE_CRAFTABLE_ITEM, HEIST_EQUIPMENT, JEWELLERY, MAGIC_ONLY_OR_UNIQUE_ITEM, WEAPON } from '@/parser/meta'
import { ModifierMechanic, ModifierType } from '@/parser/modifiers'
import { isCorpse } from '@/web/woke/shared/corpses'
import { PERMANENT_SC } from '../../background/Leagues'
import { tradeTag } from '../trade/common'
import { CATEGORY_TO_TRADE_ID, VISCERA_SLOT_TRADE_ID } from '../trade/trade-ids'
import type { FilterNumeric, ItemFilters } from './interfaces'

export interface CreateOptions {
  league: string
  merchantOnly: boolean
  currency: string | null
  collapseListings: 'app' | 'api'
  activateStockFilter: boolean
  /** Priced as what it is (a base, a map), not by its rolls. */
  exact: boolean
  /** Ask by the English names, whatever the item's language. */
  useEn: boolean
}

type Search = ItemFilters['searchExact']
type Chips = Partial<Omit<ItemFilters, 'searchExact' | 'trade'>>
type Kinds = ReadonlySet<ItemCategory | undefined>

/** Without the empty ones: the unique premiums go through the chips by key. */
const compact = <T extends object>(chips: T) =>
  Object.fromEntries(Object.entries(chips).filter(([, chip]) => chip !== undefined)) as T

export function createFilters (item: ParsedItem, opts: CreateOptions): ItemFilters {
  const chips = item.category === ItemCategory.Gem ? gemChips(item)
    : isGoods(item) ? goodsChips(item, opts)
      : gearChips(item, opts)
  return { ...searchOf(item, opts), trade: tradeOf(item, opts), ...compact(chips) }
}

function tradeOf ({ info, category, rarity }: ParsedItem, opts: CreateOptions): ItemFilters['trade'] {
  // Sold by the piece: asked for in chaos or divines, one listing for each seller.
  const isPiece = rarity !== ItemRarity.Unique && (!info.craftable || CONSUMABLE_CRAFTABLE_ITEM.has(category!))
  // Divination Cards, and some items at the start of a league, are on the
  // Currency Exchange but not in the Bulk section of the site yet.
  const isExchangeOnly = info.exchangeable && !info.tradeTag
  return {
    offline: false,
    onlineInLeague: false,
    merchantOnly: opts.merchantOnly && !isExchangeOnly,
    listed: null,
    currency: isPiece ? opts.currency || 'chaos_divine' : opts.currency,
    league: opts.league,
    collapseListings: opts.collapseListings,
    collapseMerchant: isPiece && info.refName !== 'Mercenary Warrant'
  }
}

// ---- the name or kind it's searched by ----

/** Searched by its base, or by its kind once the player steps on to that. */
const BASE_FIRST: Kinds = new Set([ItemCategory.ClusterJewel, ItemCategory.Idol, ItemCategory.Graft, ItemCategory.HeistBlueprint])
/** Searched by its kind: the base says little. */
const KIND_FIRST: Kinds = new Set([ItemCategory.SanctumRelic, ItemCategory.Charm, ItemCategory.HeistContract])

function searchOf (item: ParsedItem, opts: CreateOptions): Pick<ItemFilters, 'searchExact' | 'searchRelaxed'> {
  const { info, category, uniqueBase, mapArea } = item
  const inTrade = (base: BaseType) => opts.useEn ? base.refName : base.name
  const byBase: Search = { baseType: info.name, baseTypeTrade: inTrade(info) }
  // The area of an item that names one.
  const area = () => ({
    baseType: mapArea!.name,
    baseTypeTrade: mapArea!.tradeDisc!,
    discriminatorTrade: info.tradeDisc!,
    disabled: false
  })

  if (category === ItemCategory.Gem) return { searchExact: gemSearch(item, byBase, inTrade) }
  if (isGoods(item)) {
    return { searchExact: info.refName === 'Scrying Orb' ? { ...byBase, sub: mapArea && area() } : byBase }
  }

  const isMap = category === ItemCategory.Map
  if (isMap && info.area?.blighted) {
    const map = ITEM_BY_REF('ITEM', 'Map')![0]
    // A white Tier 16's copy names no area: any blighted map of its tier.
    return { searchExact: { baseType: info.name, baseTypeTrade: inTrade(map), discriminatorTrade: 'map', sub: mapArea && area() } }
  }
  if (!isMap) {
    // Any area of its kind, with this one as a chip.
    if (category === ItemCategory.Chart) {
      return { searchExact: byBase, searchRelaxed: { category, disabled: false, sub: area() } }
    }
    if (isLogbook(item)) return { searchExact: byBase }
  }

  const searchExact: Search = item.rarity === ItemRarity.Unique && uniqueBase
    ? { name: info.name, nameTrade: inTrade(info), baseTypeTrade: inTrade(uniqueBase) }
    : byBase
  if (isMap) {
    if (info.refName === 'Map' || uniqueBase?.refName === 'Map') searchExact.discriminatorTrade = 'map'
    return { searchExact }
  }
  if (searchExact !== byBase || !category || !CATEGORY_TO_TRADE_ID.has(category)) return { searchExact }

  return {
    searchExact,
    searchRelaxed: compact({
      category,
      // A fractured item is priced as a base (Guy, 2026-11-16): the fractured
      // mod only means something on that base, so base type starts ticked.
      disabled: BASE_FIRST.has(category) || (!KIND_FIRST.has(category) && (opts.exact || item.isFractured === true)),
      categoryTrade: category === ItemCategory.Viscera && item.visceraSlot ? VISCERA_SLOT_TRADE_ID[item.visceraSlot] : undefined
    })
  }
}

function gemSearch ({ info, vaalGem }: ParsedItem, byBase: Search, inTrade: (base: BaseType) => string): Search {
  const { transfigured, normalVariant } = info.gem!
  return {
    ...byBase,
    // The trade site has a transfigured gem as a variant of the plain one.
    ...(transfigured
      ? { baseTypeTrade: inTrade(ITEM_BY_REF('GEM', normalVariant!)![0]), discriminatorTrade: info.tradeDisc! }
      : {}),
    ...(vaalGem
      ? { sub: { baseType: vaalGem.name, baseTypeTrade: inTrade(vaalGem), discriminatorTrade: info.tradeDisc, disabled: false } }
      : {})
  }
}

// ---- goods: beasts, currency, cards and the like ----

const GOODS: Kinds = new Set([
  ItemCategory.CapturedBeast, ItemCategory.Invitation, ItemCategory.MetamorphSample,
  ItemCategory.DivinationCard, ItemCategory.Currency
])
// A Chronicle has no category in the data.
const GOODS_BY_NAME = ['Scrying Orb', 'Charged Compass', 'Chronicle of Atzoatl']

const isGoods = ({ category, info }: ParsedItem) => GOODS.has(category) || GOODS_BY_NAME.includes(info.refName)

/** Where a Chronicle's rooms or a Logbook's areas get better. */
const CHRONICLE_LEVELS = [1, 68, 73, 75, 78, 80, 84]
const LOGBOOK_LEVELS = [1, 68, 73, 78, 81, 83]
const TOP_TOME_LEVEL = 83

function goodsChips (item: ParsedItem, opts: CreateOptions): Chips {
  const { category, info: { refName } } = item
  if (category === ItemCategory.CapturedBeast) return {}
  const stackSize = stackOf(item, opts)
  if (category === ItemCategory.Invitation || refName === 'Scrying Orb') return { stackSize }
  if (category === ItemCategory.MetamorphSample) return { stackSize, itemLevel: { value: item.itemLevel!, disabled: false } }

  const level = item.areaLevel!
  switch (refName) {
    case 'Chronicle of Atzoatl':
      return { stackSize, areaLevel: { value: floorToBracket(level, CHRONICLE_LEVELS), disabled: false } }
    case 'Mirrored Tablet':
      return { stackSize, areaLevel: { value: level, disabled: false } }
    case 'Forbidden Tome':
      // Below the top, one of the same level: a better one costs more.
      return { stackSize, areaLevel: { value: level, ...(level < TOP_TOME_LEVEL ? { max: level } : {}), disabled: false } }
  }
  return {
    stackSize,
    // Incubators, Wombgifts. A corpse's item level doesn't change its price
    // (Guy, 2026-11-26): the chip starts off.
    itemLevel: item.itemLevel ? { value: item.itemLevel, disabled: isCorpse(refName) } : undefined
  }
}

function stackOf (item: ParsedItem, opts: CreateOptions): FilterNumeric | undefined {
  const { stackSize, info } = item
  if (!stackSize && !tradeTag(item) && !info.exchangeable) return undefined
  const value = stackSize?.value || 1
  return { value, disabled: value <= 1 || !opts.activateStockFilter }
}

// ---- gems ----

export const SPECIAL_SUPPORT_GEM = ['Empower Support', 'Enlighten Support', 'Enhance Support']

function gemChips (item: ParsedItem): Chips {
  const { info: { refName, gem }, gemLevel, quality, isCorrupted } = item
  const { maxLevel, transfigured } = gem!

  // From this quality up it's part of the price.
  const goodQuality = maxLevel === 1 ? 0 : maxLevel === 20 && !transfigured ? 16 : 20
  // Empower, Enlighten and Enhance take no quality, Awakened ones included.
  const takesNone = SPECIAL_SUPPORT_GEM.includes(refName.replace(/^Awakened /, ''))
  return {
    corrupted: { search: isCorrupted ? 'any' : 'not-corrupted', ...twiceOf(item) },
    imbuedGem: isCorrupted && !item.imbuedGem && gemLevel! >= 20 ? { disabled: true } : undefined,
    // A PoE 2 lineage support has no Level line.
    gemLevel: gemLevel != null ? { value: gemLevel, disabled: gemLevel < maxLevel } : undefined,
    quality: quality ? { value: quality, disabled: quality < goodQuality }
      : takesNone ? undefined : suggestedQuality(0)
  }
}

// ---- gear, maps and what else rolls ----

/** Not bought by the level it needs. */
const NO_REQUIRED_LEVEL: Kinds = new Set([
  ItemCategory.Gem, ItemCategory.Chart, ItemCategory.Viscera, ItemCategory.Charm, ItemCategory.SanctumRelic
])

function gearChips (item: ParsedItem, opts: CreateOptions): Chips {
  const { category, rarity, info, sockets } = item
  const isUnique = rarity === ItemRarity.Unique
  // Can still be crafted on.
  const isOpen = info.craftable && !item.isCorrupted
  const isClean = isOpen && !item.isMirrored

  const itemLevel = itemLevelOf(item, opts)
  // A veiled mod's level is the item's.
  if (item.isVeiled && !isUnique && itemLevel) itemLevel.disabled = false

  return {
    stackSize: stackOf(item, opts),
    ...(category === ItemCategory.Map ? mapChips(item, opts) : {}),
    areaLevel: areaLevelOf(item),
    sentinelCharge: item.sentinelCharge != null ? { value: item.sentinelCharge, disabled: false } : undefined,

    // Jewellery without catalyst quality: a chip to find only uncatalysed
    // copies. Off by default (Guy's pick).
    notCatalysed: JEWELLERY.has(category!) && !item.quality ? { disabled: true } : undefined,
    quality: qualityOf(item, opts),
    ...socketChips(sockets, item),

    corrupted: corruptedOf(item),
    rarity: rarityOf(item, opts),
    mirrored: item.isMirrored ? { disabled: false, hidden: false } : isOpen ? { disabled: true, hidden: true } : undefined,
    split: item.isSplit ? { disabled: false, hidden: false }
      : isClean && canSplit(item) && (opts.exact || !PERMANENT_SC.includes(opts.league)) ? { disabled: true, hidden: true }
        : undefined,
    fractured: fracturedOf(item, Boolean(isClean)),
    foil: item.isFoil ? { disabled: false } : undefined,
    influences: item.influences.length === 1 || item.influences.length === 2
      ? item.influences.map(value => ({ value, disabled: !opts.exact }))
      : undefined,

    // To find what a levelling character can wear (Guy, 2026-12-22). Off at
    // first, and a unique's is the same on every copy.
    requiredLevel: item.requiredLevel && !isUnique && !NO_REQUIRED_LEVEL.has(category)
      ? { value: item.requiredLevel, disabled: true }
      : undefined,
    itemLevel,
    // With its chip off: a rolled unique found by name (rolled-unique-swap.ts).
    unidentified: item.isUnidentified ? { value: true, disabled: !isUnique }
      : item.unidUnticked ? { value: true, disabled: true }
        : undefined,
    veiled: item.isVeiled
      ? { statRefs: item.statsByType.filter(calc => calc.type === ModifierType.Veiled).map(calc => calc.stat.ref), disabled: false }
      : undefined,
    foulborn: isUnique ? { value: Boolean(item.isFoulborn) } : undefined,
    vestigial: isUnique ? { value: Boolean(item.isVestigial) } : undefined
  }
}

function mapChips ({ info, mapCompletionReward: reward, mapTier }: ParsedItem, { useEn }: CreateOptions): Chips {
  const blighted = { 'Map': false, 'Blighted Map': 'Blighted', 'Blight-ravaged Map': 'Blight-ravaged' } as const
  return {
    mapBlighted: info.refName in blighted ? { value: blighted[info.refName as keyof typeof blighted] } : undefined,
    mapCompletionReward: reward && { name: reward.name, nameTrade: useEn ? reward.refName : reward.name },
    mapTier: mapTier ? { value: mapTier, disabled: false } : undefined
  }
}

// A PoE 2 0.5 Logbook has no area level; it trades by name in bulk.
const isLogbook = ({ info, areaLevel }: ParsedItem) => info.refName === 'Expedition Logbook' && areaLevel != null

const HAS_AREA_LEVEL: Kinds = new Set([ItemCategory.HeistContract, ItemCategory.HeistBlueprint, ItemCategory.Chart])

function areaLevelOf (item: ParsedItem): FilterNumeric | undefined {
  if (HAS_AREA_LEVEL.has(item.category) && item.rarity !== ItemRarity.Unique) return { value: item.areaLevel!, disabled: false }
  if (isLogbook(item)) return { value: floorToBracket(item.areaLevel!, LOGBOOK_LEVELS), disabled: false }
}

// ---- quality ----

const TAKES_QUALITY: Kinds = new Set([
  ...WEAPON,
  ...ARMOUR,
  // Quivers are left out: like rings, their quality is catalyst quality, searched on the mod.
  ItemCategory.Flask,
  ItemCategory.Tincture,
  ItemCategory.Map
])

// PoE 2's charms take quality too (PoE 1's Azmeri charms don't).
const takesQuality = ({ category }: ParsedItem) =>
  TAKES_QUALITY.has(category) || (category === ItemCategory.Charm && isPoe2Data())

// Off, and waiting at 20: the usual question is what a 20% copy is worth. More than 20 keeps its own value.
const suggestedQuality = (quality: number): FilterNumeric => quality >= 20
  ? { value: quality, disabled: true }
  : { value: 20, disabled: true, suggested: true }

function qualityOf (item: ParsedItem, { exact }: CreateOptions): FilterNumeric | undefined {
  const { category, quality = 0 } = item
  if (JEWELLERY.has(category!)) {
    // PoE 2's catalysed jewellery. trade2 has no catalyst stats, only the item's
    // quality: an off chip to find copies with at least this much.
    return item.catalystKind && quality ? { value: quality, disabled: true } : undefined
  }
  // Gear that isn't priced as a base has its quality in its numbers.
  const isCounted = !exact && getPropQuality(item) !== 0 && category !== ItemCategory.Flask && category !== ItemCategory.Tincture
  if (quality >= 20 && !isCounted) return { value: quality, disabled: quality <= 20 }
  // Any item that takes quality gets the box, so you can ask for more than it has (a 27% Twilight Regalia).
  return takesQuality(item) && !item.mapCompletionReward ? suggestedQuality(quality) : undefined
}

// ---- sockets ----

// The unique line that locks an item's sockets (Skin of the Loyal / Lords).
const SOCKETS_LOCKED = 'Sockets cannot be modified'

// The gear that can have 5 or 6 links: body armour and two-handed weapons.
const FIVE_LINK_GEAR: Kinds = new Set([
  ItemCategory.BodyArmour, ItemCategory.Bow, ItemCategory.Staff, ItemCategory.Warstaff,
  ItemCategory.TwoHandedAxe, ItemCategory.TwoHandedMace, ItemCategory.TwoHandedSword
])

function socketChips (sockets: ParsedItem['sockets'], { category, statsByType, isCorrupted }: ParsedItem): Chips {
  if (!sockets) return {}
  const { layout, linked, colours } = sockets
  const chips: Chips = {}

  if (linked) {
    chips.linkedSockets = { value: linked, disabled: false }
  } else if (layout && FIVE_LINK_GEAR.has(category) && socketCount(layout) >= 2) {
    // Under 5 links the box shows the item's own links, off, so a 4-link can
    // ask for 6 (Guy's pick A, 22 Dec), on gear that can be 5+ linked only.
    chips.linkedSockets = { value: maxLinks(layout), disabled: true }
  }

  // Colours only where nothing can change them: on for "Sockets cannot be
  // modified" (Skin of the Loyal / Lords), offered off on corrupted 5L and 6L items.
  if (colours && colours.r + colours.g + colours.b > 0) {
    const isLocked = statsByType.some(calc => calc.stat.ref === SOCKETS_LOCKED)
    if (isLocked || (isCorrupted && (linked ?? 0) >= 5)) chips.socketColours = socketColourFilters(colours, isLocked)
  }
  return chips
}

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

// ---- what was done to it ----

const twiceOf = (item: ParsedItem) => item.isTwiceCorrupted ? { twice: true as const } : {}

/** Magic jewels are bought for The Adorned, which counts corrupted ones: a
 *  plain one is searched among plain ones, the buyer can corrupt it. */
const isForAdorned = ({ rarity, category }: ParsedItem) =>
  rarity === ItemRarity.Magic && (category === ItemCategory.Jewel || category === ItemCategory.AbyssJewel)

function corruptedOf (item: ParsedItem): ItemFilters['corrupted'] {
  if (item.isUnmodifiable || !(item.info.craftable || item.rarity === ItemRarity.Unique)) return undefined
  // A corruption implicit only comes from corrupting, so an item that has one
  // is priced against other corrupted items.
  const hasImplicit = item.newMods.some(mod => mod.info.mechanic === ModifierMechanic.Corruption)
  return {
    search: !item.isCorrupted ? 'not-corrupted' : hasImplicit || isForAdorned(item) ? 'corrupted' : 'any',
    ...twiceOf(item)
  }
}

const canSplit = (item: ParsedItem) => !item.isSynthesised && !item.isFractured && !item.influences.length

function fracturedOf ({ isFractured, newMods }: ParsedItem, isClean: boolean): ItemFilters['fractured'] {
  if (!isFractured) return isClean ? { value: false } : undefined
  // A PoE 2 copy can say "Fractured Item" with no mod marked: no row can search
  // the fractured mod, so the search asks for a fractured item instead.
  return newMods.some(mod => mod.info.type === ModifierType.Fractured) ? undefined : { value: true }
}

// ---- item level ----

/** Kinds whose item level doesn't matter to a buyer, or that ask for it as an area level. */
const NO_ITEM_LEVEL: Kinds = new Set([
  ItemCategory.Map, ItemCategory.Jewel, ItemCategory.HeistBlueprint, ItemCategory.HeistContract, ItemCategory.Chart,
  ItemCategory.MemoryLine, ItemCategory.SanctumRelic, ItemCategory.Charm, ItemCategory.Idol
])
/** No mod needs more. */
const TOP_ITEM_LEVEL = 86
/** Cluster jewels of one of these roll the same notables. */
const CLUSTER_LEVELS = [[84, 100], [75, 100], [68, 74], [50, 67], [1, 49]]

// The four Agnerod staves make The Vinktar Square, whose map gets better with
// their level: https://pathofexile.gamepedia.com/The_Vinktar_Square
const AGNEROD = ['Agnerod', 'Agnerod East', 'Agnerod North', 'Agnerod South', 'Agnerod West']
const VINKTAR_LEVELS = [75, 78, 80, 82]

function itemLevelOf ({ itemLevel: level, category, rarity, info, isUnidentified }: ParsedItem, { exact }: CreateOptions): FilterNumeric | undefined {
  if (!level) return undefined
  if (rarity === ItemRarity.Unique) {
    if (isUnidentified && info.refName === "Watcher's Eye") return { value: level, disabled: false }
    if (level >= VINKTAR_LEVELS[0] && AGNEROD.includes(info.refName)) {
      return { value: floorToBracket(level, VINKTAR_LEVELS), disabled: false }
    }
    return undefined
  }
  if (NO_ITEM_LEVEL.has(category) || info.refName === 'Expedition Logbook') return undefined
  if (category === ItemCategory.ClusterJewel) {
    const [value, max] = CLUSTER_LEVELS.find(([from]) => level >= from)!
    return { value, max, disabled: !exact }
  }
  const isUsedUp = category === ItemCategory.Flask || category === ItemCategory.Tincture
  return { value: Math.min(level, TOP_ITEM_LEVEL), disabled: !exact || isUsedUp }
}

/** The highest step the value reaches. */
export function floorToBracket (value: number, brackets: readonly number[]) {
  return brackets.filter(step => !(step > value)).at(-1) ?? brackets[0]
}

// ---- rarity ----

function rarityOf (item: ParsedItem, { exact }: CreateOptions): ItemFilters['rarity'] {
  const { rarity, category, info } = item
  const hasChip = hasRarityChip(item)

  if (rarity === ItemRarity.Magic) {
    if (isForAdorned(item)) return { value: 'magic', disabled: false }
    // Magic gear is priced against magic gear. Rares with the same two mods ask
    // far more, and magic bases sell for crafting in both games. The rarity chip
    // steps on to Rare and Any. Base searches (exact: Base item, unidentified)
    // and fractured bases keep Any: there the rarity doesn't set the price.
    if (!exact && !item.isFractured && hasChip) return { value: 'magic', disabled: false }
    if (exact && !CONSUMABLE_CRAFTABLE_ITEM.has(category!) && !MAGIC_ONLY_OR_UNIQUE_ITEM.has(category!)) {
      return { value: 'magic', disabled: true }
    }
  }
  // A white base is priced against white bases (Guy's pick B, 2026-12-21).
  // Crafted rares and junk magic copies of the same base would bury it (a white
  // ilvl 86 Helical Ring: 2 div rares first, the white at 22 div). The rarity
  // chip steps on to Magic, Rare and Any.
  if (rarity === ItemRarity.Normal && hasChip && !KEEP_ANY_WHITE.has(category!)) return { value: 'normal', disabled: false }

  // Gear and rolled items always get the rarity chip (Any / Normal / Magic / Rare).
  if (hasChip || (info.craftable && isPlainRarity(rarity))) return { value: 'nonunique', disabled: false }

  // PoE 2's copy of an unidentified unique names only its base, which rares
  // share: the search keeps to uniques.
  if (rarity === ItemRarity.Unique && item.isUnidentified && isPoe2Data()) return { value: 'unique', disabled: false }
}

const isPlainRarity = (rarity: ItemRarity | undefined) =>
  rarity === ItemRarity.Normal || rarity === ItemRarity.Magic || rarity === ItemRarity.Rare

// Items that get the rarity chip (Any / Normal / Magic / Rare, RarityChip.vue):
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
  // PoE 2's data names tablets' class its own way (affix-slots.ts POE2_TABLET).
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

export function hasRarityChip ({ category, rarity }: ParsedItem): boolean {
  return category != null && RARITY_CHIP_ITEM.has(category) && isPlainRarity(rarity)
}
