import { ItemInfluence, ItemCategory } from '@/parser'
import { tagHeader, type TradeCallTag } from '@/web/woke/trade-allowance/type-label'
import type { VisceraSlot } from '@/parser/ParsedItem'
import { ItemFilters, StatFilter, FilterOrGroup, INTERNAL_TRADE_IDS, InternalTradeId, FilterTag, AddedMod } from '../filters/interfaces'
import { addedGroupsOf, modsInGroup, isWeighted, weightOf, groupRange } from '../filters/added-groups'
import { setProperty as propSet } from 'dot-prop'
import { DateTime } from 'luxon'
import { Host } from '@/web/background/IPC'
import { TradeResponse, Account, getTradeEndpoint, adjustRateLimits, RATE_LIMIT_RULES, preventQueueCreation, throwIfRateLimited, throwIfRestricted, isOwnAccount } from './common'
import { stat, STAT_BY_REF_V2, pseudoStatByRef, isPoe2Data } from '@/assets/data'
import { emptyModCount } from '../filters/row-label'
import { decodeFamilyFromSource as decodeMercenarySupports, SearchMode as MercSearchMode } from '../filters/pseudo/mercenary'
import { RateLimiter } from './RateLimiter'
import { kindToQuery } from '../filters/pseudo/map-kind'
import { ModifierType } from '@/parser/modifiers'
import { Cache } from './Cache'
import { listingTipItem, ListingItem } from '@/web/woke/price-insight/listing-tip'
import type { PobItem } from '@/web/woke/pob-builds/widget'
import { forActiveGame, tradeApiPath } from './poe2-trade'
import { poe2ListingSeen, poe2PriceRows } from '../filters/poe2-hooks'
import { pickerRequest } from '../filters/pickers/pickers'

export const CATEGORY_TO_TRADE_ID = new Map([
  [ItemCategory.Map, 'map'],
  [ItemCategory.AbyssJewel, 'jewel.abyss'],
  [ItemCategory.Amulet, 'accessory.amulet'],
  [ItemCategory.Belt, 'accessory.belt'],
  [ItemCategory.BodyArmour, 'armour.chest'],
  [ItemCategory.Boots, 'armour.boots'],
  [ItemCategory.Bow, 'weapon.bow'],
  [ItemCategory.Claw, 'weapon.claw'],
  [ItemCategory.Dagger, 'weapon.dagger'],
  [ItemCategory.FishingRod, 'weapon.rod'],
  [ItemCategory.Flask, 'flask'],
  [ItemCategory.Gloves, 'armour.gloves'],
  [ItemCategory.Helmet, 'armour.helmet'],
  [ItemCategory.Jewel, 'jewel'],
  [ItemCategory.OneHandedAxe, 'weapon.oneaxe'],
  [ItemCategory.OneHandedMace, 'weapon.onemace'],
  [ItemCategory.OneHandedSword, 'weapon.onesword'],
  [ItemCategory.Quiver, 'armour.quiver'],
  [ItemCategory.Ring, 'accessory.ring'],
  [ItemCategory.RuneDagger, 'weapon.runedagger'],
  [ItemCategory.Sceptre, 'weapon.sceptre'],
  [ItemCategory.Shield, 'armour.shield'],
  [ItemCategory.Staff, 'weapon.staff'],
  [ItemCategory.TwoHandedAxe, 'weapon.twoaxe'],
  [ItemCategory.TwoHandedMace, 'weapon.twomace'],
  [ItemCategory.TwoHandedSword, 'weapon.twosword'],
  [ItemCategory.Wand, 'weapon.wand'],
  [ItemCategory.Warstaff, 'weapon.warstaff'],
  [ItemCategory.ClusterJewel, 'jewel.cluster'],
  [ItemCategory.HeistBlueprint, 'heistmission.blueprint'],
  [ItemCategory.HeistContract, 'heistmission.contract'],
  [ItemCategory.HeistTool, 'heistequipment.heisttool'],
  [ItemCategory.HeistBrooch, 'heistequipment.heistreward'],
  [ItemCategory.HeistGear, 'heistequipment.heistweapon'],
  [ItemCategory.HeistCloak, 'heistequipment.heistutility'],
  [ItemCategory.Trinket, 'accessory.trinket'],
  [ItemCategory.SanctumRelic, 'sanctum.relic'],
  [ItemCategory.Tincture, 'tincture'],
  [ItemCategory.Charm, 'azmeri.charm'],
  [ItemCategory.Idol, 'idol'],
  [ItemCategory.Graft, 'graft'],
  [ItemCategory.Chart, 'chart'],
  [ItemCategory.Viscera, 'viscera'],
  // PoE 2's own classes (no PoE 1 item has them).
  [ItemCategory.Crossbow, 'weapon.crossbow'],
  [ItemCategory.Spear, 'weapon.spear'],
  [ItemCategory.Flail, 'weapon.flail'],
  [ItemCategory.Talisman, 'weapon.talisman'],
  [ItemCategory.Trap, 'weapon.trap'],
  [ItemCategory.Focus, 'armour.focus'],
  [ItemCategory.Buckler, 'armour.buckler']
])

// The trade site splits Viscera by the Wickerman slot the item text names.
export const VISCERA_SLOT_TRADE_ID: Record<VisceraSlot, string> = {
  'Head': 'viscera.head',
  'Torso': 'viscera.body',
  'Upper Limb': 'viscera.arm',
  'Lower Limb': 'viscera.leg'
}

const TOTAL_MODS_TEXT = {
  CRAFTED_MODIFIERS: [
    stat('# Crafted Modifiers'),
    stat('# Crafted Prefix Modifiers'),
    stat('# Crafted Suffix Modifiers')
  ],
  EMPTY_MODIFIERS: [
    stat('# Empty Modifiers'),
    stat('# Empty Prefix Modifiers'),
    stat('# Empty Suffix Modifiers')
  ],
  TOTAL_MODIFIERS: [
    stat('# Modifiers'),
    stat('# Prefix Modifiers'),
    stat('# Suffix Modifiers')
  ]
}

const INFLUENCE_PSEUDO_TEXT = {
  [ItemInfluence.Shaper]: stat('Has Shaper Influence'),
  [ItemInfluence.Crusader]: stat('Has Crusader Influence'),
  [ItemInfluence.Hunter]: stat('Has Hunter Influence'),
  [ItemInfluence.Elder]: stat('Has Elder Influence'),
  [ItemInfluence.Redeemer]: stat('Has Redeemer Influence'),
  [ItemInfluence.Warlord]: stat('Has Warlord Influence')
}

interface FilterBoolean { option?: 'true' | 'false' }
interface FilterRange { min?: number, max?: number }

export interface TradeRequest {
  query: {
    status: { option: 'online' | 'securable' | 'available' | 'any' }
    name?: string | { discriminator: string, option: string }
    type?: string | { discriminator: string, option: string }
    stats: Array<{
      type: 'and' | 'if' | 'count' | 'not' | 'mercenary' | 'weight' | 'weight2'
      value?: FilterRange
      filters: Array<{
        id: string
        value?: {
          min?: number
          max?: number
          option?: number | string
          weight?: number
        }
        disabled?: boolean
      }>
      disabled?: boolean
    }>
    filters: {
      type_filters?: {
        filters: {
          rarity?: {
            option?: 'nonunique' | 'uniquefoil'
          }
          category?: {
            option?: string
          }
        }
      }
      socket_filters?: {
        filters: {
          links?: FilterRange
          sockets?: {
            r?: number
            g?: number
            b?: number
            w?: number
          }
        }
      }
      req_filters?: {
        filters: {
          lvl?: FilterRange
        }
      }
      misc_filters?: {
        filters: {
          ilvl?: FilterRange
          quality?: FilterRange
          gem_level?: FilterRange
          corrupted?: FilterBoolean
          fractured_item?: FilterBoolean
          gem_imbued?: FilterBoolean
          mirrored?: FilterBoolean
          split?: FilterBoolean
          identified?: FilterBoolean
          stack_size?: FilterRange
          memory_level?: FilterRange
          stored_experience?: FilterRange
          foulborn_item?: FilterBoolean
          vestigial?: FilterBoolean
        }
      }
      armour_filters?: {
        filters: {
          ar?: FilterRange
          es?: FilterRange
          ev?: FilterRange
          ward?: FilterRange
          block?: FilterRange
          base_defence_percentile?: FilterRange
        }
      }
      weapon_filters?: {
        filters: {
          dps?: FilterRange
          pdps?: FilterRange
          edps?: FilterRange
          crit?: FilterRange
          aps?: FilterRange
        }
      }
      map_filters?: {
        filters: {
          map_tier?: FilterRange
          map_iiq?: FilterRange
          map_bonus?: FilterRange
          map_iir?: FilterRange
          map_packsize?: FilterRange
          map_blighted?: FilterBoolean
          map_uberblighted?: FilterBoolean
          area_level?: FilterRange
          map_completion_reward?: { option?: 'any' | string }
          chart_sulphur?: FilterRange
        }
      }
      heist_filters?: {
        filters: {
          heist_wings?: FilterRange
          heist_objective_value?: { option?: 'priceless' }
          heist_agility?: FilterRange
          heist_brute_force?: FilterRange
          heist_counter_thaumaturgy?: FilterRange
          heist_deception?: FilterRange
          heist_demolition?: FilterRange
          heist_engineering?: FilterRange
          heist_lockpicking?: FilterRange
          heist_perception?: FilterRange
          heist_trap_disarmament?: FilterRange
        }
      }
      sentinel_filters?: {
        filters: {
          sentinel_durability?: FilterRange
        }
      }
      trade_filters?: {
        filters: {
          collapse?: FilterBoolean
          indexed?: { option?: string }
          price?: FilterRange | { option?: string }
        }
      }
    }
  }
  sort: {
    price: 'asc'
  }
}

type TradeStatGroup = TradeRequest['query']['stats'][number]

export interface SearchResult {
  id: string
  result: string[]
  total: number
  inexact?: boolean
}

interface FetchResult {
  id: string
  item: ListingItem & {
    ilvl?: number
    stackSize?: number
    corrupted?: boolean
    // Set on twice-corrupted listings (seen in a 3.30 fetch), absent otherwise.
    doubleCorrupted?: boolean
    icon?: string
    identified?: boolean
    // properties[].type: 78 Corpse Level (Filled Coffin), 30 Spawns a Level %0
    // Monster when Harvested, 6 Quality, 5 Level
    note?: string
  }
  listing: {
    indexed: string
    price?: {
      amount: number
      currency: string
      type: '~price'
    }
    fee?: number
    // woke: instant buyout listings in a signed-in fetch; see woke/hideout-travel
    hideout_token?: string
    // woke: the stash tab it sits in and where (Net worth's Listed shows it)
    stash?: { name?: string, x?: number, y?: number }
    account: Account
    // woke: the trade site's ready-made whisper (a middle-click copies it)
    whisper?: string
  }
}

// PoE 2 gems list the corruption part of their level as its own nameless
// property: { name: '', values: [['+1 Level from Corruption', 1]] }.
export function corruptLevelOf (props?: Array<{ values: unknown[][] }>): number | undefined {
  for (const prop of props ?? []) {
    const m = /^\+(\d+) Levels? from Corruption$/.exec(String(prop.values?.[0]?.[0] ?? ''))
    if (m) return Number(m[1])
  }
  return undefined
}

export interface PricingResult {
  id: string
  itemLevel?: string
  stackSize?: number
  corrupted?: boolean
  twiceCorrupted?: boolean
  quality?: string
  level?: string
  // PoE 2: levels the gem got from corruption ("+1 Level from Corruption"),
  // already counted in level. The trade site has no filter for it.
  corruptLevel?: number
  relativeDate: string
  // woke: raw ISO time, used by the improved price view to spot stale listings
  indexedAt?: string
  // woke: the listed item for the hover tooltip, or null when it has no mods
  tipItem: PobItem | null
  // woke: the listing as sent, for the columns of ticked stats
  listedItem?: ListingItem
  priceAmount: number
  priceCurrency: string
  isMine: boolean
  hasNote: boolean
  // woke: the stash tab it's in, when the trade site says (x, y from the top left)
  stash?: { name: string, x?: number, y?: number }
  hasFee: boolean
  // woke: travel pass for an instant buyout listing (signed-in fetches only)
  hideoutToken?: string
  accountName: string
  accountStatus: 'offline' | 'online' | 'afk'
  ign: string
  // woke: the trade site's whisper for this listing, when it sent one
  whisper?: string
}

export function createTradeRequest (filters: ItemFilters, stats: FilterOrGroup[]) {
  const body: TradeRequest = {
    query: {
      status: {
        option: filters.trade.offline
          ? 'any'
          : (filters.trade.merchantOnly ? 'securable' : 'available')
      },
      stats: [
        { type: 'and', filters: [] }
      ],
      filters: {}
    },
    sort: {
      price: 'asc'
    }
  }
  const { query } = body

  if (filters.trade.currency) {
    propSet(query.filters, 'trade_filters.filters.price.option', filters.trade.currency)
  }

  if (
    filters.trade.collapseListings === 'api' &&
    (filters.trade.offline || !filters.trade.merchantOnly || filters.trade.collapseMerchant)
  ) {
    propSet(query.filters, 'trade_filters.filters.collapse.option', String(true))
  }

  if (filters.trade.listed) {
    propSet(query.filters, 'trade_filters.filters.indexed.option', filters.trade.listed)
  }

  let activeSearch = (filters.searchRelaxed && !filters.searchRelaxed.disabled)
    ? filters.searchRelaxed
    : filters.searchExact
  if (activeSearch.sub && !activeSearch.sub.disabled) {
    activeSearch = activeSearch.sub
  }

  if (activeSearch.nameTrade) {
    query.name = nameToQuery(activeSearch.nameTrade, activeSearch.discriminatorTrade)
  } else if (activeSearch.name) {
    query.name = nameToQuery(activeSearch.name, activeSearch.discriminatorTrade)
  }

  if (activeSearch.baseTypeTrade) {
    query.type = nameToQuery(activeSearch.baseTypeTrade, activeSearch.discriminatorTrade)
  } else if (activeSearch.baseType) {
    query.type = nameToQuery(activeSearch.baseType, activeSearch.discriminatorTrade)
  }

  if (filters.foil && !filters.foil.disabled) {
    propSet(query.filters, 'type_filters.filters.rarity.option', 'uniquefoil')
  } else if (filters.rarity) {
    propSet(query.filters, 'type_filters.filters.rarity.option', (filters.rarity.disabled) ? 'nonunique' : filters.rarity.value)
  }

  if (activeSearch.category) {
    // woke: PoE 2's own classes (crossbows, spears...) are in CATEGORY_TO_TRADE_ID too.
    const id = activeSearch.categoryTrade ?? CATEGORY_TO_TRADE_ID.get(activeSearch.category)
    if (id) {
      propSet(query.filters, 'type_filters.filters.category.option', id)
    } else {
      throw new Error(`Invalid category: ${activeSearch.category}`)
    }
  }

  if (filters.corrupted && filters.corrupted.search !== 'any') {
    propSet(query.filters, 'misc_filters.filters.corrupted.option', String(filters.corrupted.search === 'corrupted'))
  }
  if (filters.fractured) {
    propSet(query.filters, 'misc_filters.filters.fractured_item.option', String(filters.fractured.value))
  }
  if (filters.imbuedGem?.disabled) {
    propSet(query.filters, 'misc_filters.filters.gem_imbued.option', String(false))
  }
  if (filters.split?.disabled) {
    propSet(query.filters, 'misc_filters.filters.split.option', String(false))
  }
  if (filters.foulborn?.value === false) {
    propSet(query.filters, 'misc_filters.filters.foulborn_item.option', String(false))
  } else if (filters.foulborn?.only) {
    propSet(query.filters, 'misc_filters.filters.foulborn_item.option', String(true))
  }
  if (filters.vestigial?.value === false) {
    propSet(query.filters, 'misc_filters.filters.vestigial.option', String(false))
  }
  if (filters.mirrored?.disabled) {
    propSet(query.filters, 'misc_filters.filters.mirrored.option', String(false))
  }

  if (filters.gemLevel && !filters.gemLevel.disabled) {
    propSet(query.filters, 'misc_filters.filters.gem_level.min', filters.gemLevel.value)
  }

  if (filters.notCatalysed && !filters.notCatalysed.disabled) {
    propSet(query.filters, 'misc_filters.filters.quality.max', 0)
  }
  if (filters.quality && !filters.quality.disabled) {
    propSet(query.filters, 'misc_filters.filters.quality.min', filters.quality.value)
  }

  if (filters.requiredLevel && !filters.requiredLevel.disabled) {
    propSet(query.filters, 'req_filters.filters.lvl.max', filters.requiredLevel.value)
  }

  if (filters.itemLevel && !filters.itemLevel.disabled) {
    propSet(query.filters, 'misc_filters.filters.ilvl.min', filters.itemLevel.value)
    if (filters.itemLevel.max) {
      propSet(query.filters, 'misc_filters.filters.ilvl.max', filters.itemLevel.max)
    }
  }

  if (filters.stackSize && !filters.stackSize.disabled) {
    propSet(query.filters, 'misc_filters.filters.stack_size.min', filters.stackSize.value)
  }

  if (filters.linkedSockets && !filters.linkedSockets.disabled) {
    propSet(query.filters, 'socket_filters.filters.links.min', filters.linkedSockets.value)
    // woke: a cap (the unique premiums' 5-link chip: 6-links are 5-linked too).
    if (filters.linkedSockets.max) propSet(query.filters, 'socket_filters.filters.links.max', filters.linkedSockets.max)
  }

  if (filters.whiteSockets && !filters.whiteSockets.disabled) {
    propSet(query.filters, 'socket_filters.filters.sockets.w', filters.whiteSockets.value)
  }

  // woke: the trade site reads each colour as "at least this many".
  if (filters.socketColours) {
    for (const c of ['r', 'g', 'b', 'w'] as const) {
      const tile = filters.socketColours[c]
      if (!tile.disabled && tile.value > 0) propSet(query.filters, `socket_filters.filters.sockets.${c}`, tile.value)
    }
  }

  if (filters.mapTier && !filters.mapTier.disabled) {
    propSet(query.filters, 'map_filters.filters.map_tier.min', filters.mapTier.value)
    propSet(query.filters, 'map_filters.filters.map_tier.max', filters.mapTier.value)
  }

  if (filters.mapBlighted) {
    if (filters.mapBlighted.value === 'Blighted') {
      propSet(query.filters, 'map_filters.filters.map_blighted.option', String(true))
    } else if (filters.mapBlighted.value === 'Blight-ravaged') {
      propSet(query.filters, 'map_filters.filters.map_uberblighted.option', String(true))
    } else if (filters.mapBlighted.value === false) {
      propSet(query.filters, 'map_filters.filters.map_blighted.option', String(false))
      propSet(query.filters, 'map_filters.filters.map_uberblighted.option', String(false))
    }
  }

  if (filters.mapCompletionReward && !filters.mapCompletionReward.disabled) {
    propSet(query.filters, 'map_filters.filters.map_completion_reward.option', filters.mapCompletionReward.nameTrade)
  }

  if (filters.unidentified && !filters.unidentified.disabled) {
    propSet(query.filters, 'misc_filters.filters.identified.option', String(false))
  }

  if (filters.areaLevel && !filters.areaLevel.disabled) {
    propSet(query.filters, 'map_filters.filters.area_level.min', filters.areaLevel.value)
    if (filters.areaLevel.max) {
      propSet(query.filters, 'map_filters.filters.area_level.max', filters.areaLevel.max)
    }
  }

  if (filters.sentinelCharge && !filters.sentinelCharge.disabled) {
    propSet(query.filters, 'sentinel_filters.filters.sentinel_durability.min', filters.sentinelCharge.value)
  }

  for (const stat of stats) {
    if (stat.group || !stat.tradeId[0].startsWith('item.')) continue

    // woke: PoE 2's open-affix search: at least one empty prefix, suffix or
    // affix (no bench crafts to count).
    // The count is the row's min (1 unless the player raised it), its max a cap.
    const emptyCount = emptyModCount(stat.roll)
    const emptyMax = typeof stat.roll?.max === 'number' && stat.roll.max >= emptyCount ? stat.roll.max : undefined
    if (stat.tradeId[0] === 'item.has_empty_modifier' && isPoe2Data()) {
      const id = pseudoStatByRef(TOTAL_MODS_TEXT.EMPTY_MODIFIERS[stat.option!.value])?.trade.ids[ModifierType.Pseudo]?.[0]
      if (id) {
        query.stats.push({
          type: 'and',
          disabled: stat.disabled,
          filters: [{ id, value: { min: emptyCount, max: emptyMax }, disabled: stat.disabled }]
        })
      }
    }
    // woke: PoE 1's one-slot search below matches copies with exactly one open
    // slot: right for an item with one open on that side, not for one with more.
    const openOnItem = stat.roll?.default.max ?? 1
    const atLeast = emptyCount > 1 || emptyMax != null || openOnItem > 1
    // woke: PoE 1, at least N: that many empty, or one fewer and a crafted mod
    // to take off (a bench craft fills one slot, multimod aside).
    if (stat.tradeId[0] === 'item.has_empty_modifier' && !isPoe2Data() && atLeast) {
      const empty = pseudoStatByRef(TOTAL_MODS_TEXT.EMPTY_MODIFIERS[stat.option!.value])!.trade.ids[ModifierType.Pseudo][0]
      const crafted = pseudoStatByRef(TOTAL_MODS_TEXT.CRAFTED_MODIFIERS[stat.option!.value])!.trade.ids[ModifierType.Pseudo][0]
      query.stats.push({
        type: 'count',
        value: { min: 1 },
        disabled: stat.disabled,
        filters: [
          { id: empty, value: { min: emptyCount }, disabled: stat.disabled },
          { id: crafted, value: { min: 1 }, disabled: stat.disabled }
        ]
      })
      // At least one: the count group above says it all.
      if (emptyCount > 1 || emptyMax != null) {
        query.stats.push({
          type: 'and',
          disabled: stat.disabled,
          filters: [{ id: empty, value: { min: emptyCount - 1 || undefined, max: emptyMax }, disabled: stat.disabled }]
        })
      }
    }
    // woke: PoE 1's open-affix search for one slot (crafted and total mod counts).
    if (stat.tradeId[0] === 'item.has_empty_modifier' && !isPoe2Data() && !atLeast) {
      const TARGET_ID = {
        CRAFTED_MODIFIERS: pseudoStatByRef(TOTAL_MODS_TEXT.CRAFTED_MODIFIERS[stat.option!.value])!.trade.ids[ModifierType.Pseudo][0],
        EMPTY_MODIFIERS: pseudoStatByRef(TOTAL_MODS_TEXT.EMPTY_MODIFIERS[stat.option!.value])!.trade.ids[ModifierType.Pseudo][0],
        TOTAL_MODIFIERS: pseudoStatByRef(TOTAL_MODS_TEXT.TOTAL_MODIFIERS[0])!.trade.ids[ModifierType.Pseudo][0]
      }

      query.stats.push({
        type: 'count',
        value: { min: 1, max: 1 },
        disabled: stat.disabled,
        filters: [
          { id: TARGET_ID.EMPTY_MODIFIERS, value: { min: 1, max: 1 }, disabled: stat.disabled },
          { id: TARGET_ID.CRAFTED_MODIFIERS, value: { min: 1, max: undefined }, disabled: stat.disabled }
        ]
      })

      query.stats.push({
        type: 'count',
        value: { min: 1, max: 1 },
        disabled: stat.disabled,
        filters: [
          { id: TARGET_ID.EMPTY_MODIFIERS, value: { min: 1, max: 1 }, disabled: stat.disabled },
          { id: TARGET_ID.TOTAL_MODIFIERS, value: { min: 6, max: undefined }, disabled: stat.disabled }
        ]
      })
    }

    if (stat.disabled) continue

    const input = stat.roll!
    switch (stat.tradeId[0] as InternalTradeId) {
      case 'item.base_percentile':
        propSet(query.filters, 'armour_filters.filters.base_defence_percentile.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'armour_filters.filters.base_defence_percentile.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.memory_strands':
        propSet(query.filters, 'misc_filters.filters.memory_level.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'misc_filters.filters.memory_level.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.stored_experience':
        // woke: the row reads in millions, the trade site wants the experience
        propSet(query.filters, 'misc_filters.filters.stored_experience.min', typeof input.min === 'number' ? Math.floor(input.min * 1e6) : undefined)
        propSet(query.filters, 'misc_filters.filters.stored_experience.max', typeof input.max === 'number' ? Math.ceil(input.max * 1e6) : undefined)
        break
      case 'item.armour':
        propSet(query.filters, 'armour_filters.filters.ar.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'armour_filters.filters.ar.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.evasion_rating':
        propSet(query.filters, 'armour_filters.filters.ev.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'armour_filters.filters.ev.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.energy_shield':
        propSet(query.filters, 'armour_filters.filters.es.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'armour_filters.filters.es.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.ward':
        propSet(query.filters, 'armour_filters.filters.ward.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'armour_filters.filters.ward.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.block':
        propSet(query.filters, 'armour_filters.filters.block.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'armour_filters.filters.block.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.total_dps':
        propSet(query.filters, 'weapon_filters.filters.dps.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'weapon_filters.filters.dps.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.physical_dps':
        propSet(query.filters, 'weapon_filters.filters.pdps.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'weapon_filters.filters.pdps.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.elemental_dps':
        propSet(query.filters, 'weapon_filters.filters.edps.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'weapon_filters.filters.edps.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.crit':
        propSet(query.filters, 'weapon_filters.filters.crit.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'weapon_filters.filters.crit.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.aps':
        propSet(query.filters, 'weapon_filters.filters.aps.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'weapon_filters.filters.aps.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.map_item_quantity':
        propSet(query.filters, 'map_filters.filters.map_iiq.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'map_filters.filters.map_iiq.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.map_atlas_drops':
        propSet(query.filters, 'map_filters.filters.map_bonus.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'map_filters.filters.map_bonus.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.map_item_rarity':
        propSet(query.filters, 'map_filters.filters.map_iir.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'map_filters.filters.map_iir.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.map_pack_size':
        propSet(query.filters, 'map_filters.filters.map_packsize.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'map_filters.filters.map_packsize.max', typeof input.max === 'number' ? input.max : undefined)
        break
      // woke: PoE 2 waystones (poe2-trade.ts keeps map_filters as they are).
      case 'item.map_drop_chance':
        propSet(query.filters, 'map_filters.filters.map_bonus.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'map_filters.filters.map_bonus.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.map_magic_monsters':
        propSet(query.filters, 'map_filters.filters.map_magic_monsters.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'map_filters.filters.map_magic_monsters.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.map_rare_monsters':
        propSet(query.filters, 'map_filters.filters.map_rare_monsters.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'map_filters.filters.map_rare_monsters.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.map_revives':
        propSet(query.filters, 'map_filters.filters.map_revives.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'map_filters.filters.map_revives.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.heist_job_agility':
        propSet(query.filters, 'heist_filters.filters.heist_agility.min', typeof input.min === 'number' ? input.min : 1)
        propSet(query.filters, 'heist_filters.filters.heist_agility.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.heist_job_bruteforce':
        propSet(query.filters, 'heist_filters.filters.heist_brute_force.min', typeof input.min === 'number' ? input.min : 1)
        propSet(query.filters, 'heist_filters.filters.heist_brute_force.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.heist_job_counterthaumaturgy':
        propSet(query.filters, 'heist_filters.filters.heist_counter_thaumaturgy.min', typeof input.min === 'number' ? input.min : 1)
        propSet(query.filters, 'heist_filters.filters.heist_counter_thaumaturgy.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.heist_job_deception':
        propSet(query.filters, 'heist_filters.filters.heist_deception.min', typeof input.min === 'number' ? input.min : 1)
        propSet(query.filters, 'heist_filters.filters.heist_deception.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.heist_job_demolition':
        propSet(query.filters, 'heist_filters.filters.heist_demolition.min', typeof input.min === 'number' ? input.min : 1)
        propSet(query.filters, 'heist_filters.filters.heist_demolition.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.heist_job_engineering':
        propSet(query.filters, 'heist_filters.filters.heist_engineering.min', typeof input.min === 'number' ? input.min : 1)
        propSet(query.filters, 'heist_filters.filters.heist_engineering.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.heist_job_lockpicking':
        propSet(query.filters, 'heist_filters.filters.heist_lockpicking.min', typeof input.min === 'number' ? input.min : 1)
        propSet(query.filters, 'heist_filters.filters.heist_lockpicking.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.heist_job_perception':
        propSet(query.filters, 'heist_filters.filters.heist_perception.min', typeof input.min === 'number' ? input.min : 1)
        propSet(query.filters, 'heist_filters.filters.heist_perception.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.heist_job_trapdisarmament':
        propSet(query.filters, 'heist_filters.filters.heist_trap_disarmament.min', typeof input.min === 'number' ? input.min : 1)
        propSet(query.filters, 'heist_filters.filters.heist_trap_disarmament.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.heist_target_priceless':
        propSet(query.filters, 'heist_filters.filters.heist_objective_value.option', 'priceless')
        break
      case 'item.heist_wings_revealed':
        propSet(query.filters, 'heist_filters.filters.heist_wings.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'heist_filters.filters.heist_wings.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.heist_wings_total':
        propSet(query.filters, 'heist_filters.filters.heist_max_wings.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'heist_filters.filters.heist_max_wings.max', typeof input.max === 'number' ? input.max : undefined)
        break
      case 'item.chart_sulphur':
        propSet(query.filters, 'map_filters.filters.chart_sulphur.min', typeof input.min === 'number' ? input.min : undefined)
        propSet(query.filters, 'map_filters.filters.chart_sulphur.max', typeof input.max === 'number' ? input.max : undefined)
        break
    }
  }

  // woke: PoE 2's own rows and chips (filters/poe2/rows.ts).
  poe2PriceRows()?.request(query, filters, stats)
  // woke: an item picker's picks (filters/pickers/pickers.ts), both games.
  pickerRequest(query, filters)

  stats = stats.map(stat => {
    if (!stat.group && stat.tag === FilterTag.MercenaryPrimary) {
      return { ...stat, disabled: false }
    }
    return stat
  })

  type NoUiStatFilter = Pick<StatFilter, 'not' | 'mapKind' | 'disabled' | keyof BareStatFilter>
  const realStats: NoUiStatFilter[] = stats.filter((stat): stat is StatFilter =>
    !stat.group &&
    // woke: a map number this map hasn't got goes in only once added (pseudo/maps.ts), not as clutter.
    !(stat.mapExtra && stat.disabled) &&
    !INTERNAL_TRADE_IDS.includes(stat.tradeId[0]))
  if (filters.veiled) {
    for (const statRef of filters.veiled.statRefs) {
      const statOrGroup = STAT_BY_REF_V2(statRef)!
      const dbStats = ('stats' in statOrGroup) ? statOrGroup.stats : [statOrGroup]
      realStats.push({
        disabled: filters.veiled.disabled,
        tradeId: dbStats
          .filter(dbStat => ModifierType.Veiled in dbStat.trade.ids)
          .map(dbStat => dbStat.trade.ids[ModifierType.Veiled][0])
      })
    }
  }

  if (filters.influences) {
    for (const influence of filters.influences) {
      realStats.push({
        disabled: influence.disabled,
        tradeId: pseudoStatByRef(INFLUENCE_PSEUDO_TEXT[influence.value])!.trade.ids[ModifierType.Pseudo]
      })
    }
  }

  const qAnd = query.stats[0]
  const qNot: TradeStatGroup = {
    type: 'not',
    filters: []
  }

  for (const group of stats) {
    if (group.group === 'not') {
      query.stats.push({
        type: 'not',
        disabled: group.meta.disabled,
        filters: group.stats.flatMap(stat => everyTradeIdToQuery(stat))
      })
    } else if (group.group === 'one') {
      query.stats.push({
        type: 'count',
        value: { min: 1 },
        disabled: group.meta.disabled || group.stats.every(stat => stat.disabled),
        filters: group.stats.flatMap(stat => everyTradeIdToQuery(stat))
      })
    } else if (group.group === 'mercenary') {
      const { meta: skill, stats } = group

      if (skill.tag === FilterTag.MercenaryPrimary) {
        appendAndFilter({ ...skill, disabled: false }, qAnd, query.stats)
      } else if (!skill.disabled) {
        appendAndFilter(skill, qAnd, query.stats)
      }

      const socketedSupports = stats.filter(stat => !stat.not && !INTERNAL_TRADE_IDS.includes(stat.tradeId[0]))
      const enabledOptionalGems = socketedSupports.filter(stat => !stat.disabled && stat.option!.value === MercSearchMode.Optional)
      const enabledRequiredGems = socketedSupports.filter(stat => !stat.disabled && stat.option!.value === MercSearchMode.Required)

      const localNotMode = stats.some(stat => stat.tradeId[0] === 'item.mercenary_6link')
      const localNotStats = (localNotMode) ? stats.filter(stat => stat.not && !stat.disabled) : []

      for (const stat of stats) {
        if (skill.disabled || enabledRequiredGems.length === 5) break

        if (stat.not) {
          if (localNotMode) continue

          // add only when enabled, so we don't clutter web UI when players
          // want to open in a browser and check the filters applied
          if (!stat.disabled) {
            qNot.filters.push(...everyTradeIdToQuery(stat))
          }
        } else if (stat.tradeId[0] === 'item.mercenary_6link') {
          const forceEnabled = (stat.disabled && localNotStats.length > 0)
          if (stat.disabled && !forceEnabled) continue

          const possibleSupports = stat.sources
            .map(source => decodeMercenarySupports(source))
            .filter(family => !localNotStats.some(notStat =>
              notStat.statRef === family[0].mercenary!.canonical ||
              notStat.statRef === family[0].ref
            ))
          let tier3Count = (typeof stat.roll?.min === 'number') ? Math.min(Math.max(stat.roll.min, 0), 5) : 0

          const maxTierEnabledCount =
            enabledRequiredGems.filter(stat => stat.mercenary!.maxTier).length +
            ((enabledOptionalGems.length >= 2)
              ? enabledOptionalGems.filter(stat => stat.mercenary!.maxTier).length - 1 : 0)
          if (forceEnabled || maxTierEnabledCount >= tier3Count) {
            tier3Count = 0
          }

          if (tier3Count < 5) {
            // 6-Link group
            query.stats.push({
              type: 'mercenary',
              disabled: false,
              ...weightedGroupToQuery({
                allOf: [skill.tradeId],
                someOf: {
                  min: 5,
                  ids: possibleSupports.map(family => {
                    if (family.length >= 3) {
                      const minTier = (family[0].mercenary!.syntheticFamily) ? 3 : 2
                      family = family.filter(stat => stat.mercenary!.tier! >= minTier)
                    }
                    return family.flatMap(stat => stat.trade.ids[ModifierType.Pseudo])
                  })
                }
              })
            })
          }

          if (tier3Count > 0) {
            // Tier-3 Gems group
            query.stats.push({
              type: 'mercenary',
              disabled: false,
              ...weightedGroupToQuery({
                allOf: [skill.tradeId],
                someOf: {
                  min: tier3Count,
                  ids: possibleSupports.map(family => {
                    // we simply count any last gem in the family as Tier 3,
                    // users can override this with "Not" filter, e.g. to remove "Knockback (Tier: 1)"
                    return family[family.length - 1].trade.ids[ModifierType.Pseudo]
                  })
                }
              })
            })
          }
        }
      }

      if (enabledOptionalGems.length >= 2) {
        // Mixed N-1 & AND group
        query.stats.push({
          type: 'mercenary',
          disabled: false,
          ...weightedGroupToQuery({
            allOf: [
              skill.tradeId,
              ...enabledRequiredGems.map(stat => stat.tradeId)
            ],
            someOf: {
              min: enabledOptionalGems.length - 1,
              ids: enabledOptionalGems.map(stat => stat.tradeId)
            }
          })
        })
      } else {
        // AND group. Not using `weightedGroupToQuery` for better trade site experience
        query.stats.push({
          type: 'mercenary',
          value: (!skill.disabled && enabledRequiredGems.length)
            ? { min: 1 + enabledRequiredGems.length }
            : undefined,
          // for a Skill without any checked Support Gems we use a simple AND filter
          disabled: skill.disabled || !enabledRequiredGems.length,
          filters: [
            ...everyTradeIdToQuery(skill),
            ...socketedSupports.flatMap(stat => everyTradeIdToQuery({
              ...stat,
              option: undefined,
              disabled: (stat.option!.value === MercSearchMode.Optional) ? true : stat.disabled
            }))
          ]
        })
      }
    }
  }

  for (const stat of realStats) {
    if (stat.mapKind) {
      // woke: the map's kind (pseudo/map-kind.ts). An option stat with no option matches
      // nothing, so each influence goes in by its option (1 Shaper, 2 Elder; checked live 2026-11-24).
      const q = kindToQuery(stat as StatFilter)
      qAnd.filters.push(...q.and)
      qNot.filters.push(...q.not)
      if (q.count) query.stats.push({ type: 'count', value: { min: 1 }, filters: q.count })
    } else if (stat.not) {
      qNot.filters.push(...everyTradeIdToQuery(stat))
    } else {
      appendAndFilter(stat, qAnd, query.stats)
    }
  }

  // woke: mods the item doesn't have, added from the search line under the stats,
  // in the trade site's stat groups (filters/added-groups.ts).
  for (const group of addedGroupsOf(filters)) {
    const mods = modsInGroup(filters, group)
    if (!mods.length) continue
    if (group.type === 'and') {
      for (const mod of mods) appendAndFilter(addedModToFilter(mod), qAnd, query.stats)
    } else if (group.type === 'not') {
      for (const mod of mods) qNot.filters.push(...everyTradeIdToQuery(addedModToFilter(mod)))
    } else {
      const weighted = isWeighted(group.type)
      query.stats.push({
        type: group.type,
        value: groupRange(group),
        disabled: mods.every(mod => mod.disabled),
        filters: mods.flatMap(mod => everyTradeIdToQuery(addedModToFilter(mod)).map(q => weighted
          // A stat the site stores the other way round counts against the sum, so its weight flips too.
          ? { ...q, value: { ...q.value, weight: weightOf(mod) * (mod.tradeInvert ? -1 : 1) } }
          : q))
      })
    }
  }

  // woke: a farming template's Not mods this map hasn't got ("Exclude my bad mods").
  for (const mod of filters.templateNot ?? []) {
    qNot.filters.push(...mod.tradeId.map(id => ({ id, disabled: false })))
  }

  if (qNot.filters.length) {
    query.stats.push(qNot)
  }

  return body
}

const cache = new Cache()

export function clearTradeCache () {
  cache.clear()
}

// woke: when the last trade search went out (Net worth's quiet listings
// refresh stays out of a price check's way).
let lastSearchAt = 0
export function lastTradeSearchAt (): number { return lastSearchAt }

// woke: `fresh` skips the cache (Net worth's Faustus read: your listings change).
// asIs: the body is already in this game's own layout (the Claude link's searches).
// tag: which tool asks, for the trade allowance card (woke/trade-allowance).
export async function requestTradeResultList (body: TradeRequest, leagueId: string, fresh = false, asIs = false, tag?: TradeCallTag): Promise<SearchResult> {
  let data = fresh ? undefined : cache.get<SearchResult>([body, leagueId])

  if (!data) {
    lastSearchAt = Date.now()
    preventQueueCreation([
      { count: 1, limiters: RATE_LIMIT_RULES.SEARCH },
      { count: 1, limiters: RATE_LIMIT_RULES.FETCH }
    ])

    await RateLimiter.waitMulti(RATE_LIMIT_RULES.SEARCH)
    // A penalty can start while this request waits for its slot.
    throwIfRestricted(RATE_LIMIT_RULES.SEARCH)

    // woke: PoE 2's site at /trade2, with its own filter layout (poe2-trade.ts).
    const response = await Host.proxy(`${getTradeEndpoint()}${tradeApiPath('search', leagueId)}`, {
      method: 'POST',
      headers: {
        'Accept': 'application/json',
        'Content-Type': 'application/json',
        ...tagHeader(tag)
      },
      body: JSON.stringify(asIs ? body : forActiveGame(body))
    })
    adjustRateLimits(RATE_LIMIT_RULES.SEARCH, response.headers)
    throwIfRateLimited(RATE_LIMIT_RULES.SEARCH, response)

    const _data = await response.json() as TradeResponse<SearchResult>
    if (_data.error) {
      throw new Error(_data.error.message)
    } else {
      data = _data
    }

    cache.set<SearchResult>([body, leagueId], data, Cache.deriveTtl(...RATE_LIMIT_RULES.SEARCH, ...RATE_LIMIT_RULES.FETCH))
  }

  return data
}

export async function requestResults (
  queryId: string,
  resultIds: string[],
  opts: { accountName: string, fresh?: boolean, tag?: TradeCallTag }
): Promise<PricingResult[]> {
  let data = opts.fresh ? undefined : cache.get<FetchResult[]>(resultIds)

  if (!data) {
    throwIfRestricted(RATE_LIMIT_RULES.FETCH)
    await RateLimiter.waitMulti(RATE_LIMIT_RULES.FETCH)
    // A penalty can start while this request waits for its slot.
    throwIfRestricted(RATE_LIMIT_RULES.FETCH)

    const response = await Host.proxy(`${getTradeEndpoint()}${tradeApiPath('fetch')}/${resultIds.join(',')}?query=${queryId}`, { headers: tagHeader(opts.tag) })
    adjustRateLimits(RATE_LIMIT_RULES.FETCH, response.headers)
    throwIfRateLimited(RATE_LIMIT_RULES.FETCH, response)

    const _data = await response.json() as TradeResponse<{ result: Array<FetchResult | null> }>
    if (_data.error) {
      throw new Error(_data.error.message)
    } else {
      data = _data.result.filter(res => res != null)
    }

    cache.set<FetchResult[]>(resultIds, data, Cache.deriveTtl(...RATE_LIMIT_RULES.SEARCH, ...RATE_LIMIT_RULES.FETCH))
  }

  // PoE 2: a picture for an item the data has none for yet (ui/poe2/listed-art.ts).
  const seen = poe2ListingSeen()
  if (seen) for (const result of data) seen(result.item)

  return data.map<PricingResult>(result => {
    return {
      id: result.id,
      itemLevel: result.item.properties?.find(prop => prop.type === 78)?.values[0][0] ?? String(result.item.ilvl),
      stackSize: result.item.stackSize,
      corrupted: result.item.corrupted,
      twiceCorrupted: result.item.doubleCorrupted === true,
      quality: result.item.properties?.find(prop => prop.type === 6)?.values[0][0],
      level: result.item.properties?.find(prop => prop.type === 5)?.values[0][0],
      corruptLevel: corruptLevelOf(result.item.properties),
      relativeDate: DateTime.fromISO(result.listing.indexed).toRelative({ style: 'short' }) ?? '',
      indexedAt: result.listing.indexed,
      tipItem: listingTipItem(result.item),
      listedItem: result.item,
      priceAmount: result.listing.price?.amount ?? 0,
      priceCurrency: result.listing.price?.currency ?? 'no price',
      hasNote: result.item.note != null,
      hasFee: result.listing.fee != null,
      ...(result.listing.stash?.name ? { stash: { name: result.listing.stash.name, x: result.listing.stash.x, y: result.listing.stash.y } } : {}),
      hideoutToken: result.listing.fee != null ? result.listing.hideout_token : undefined,
      isMine: isOwnAccount(result.listing.account.name, opts.accountName),
      ign: result.listing.account.lastCharacterName,
      whisper: result.listing.whisper,
      accountName: result.listing.account.name,
      accountStatus: (result.listing.fee != null)
        ? 'online'
        : result.listing.account.online
          ? (result.listing.account.online.status === 'afk' ? 'afk' : 'online')
          : 'offline'
    }
  })
}

function getMinMax (roll: StatFilter['roll'], divisor: number) {
  if (!roll) {
    return { min: undefined, max: undefined }
  }

  const sign = roll.tradeInvert ? -1 : 1
  const a = typeof roll.min === 'number' ? roll.min * sign / divisor : undefined
  const b = typeof roll.max === 'number' ? roll.max * sign / divisor : undefined

  return !roll.tradeInvert ? { min: a, max: b } : { min: b, max: a }
}

interface WeightedGroup {
  someOf?: { min: number, ids: Array<StatFilter['tradeId']> }
  allOf?: Array<StatFilter['tradeId']>
}

function weightedGroupToQuery (group: WeightedGroup): Pick<TradeStatGroup, 'value' | 'filters'> {
  const someOf = group.someOf ?? { min: 0, ids: [] }
  const allOf = group.allOf ?? []

  // max possible surplus from `someOf` ids
  const surplus = Math.max(0, someOf.ids.length - someOf.min)
  // the weight for all `allOf` conditions must overpower the `someOf` surplus
  const weight = surplus + 1

  const totalMin = someOf.min + allOf.length * weight
  const flatIds: string[] = []

  for (const familyIds of allOf) {
    for (const id of familyIds) {
      for (let i = 0; i < weight; i++) {
        flatIds.push(id)
      }
    }
  }
  flatIds.push(...someOf.ids.flatMap(familyIds => familyIds))

  return {
    value: { min: totalMin },
    filters: flatIds.map(id => ({ id }))
  }
}

type BareStatFilter = Pick<StatFilter, 'roll' | 'option' | 'disabled' | 'tradeId'>

// woke: an added mod as a stat filter: its min and max are in the stat's own sense.
function addedModToFilter (mod: AddedMod): BareStatFilter {
  return {
    tradeId: mod.tradeId,
    disabled: mod.disabled,
    roll: {
      value: 0,
      min: mod.min,
      max: mod.max,
      default: { min: 0, max: 0 },
      tradeInvert: mod.tradeInvert,
      dp: false,
      isNegated: false
    }
  }
}

function appendAndFilter (
  stat: BareStatFilter,
  defaultAndGroup: TradeStatGroup,
  allGroups: TradeStatGroup[]
): void {
  if (stat.tradeId.length === 1) {
    defaultAndGroup.filters.push(tradeIdToQuery(stat.tradeId[0], stat))
  } else {
    allGroups.push({
      type: 'count',
      value: { min: 1 },
      disabled: stat.disabled,
      filters: everyTradeIdToQuery(stat)
    })
  }
}

function everyTradeIdToQuery (stat: BareStatFilter) {
  return stat.tradeId.map(id => tradeIdToQuery(id, stat))
}

function tradeIdToQuery (id: string, stat: BareStatFilter) {
  let roll = stat.roll

  // {div_by_N}: the stat counts N times in the filter's number (woke: cluster all-res).
  const divBy = /^\{div_by_(\d+)\}/.exec(id)
  const divMinMax = divBy ? Number(divBy[1]) : 1
  if (id.startsWith('{empty}') ||
    (id.startsWith('{empty_if_100}') && roll?.value === 100)
  ) {
    roll = undefined
  }
  if (id.startsWith('{')) {
    id = id.slice(id.indexOf('}') + 1)
  }

  return {
    id,
    value: {
      ...getMinMax(roll, divMinMax),
      option: stat.option != null
        ? stat.option.value
        : undefined
    },
    disabled: stat.disabled
  }
}

function nameToQuery (name: string, discriminator?: string) {
  if (!discriminator) {
    return name
  } else {
    return {
      discriminator: discriminator,
      option: name
    }
  }
}
