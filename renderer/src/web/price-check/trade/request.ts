// The search the price check sends to the trade site, made from its filters
// and stat rows. In the first game's layout: poe2-trade.ts turns it into the
// second one's on the way out.
import { ItemInfluence } from '@/parser/ParsedItem'
import { ModifierType } from '@/parser/modifiers'
import { isPoe2Data, pseudoStatByRef, stat, STAT_BY_REF_V2 } from '@/assets/data'
import { addedGroupsOf, groupRange, isWeighted, modsInGroup, weightOf } from '../filters/added-groups'
import { FilterTag, INTERNAL_TRADE_IDS } from '../filters/interfaces'
import type { AddedMod, FilterGroup, FilterOrGroup, InternalTradeId, ItemFilters, StatFilter } from '../filters/interfaces'
import { pickerRequest } from '../filters/pickers/pickers'
import { poe2PriceRows } from '../filters/poe2-hooks'
import { kindToQuery } from '../filters/pseudo/map-kind'
import { decodeFamilyFromSource, SearchMode } from '../filters/pseudo/mercenary'
import { emptyModCount } from '../filters/row-label'
import { CATEGORY_TO_TRADE_ID } from './trade-ids'

interface Range { min?: number, max?: number }
interface Choice<T extends string = 'true' | 'false'> { option?: T }
/** One of the trade site's boxes of filters: any of these keys, each with a `T`. */
interface Box<T> { filters: T }
type Ranges<Key extends string> = { [K in Key]?: Range }
type Choices<Key extends string> = { [K in Key]?: Choice }

/** A name, or one of several items that share it. */
type Named = string | { discriminator: string, option: string }

export interface TradeRequest {
  query: {
    status: { option: 'online' | 'securable' | 'available' | 'any' }
    name?: Named
    type?: Named
    stats: Array<{
      type: 'and' | 'if' | 'count' | 'not' | 'mercenary' | 'weight' | 'weight2'
      value?: Range
      filters: Array<{
        id: string
        value?: Range & { option?: number | string, weight?: number }
        disabled?: boolean
      }>
      disabled?: boolean
    }>
    filters: {
      type_filters?: Box<{ rarity?: Choice<'nonunique' | 'uniquefoil'>, category?: Choice<string> }>
      trade_filters?: Box<{ collapse?: Choice, indexed?: Choice<string>, price?: Range | Choice<string> }>
      req_filters?: Box<Ranges<'lvl'>>
      socket_filters?: Box<{ links?: Range, sockets?: { r?: number, g?: number, b?: number, w?: number } }>
      armour_filters?: Box<Ranges<'ar' | 'ev' | 'es' | 'ward' | 'block' | 'base_defence_percentile'>>
      weapon_filters?: Box<Ranges<'dps' | 'pdps' | 'edps' | 'crit' | 'aps'>>
      misc_filters?: Box<
        Ranges<'ilvl' | 'quality' | 'gem_level' | 'stack_size' | 'memory_level' | 'stored_experience'> &
        Choices<'corrupted' | 'mirrored' | 'split' | 'identified' | 'fractured_item' | 'foulborn_item' | 'vestigial' | 'gem_imbued'>>
      map_filters?: Box<
        Ranges<'map_tier' | 'map_iiq' | 'map_iir' | 'map_packsize' | 'map_bonus' | 'area_level' | 'chart_sulphur' |
          'map_magic_monsters' | 'map_rare_monsters' | 'map_revives'> &
        Choices<'map_blighted' | 'map_uberblighted'> &
        { map_completion_reward?: Choice<string> }>
      heist_filters?: Box<
        Ranges<'heist_wings' | 'heist_max_wings' | `heist_${HeistJob}`> &
        { heist_objective_value?: Choice<'priceless'> }>
      sentinel_filters?: Box<Ranges<'sentinel_durability'>>
    }
  }
  sort: { price: 'asc' }
}

type HeistJob = 'agility' | 'brute_force' | 'counter_thaumaturgy' | 'deception' | 'demolition' | 'engineering' |
  'lockpicking' | 'perception' | 'trap_disarmament'

type Query = TradeRequest['query']
type StatGroup = Query['stats'][number]
type BoxName = keyof Query['filters']
type Searched = Pick<StatFilter, 'tradeId' | 'disabled'> & Partial<Pick<StatFilter, 'roll' | 'option' | 'not' | 'mapKind'>>

export function createTradeRequest (filters: ItemFilters, stats: FilterOrGroup[]): TradeRequest {
  const query: Query = {
    status: { option: filters.trade.offline ? 'any' : filters.trade.merchantOnly ? 'securable' : 'available' },
    stats: [{ type: 'and', filters: [] }],
    filters: {}
  }

  tradeBox(query, filters)
  itemName(query, filters)
  itemState(query, filters)
  for (const row of stats) {
    if (row.group || !row.tradeId[0].startsWith('item.')) continue
    if (row.tradeId[0] === 'item.has_empty_modifier') query.stats.push(...emptyAffixes(row))
    if (!row.disabled) itemNumber(query, row)
  }
  // The second game's own rows and chips (filters/poe2/rows.ts), then an item
  // picker's picks (filters/pickers/pickers.ts), in both games.
  poe2PriceRows()?.request(query, filters, stats)
  pickerRequest(query, filters)
  statGroups(query, filters, stats)

  return { query, sort: { price: 'asc' } }
}

/** Adds to one filter: put(query, 'misc_filters', 'ilvl', { min: 80 }). */
function put (query: Query, box: BoxName, key: string, value: object) {
  const boxes = query.filters as Partial<Record<BoxName, Box<Record<string, object>>>>
  const { filters } = boxes[box] ??= { filters: {} }
  filters[key] = { ...filters[key], ...value }
}
const yesNo = (yes: boolean) => ({ option: String(yes) })
const numberOr = <T>(n: number | '' | undefined, none: T) => typeof n === 'number' ? n : none

// ---- the item ----

function tradeBox (query: Query, { trade }: ItemFilters) {
  if (trade.currency) put(query, 'trade_filters', 'price', { option: trade.currency })
  const onlyMerchants = trade.merchantOnly && !trade.offline
  if (trade.collapseListings === 'api' && (!onlyMerchants || trade.collapseMerchant)) {
    put(query, 'trade_filters', 'collapse', yesNo(true))
  }
  if (trade.listed) put(query, 'trade_filters', 'indexed', { option: trade.listed })
}

function itemName (query: Query, filters: ItemFilters) {
  const { searchExact, searchRelaxed, rarity, foil } = filters
  const picked = searchRelaxed && !searchRelaxed.disabled ? searchRelaxed : searchExact
  const search = picked.sub && !picked.sub.disabled ? picked.sub : picked

  const named = (name: string): Named => search.discriminatorTrade
    ? { discriminator: search.discriminatorTrade, option: name }
    : name
  const name = search.nameTrade || search.name
  const base = search.baseTypeTrade || search.baseType
  if (name) query.name = named(name)
  if (base) query.type = named(base)

  if (foil && !foil.disabled) put(query, 'type_filters', 'rarity', { option: 'uniquefoil' })
  else if (rarity) put(query, 'type_filters', 'rarity', { option: rarity.disabled ? 'nonunique' : rarity.value })

  if (search.category) {
    const option = search.categoryTrade ?? CATEGORY_TO_TRADE_ID.get(search.category)
    if (!option) throw new Error(`Invalid category: ${search.category}`)
    put(query, 'type_filters', 'category', { option })
  }
}

function itemState (query: Query, filters: ItemFilters) {
  const misc = (key: string, value: object) => { put(query, 'misc_filters', key, value) }
  // A chip's number, when it's on.
  const on = <T extends { disabled?: boolean }>(chip: T | undefined) => chip && !chip.disabled ? chip : undefined

  if (filters.corrupted && filters.corrupted.search !== 'any') misc('corrupted', yesNo(filters.corrupted.search === 'corrupted'))
  if (filters.fractured) misc('fractured_item', yesNo(filters.fractured.value))
  if (filters.imbuedGem?.disabled) misc('gem_imbued', yesNo(false))
  if (filters.split?.disabled) misc('split', yesNo(false))
  if (filters.foulborn?.value === false) misc('foulborn_item', yesNo(false))
  else if (filters.foulborn?.only) misc('foulborn_item', yesNo(true))
  if (filters.vestigial?.value === false) misc('vestigial', yesNo(false))
  if (filters.mirrored?.disabled) misc('mirrored', yesNo(false))

  const gemLevel = on(filters.gemLevel)
  if (gemLevel) misc('gem_level', { min: gemLevel.value })
  if (on(filters.notCatalysed)) misc('quality', { max: 0 })
  const quality = on(filters.quality)
  if (quality) misc('quality', { min: quality.value })
  const required = on(filters.requiredLevel)
  if (required) put(query, 'req_filters', 'lvl', { max: required.value })
  const itemLevel = on(filters.itemLevel)
  if (itemLevel) misc('ilvl', { min: itemLevel.value, ...(itemLevel.max ? { max: itemLevel.max } : {}) })
  const stack = on(filters.stackSize)
  if (stack) misc('stack_size', { min: stack.value })

  // With a cap for the unique premiums' 5-link chip: 6-links are 5-linked too.
  const links = on(filters.linkedSockets)
  if (links) put(query, 'socket_filters', 'links', { min: links.value, ...(links.max ? { max: links.max } : {}) })
  // The trade site reads each colour as "at least this many".
  const white = on(filters.whiteSockets)
  if (white) put(query, 'socket_filters', 'sockets', { w: white.value })
  for (const colour of ['r', 'g', 'b'] as const) {
    const tile = on(filters.socketColours?.[colour])
    if (tile && tile.value > 0) put(query, 'socket_filters', 'sockets', { [colour]: tile.value })
  }

  const map = (key: string, value: object) => { put(query, 'map_filters', key, value) }
  const tier = on(filters.mapTier)
  if (tier) map('map_tier', { min: tier.value, max: tier.value })
  switch (filters.mapBlighted?.value) {
    case 'Blighted': map('map_blighted', yesNo(true)); break
    case 'Blight-ravaged': map('map_uberblighted', yesNo(true)); break
    case false:
      map('map_blighted', yesNo(false))
      map('map_uberblighted', yesNo(false))
  }
  const reward = on(filters.mapCompletionReward)
  if (reward) map('map_completion_reward', { option: reward.nameTrade })
  if (on(filters.unidentified)) misc('identified', yesNo(false))
  const area = on(filters.areaLevel)
  if (area) map('area_level', { min: area.value, ...(area.max ? { max: area.max } : {}) })
  const charge = on(filters.sentinelCharge)
  if (charge) put(query, 'sentinel_filters', 'sentinel_durability', { min: charge.value })
}

// ---- the item's own numbers ----

// Where the trade site keeps the numbers that aren't stats: its box, its key
// there, and the smallest one it's asked for when the row has no minimum.
const NUMBERS: Partial<Record<InternalTradeId, [box: BoxName, key: string, least?: number]>> = {
  'item.base_percentile': ['armour_filters', 'base_defence_percentile'],
  'item.armour': ['armour_filters', 'ar'],
  'item.evasion_rating': ['armour_filters', 'ev'],
  'item.energy_shield': ['armour_filters', 'es'],
  'item.ward': ['armour_filters', 'ward'],
  'item.block': ['armour_filters', 'block'],
  'item.total_dps': ['weapon_filters', 'dps'],
  'item.physical_dps': ['weapon_filters', 'pdps'],
  'item.elemental_dps': ['weapon_filters', 'edps'],
  'item.crit': ['weapon_filters', 'crit'],
  'item.aps': ['weapon_filters', 'aps'],
  'item.memory_strands': ['misc_filters', 'memory_level'],
  'item.map_item_quantity': ['map_filters', 'map_iiq'],
  'item.map_item_rarity': ['map_filters', 'map_iir'],
  'item.map_pack_size': ['map_filters', 'map_packsize'],
  // One box, two games: Atlas Drops on a map, Waystone Drop Chance on a waystone.
  'item.map_atlas_drops': ['map_filters', 'map_bonus'],
  'item.map_drop_chance': ['map_filters', 'map_bonus'],
  'item.map_magic_monsters': ['map_filters', 'map_magic_monsters'],
  'item.map_rare_monsters': ['map_filters', 'map_rare_monsters'],
  'item.map_revives': ['map_filters', 'map_revives'],
  'item.chart_sulphur': ['map_filters', 'chart_sulphur'],
  'item.heist_wings_revealed': ['heist_filters', 'heist_wings'],
  'item.heist_wings_total': ['heist_filters', 'heist_max_wings'],
  'item.heist_job_agility': ['heist_filters', 'heist_agility', 1],
  'item.heist_job_bruteforce': ['heist_filters', 'heist_brute_force', 1],
  'item.heist_job_counterthaumaturgy': ['heist_filters', 'heist_counter_thaumaturgy', 1],
  'item.heist_job_deception': ['heist_filters', 'heist_deception', 1],
  'item.heist_job_demolition': ['heist_filters', 'heist_demolition', 1],
  'item.heist_job_engineering': ['heist_filters', 'heist_engineering', 1],
  'item.heist_job_lockpicking': ['heist_filters', 'heist_lockpicking', 1],
  'item.heist_job_perception': ['heist_filters', 'heist_perception', 1],
  'item.heist_job_trapdisarmament': ['heist_filters', 'heist_trap_disarmament', 1]
}

function itemNumber (query: Query, { tradeId: [id], roll }: StatFilter) {
  if (id === 'item.heist_target_priceless') {
    put(query, 'heist_filters', 'heist_objective_value', { option: 'priceless' })
  } else if (id === 'item.stored_experience') {
    // The row reads in millions, the trade site wants the experience.
    const min = numberOr(roll!.min, undefined)
    const max = numberOr(roll!.max, undefined)
    put(query, 'misc_filters', 'stored_experience', {
      min: min === undefined ? undefined : Math.floor(min * 1e6),
      max: max === undefined ? undefined : Math.ceil(max * 1e6)
    })
  } else {
    const place = NUMBERS[id as InternalTradeId]
    if (place) put(query, place[0], place[1], { min: numberOr(roll!.min, place[2]), max: numberOr(roll!.max, undefined) })
  }
}

// ---- open affixes ----

// Mods in all, then prefixes, then suffixes: as a row's option counts them.
const MOD_COUNTS = {
  crafted: [stat('# Crafted Modifiers'), stat('# Crafted Prefix Modifiers'), stat('# Crafted Suffix Modifiers')],
  empty: [stat('# Empty Modifiers'), stat('# Empty Prefix Modifiers'), stat('# Empty Suffix Modifiers')],
  all: [stat('# Modifiers')]
}
// Undefined only in the second game, whose data lacks some of them.
const pseudoId = (ref: string) => pseudoStatByRef(ref)?.trade.ids[ModifierType.Pseudo]?.[0]

/** The groups that find items with room for a mod. The row's minimum is how
 *  many (1 unless the player raised it), its maximum a cap. */
function emptyAffixes (row: StatFilter): StatGroup[] {
  const { disabled, roll } = row
  const which = row.option!.value
  const count = emptyModCount(roll)
  const cap = typeof roll?.max === 'number' && roll.max >= count ? roll.max : undefined
  const empty = pseudoId(MOD_COUNTS.empty[which])!
  const mods = (id: string, value: Range) => ({ id, value, disabled })

  if (isPoe2Data()) {
    // No crafting bench there: only the empty ones to count.
    return empty ? [{ type: 'and', disabled, filters: [mods(empty, { min: count, max: cap })] }] : []
  }

  const crafted = pseudoId(MOD_COUNTS.crafted[which])!
  const openHere = roll?.default.max ?? 1
  if (count === 1 && cap === undefined && openHere <= 1) {
    // An item with one open slot: copies with exactly one, or none and a
    // crafted mod to take off, and all six places counted either way.
    const all = pseudoId(MOD_COUNTS.all[0])!
    return [
      mods(crafted, { min: 1, max: undefined }),
      mods(all, { min: 6, max: undefined })
    ].map(other => ({ type: 'count', value: { min: 1, max: 1 }, disabled, filters: [mods(empty, { min: 1, max: 1 }), other] }))
  }
  // At least that many empty, or one fewer and a crafted mod to take off (a
  // bench craft fills one slot, multimod aside).
  const groups: StatGroup[] = [{
    type: 'count',
    value: { min: 1 },
    disabled,
    filters: [mods(empty, { min: count }), mods(crafted, { min: 1 })]
  }]
  if (count > 1 || cap !== undefined) {
    groups.push({ type: 'and', disabled, filters: [mods(empty, { min: count - 1 || undefined, max: cap })] })
  }
  return groups
}

// ---- stats ----

const INFLUENCE_STATS: Record<ItemInfluence, string> = {
  [ItemInfluence.Shaper]: stat('Has Shaper Influence'),
  [ItemInfluence.Elder]: stat('Has Elder Influence'),
  [ItemInfluence.Crusader]: stat('Has Crusader Influence'),
  [ItemInfluence.Hunter]: stat('Has Hunter Influence'),
  [ItemInfluence.Redeemer]: stat('Has Redeemer Influence'),
  [ItemInfluence.Warlord]: stat('Has Warlord Influence')
}

const isOwnId = (row: StatFilter) => INTERNAL_TRADE_IDS.includes(row.tradeId[0])

function statGroups (query: Query, filters: ItemFilters, stats: FilterOrGroup[]) {
  const and = query.stats[0]
  const not: StatGroup = { type: 'not', filters: [] }
  // A stat the listing must have. Under several ids, any one of them will do.
  const must = (row: Searched) => {
    if (row.tradeId.length === 1) and.filters.push(...searched(row))
    else query.stats.push({ type: 'count', value: { min: 1 }, disabled: row.disabled, filters: searched(row) })
  }

  for (const group of stats) {
    if (group.group === 'not') {
      query.stats.push({ type: 'not', disabled: group.meta.disabled, filters: group.stats.flatMap(searched) })
    } else if (group.group === 'one') {
      query.stats.push({
        type: 'count',
        value: { min: 1 },
        disabled: group.meta.disabled || group.stats.every(row => row.disabled),
        filters: group.stats.flatMap(searched)
      })
    } else if (group.group === 'mercenary') {
      const primary = group.meta.tag === FilterTag.MercenaryPrimary
      if (primary || !group.meta.disabled) must({ ...group.meta, disabled: false })
      const found = mercenarySkill(group)
      not.filters.push(...found.not)
      query.stats.push(...found.groups)
    }
  }

  const rows: Searched[] = []
  for (const row of stats) {
    // A map number this map hasn't got goes in only once added (pseudo/maps.ts).
    if (row.group || isOwnId(row) || (row.mapExtra && row.disabled)) continue
    // A warrant is searched by its main skill, ticked or not.
    rows.push(row.tag === FilterTag.MercenaryPrimary ? { ...row, disabled: false } : row)
  }
  for (const ref of filters.veiled?.statRefs ?? []) {
    const found = STAT_BY_REF_V2(ref)!
    rows.push({
      disabled: filters.veiled!.disabled,
      tradeId: ('stats' in found ? found.stats : [found]).flatMap(s => s.trade.ids[ModifierType.Veiled]?.slice(0, 1) ?? [])
    })
  }
  for (const { value, disabled } of filters.influences ?? []) {
    rows.push({ disabled, tradeId: pseudoStatByRef(INFLUENCE_STATS[value])!.trade.ids[ModifierType.Pseudo] })
  }

  for (const row of rows) {
    if (row.mapKind) {
      // The map's kind (pseudo/map-kind.ts). An option stat with no option
      // matches nothing, so each influence goes in by its option.
      const kind = kindToQuery(row as StatFilter)
      and.filters.push(...kind.and)
      not.filters.push(...kind.not)
      if (kind.count) query.stats.push({ type: 'count', value: { min: 1 }, filters: kind.count })
    } else if (row.not) {
      not.filters.push(...searched(row))
    } else {
      must(row)
    }
  }

  // Mods the item doesn't have, added from the search line under the stats, in
  // the trade site's stat groups (filters/added-groups.ts).
  for (const group of addedGroupsOf(filters)) {
    const mods = modsInGroup(filters, group)
    if (!mods.length) continue
    if (group.type === 'and') {
      mods.map(addedMod).forEach(must)
    } else if (group.type === 'not') {
      not.filters.push(...mods.map(addedMod).flatMap(searched))
    } else {
      const weighted = isWeighted(group.type)
      query.stats.push({
        type: group.type,
        value: groupRange(group),
        disabled: mods.every(mod => mod.disabled),
        filters: mods.flatMap(mod => searched(addedMod(mod)).map(f =>
          weighted ? { ...f, value: { ...f.value, weight: weightOf(mod) } } : f))
      })
    }
  }

  // A farming template's Not mods this map hasn't got ("Exclude my bad mods").
  for (const mod of filters.templateNot ?? []) {
    not.filters.push(...mod.tradeId.map(id => ({ id, disabled: false })))
  }

  if (not.filters.length) query.stats.push(not)
}

/** An added mod as a row: its min and max are in the trade site's own wording. */
function addedMod ({ tradeId, disabled, min, max }: AddedMod): Searched {
  return { tradeId, disabled, roll: { value: 0, min, max, default: { min: 0, max: 0 }, dp: false, isNegated: false } }
}

/** A row under each of its trade ids. Some of our ids say in front how their
 *  number is read: "{div_by_4}" counts that many times in the total (cluster
 *  jewels), "{empty}" has no number, "{empty_if_100}" none at 100. */
function searched ({ tradeId, roll, option, disabled }: Searched): StatGroup['filters'] {
  return tradeId.map(full => {
    const [, how, id] = /^(?:\{([^}]*)\})?(.*)$/s.exec(full)!
    const empty = how === 'empty' || (how === 'empty_if_100' && roll?.value === 100)
    const sign = roll?.tradeInvert ? -1 : 1
    const per = Number(/^div_by_(\d+)$/.exec(how ?? '')?.[1] ?? 1)
    const given = (n: number | '' | undefined) => empty || typeof n !== 'number' ? undefined : n * sign / per
    const [min, max] = [given(roll?.min), given(roll?.max)]
    return {
      id,
      value: { ...(sign < 0 ? { min: max, max: min } : { min, max }), option: option?.value },
      disabled
    }
  })
}

// ---- a warrant's skill and its supports ----

const FULL_LINK = 5

function mercenarySkill ({ meta: skill, stats }: FilterGroup): { groups: StatGroup[], not: StatGroup['filters'] } {
  const groups: StatGroup[] = []
  const not: StatGroup['filters'] = []

  const linked = stats.filter(row => !row.not && !isOwnId(row))
  const ticked = (mode: SearchMode) => linked.filter(row => !row.disabled && row.option!.value === mode)
  const optional = ticked(SearchMode.Optional)
  const required = ticked(SearchMode.Required)

  // Five required supports say it all.
  if (!skill.disabled && required.length !== FULL_LINK) {
    const unwanted = stats.filter(row => row.not && !row.disabled)
    const fullLink = stats.find(row => row.tradeId[0] === 'item.mercenary_6link')
    // Only the ticked ones, to keep the trade site's page short when the
    // player opens it there.
    if (!fullLink) not.push(...unwanted.flatMap(searched))
    else if (!fullLink.not && (!fullLink.disabled || unwanted.length)) groups.push(...sixLink(skill, fullLink, unwanted, optional, required))
  }

  if (optional.length >= 2) {
    // All of the required ones, and all but one of the optional ones.
    groups.push(weighed(
      [skill.tradeId, ...required.map(row => row.tradeId)],
      optional.length - 1, optional.map(row => row.tradeId)))
  } else {
    // Each as a filter of its own: easier to read on the trade site. A skill
    // with no support ticked is searched by its own filter instead.
    const off = skill.disabled || !required.length
    groups.push({
      type: 'mercenary',
      value: off ? undefined : { min: 1 + required.length },
      disabled: off,
      filters: [
        ...searched(skill),
        ...linked.flatMap(row => searched({
          ...row,
          option: undefined,
          disabled: row.option!.value === SearchMode.Optional ? true : row.disabled
        }))
      ]
    })
  }
  return { groups, not }
}

/** The skill with any five supports it can have, less the unwanted ones, and
 *  with as many tier 3 ones as the row asks for. */
function sixLink (skill: StatFilter, row: StatFilter, unwanted: StatFilter[], optional: StatFilter[], required: StatFilter[]): StatGroup[] {
  const families = row.sources.map(decodeFamilyFromSource).filter(([first]) =>
    !unwanted.some(({ statRef }) => statRef === first.mercenary!.canonical || statRef === first.ref))

  // The ticked supports may bring enough top tiers by themselves. One of the
  // optional ones can be missing.
  const top = (rows: StatFilter[]) => rows.filter(r => r.mercenary!.maxTier).length
  const sure = top(required) + (optional.length >= 2 ? top(optional) - 1 : 0)
  const asked = Math.min(Math.max(numberOr(row.roll?.min, 0), 0), FULL_LINK)
  // Unticked, it is here for the unwanted ones alone.
  const top3 = row.disabled || sure >= asked ? 0 : asked

  const groups: StatGroup[] = []
  if (top3 < FULL_LINK) {
    groups.push(weighed([skill.tradeId], FULL_LINK, families.map(family => {
      const least = family[0].mercenary!.syntheticFamily ? 3 : 2
      const good = family.length >= 3 ? family.filter(s => s.mercenary!.tier! >= least) : family
      return good.flatMap(s => s.trade.ids[ModifierType.Pseudo])
    })))
  }
  if (top3 > 0) {
    // The last of a family counts as its tier 3. A Not takes out the ones it
    // shouldn't ("Knockback (Tier: 1)").
    groups.push(weighed([skill.tradeId], top3, families.map(family => family[family.length - 1].trade.ids[ModifierType.Pseudo])))
  }
  return groups
}

/** "All of these, and at least `min` of those" in one group, which only counts
 *  its filters: each of `all` is listed often enough to outweigh every one of
 *  `some` beyond the minimum. */
function weighed (all: string[][], min: number, some: string[][]): StatGroup {
  const weight = Math.max(0, some.length - min) + 1
  const ids = [
    ...all.flat().flatMap(id => Array<string>(weight).fill(id)),
    ...some.flat()
  ]
  return {
    type: 'mercenary',
    disabled: false,
    value: { min: min + all.length * weight },
    filters: ids.map(id => ({ id }))
  }
}
