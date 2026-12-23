// A results column for each stat ticked in the filters, read from what the trade
// site already sends with every listing. Pure functions, no Vue.
import { pseudoStatByRef, STAT_BY_REF_V2 } from '@/assets/data'
import { ModifierType } from '@/parser/modifiers'
import { linesToStatStrings, tryParseTranslation } from '@/parser/stat-translations'
import type { ItemCategory, ParsedItem } from '@/parser'
import type { AddedGroup, AddedMod, AddedModKind, FilterOrGroup, ItemFilters, StatFilter } from '@/web/price-check/filters/interfaces'
import { addedGroupsOf, groupOfMod } from '@/web/price-check/filters/added-groups'
import { pseudoRuleStats, ruleStatMatches } from '@/web/price-check/filters/pseudo'
import { clusterResColumnStats } from '@/web/price-check/filters/pseudo/cluster-res'
import { roundRoll } from '@/web/price-check/filters/util'
import { modDomain, modText, stripLinks, grantedSkillLines, ListingItem, ListingMod } from './listing-tip'

type Reader = (item: ListingItem) => number | undefined

// Several names: PoE 1's, then PoE 2's.
function propValue (...names: string[]): Reader {
  return (item) => {
    const raw = item.properties?.find(p => p.name != null && names.includes(stripLinks(p.name)))?.values[0]?.[0]
    if (raw == null) return undefined
    const n = parseFloat(raw)
    return Number.isFinite(n) ? n : undefined
  }
}

// woke: a map's More Currency and the like. A listing shows them as properties;
// a search with the pseudo filter also lists them as a pseudo line ("+205% More Currency").
// 3.30 renamed More Scarabs to More Threads on the map; the pseudo filter keeps the old name.
function mapMoreValue (name: string, propName = name): Reader {
  const fromProp = propValue(propName)
  const line = new RegExp(`^\\+?(-?[\\d.]+)% ${name}$|^${name}: \\+?(-?[\\d.]+)%$`, 'i')
  return (item) => {
    const prop = fromProp(item)
    if (prop != null) return prop
    for (const mod of item.pseudoMods ?? []) {
      const m = line.exec(modText(mod))
      if (m) return parseFloat(m[1] ?? m[2])
    }
    return undefined
  }
}

// PoE 2: the level of a granted skill ("Level 17 Eternal Screams (Max Level 18)").
function skillLevel (name: string): Reader {
  return (item) => {
    for (const line of grantedSkillLines(item)) {
      const m = /^Level (\d+) (.+?)(?: \(Max Level \d+\))?$/.exec(line)
      if (m && m[2] === name) return Number(m[1])
    }
    return undefined
  }
}

// PoE 2: augmentable sockets, for runes and soul cores.
const runeSocketCount: Reader = (item) => {
  const n = (item.sockets ?? []).filter(s => s.type === 'rune').length
  return n || undefined
}

// `extended` holds these at 20% quality, which is what the filters search on.
// showOnly: read by English name and not checked against the live site, so
// the column is shown but never used to filter loaded listings here.
const PROPERTIES: Record<string, { label: string, read: Reader, showOnly?: boolean }> = {
  'item.armour': { label: 'AR', read: i => i.extended?.ar },
  'item.evasion_rating': { label: 'EV', read: i => i.extended?.ev },
  'item.energy_shield': { label: 'ES', read: i => i.extended?.es },
  'item.ward': { label: 'Ward', read: i => i.extended?.ward },
  'item.rune_sockets': { label: 'Sockets', read: runeSocketCount },
  'item.block': { label: 'Block', read: propValue('Chance to Block', 'Block chance') },
  'item.base_percentile': { label: 'Base', read: i => i.extended?.base_defence_percentile },
  'item.total_dps': { label: 'DPS', read: i => i.extended?.dps },
  'item.physical_dps': { label: 'pDPS', read: i => i.extended?.pdps },
  'item.elemental_dps': { label: 'eDPS', read: i => i.extended?.edps },
  'item.aps': { label: 'APS', read: propValue('Attacks per Second') },
  'item.crit': { label: 'Crit', read: propValue('Critical Strike Chance', 'Critical Hit Chance') },
  // woke: a map's numbers, from the listing's own properties.
  'item.map_item_quantity': { label: 'Qty', read: propValue('Item Quantity'), showOnly: true },
  'item.map_item_rarity': { label: 'Rarity', read: propValue('Item Rarity'), showOnly: true },
  'item.map_pack_size': { label: 'Pack', read: propValue('Monster Pack Size', 'Pack Size'), showOnly: true },
  // PoE 2 waystones: today's wording, then the one before it (WAYSTONE_PROPS in pseudo/maps.ts).
  'item.map_drop_chance': { label: 'Drop', read: propValue('Waystone Drop Chance'), showOnly: true },
  'item.map_rare_monsters': { label: 'Rares', read: propValue('Monster Rarity', 'Rare Monsters'), showOnly: true },
  'item.map_magic_monsters': { label: 'Effect', read: propValue('Monster Effectiveness', 'Magic Monsters'), showOnly: true },
  'item.map_revives': { label: 'Revive', read: propValue('Revives Available'), showOnly: true },
  'item.map_atlas_drops': { label: 'Atlas', read: propValue('Atlas Drops'), showOnly: true },
  'pseudo.pseudo_map_more_currency_drops': { label: 'Curr', read: mapMoreValue('More Currency'), showOnly: true },
  'pseudo.pseudo_map_more_scarab_drops': { label: 'Thread', read: mapMoreValue('More Scarabs', 'More Threads'), showOnly: true },
  'pseudo.pseudo_map_more_map_drops': { label: 'Maps', read: mapMoreValue('More Maps'), showOnly: true },
  'pseudo.pseudo_map_more_card_drops': { label: 'Cards', read: mapMoreValue('More Divination Cards'), showOnly: true }
}

const LABELS: Array<[RegExp, string]> = [
  // "Gain #% of Physical Damage as Extra Fire Damage": the element is the word that differs.
  [/as Extra Fire Damage/i, '→Fire'],
  [/as Extra Cold Damage/i, '→Cold'],
  [/as Extra Lightning Damage/i, '→Light'],
  [/as Extra Chaos Damage/i, '→Chaos'],
  [/total Elemental Resistance/i, 'Res'],
  [/total Resistance/i, 'Res'],
  [/Fire Resistance/i, 'Fire'],
  [/Cold Resistance/i, 'Cold'],
  [/Lightning Resistance/i, 'Light'],
  [/Chaos Resistance/i, 'Chaos'],
  [/Elemental Resistances?/i, 'Res'],
  [/maximum Life/i, 'Life'],
  [/maximum Mana/i, 'Mana'],
  [/Energy Shield per second|Regenerate .*Energy Shield/i, 'Regen'],
  [/maximum Energy Shield|increased Energy Shield/i, 'ES'],
  [/Life Regeneration|Regenerate .*Life/i, 'Regen'],
  [/Movement Speed/i, 'MS'],
  [/Attack Speed/i, 'AS'],
  [/Cast Speed/i, 'CS'],
  [/Critical Strike Multiplier/i, 'Multi'],
  [/Critical Strike Chance/i, 'Crit'],
  [/all Attributes/i, 'Attr'],
  [/Strength/i, 'Str'],
  [/Dexterity/i, 'Dex'],
  [/Intelligence/i, 'Int'],
  [/Spell Damage/i, 'Spell'],
  [/Suppress/i, 'Supp'],
  [/Stun and Block/i, 'Stun'],
  [/Auras?\b/i, 'Aura'],
  [/Explicit .*Modifier/i, 'Enchnt']
]

const LABEL_FILLER = new Set(['increased', 'reduced', 'more', 'less', 'to', 'of', 'the', 'a', 'an', 'and', 'with', 'from', 'your', 'chance', 'adds', 'added', 'additional', 'total', 'maximum', 'global', 'gain'])
const LABEL_MAX = 6

/** A word short enough for a narrow column. The header's hover has the full text. */
export function statColumnLabel (statRef: string): string {
  for (const [match, label] of LABELS) {
    if (match.test(statRef)) return label
  }
  const words = statRef.split(/[^A-Za-z]+/).filter(w => w && !LABEL_FILLER.has(w.toLowerCase()))
  const word = words[0] ?? statRef
  return word.charAt(0).toUpperCase() + word.slice(1, LABEL_MAX)
}

export interface StatColumn {
  key: string
  label: string
  /** The filter's own wording, for the header's hover. */
  title: string
  /** Your item's number; null when it hasn't got the mod (an added mod). */
  yours: number | null
  /** 1: a higher number is better. -1: a lower one is. 0: neither. */
  better: 1 | -1 | 0
  dp: boolean
  source: ColumnSource
  /** Shown, but a newly ticked one searches again instead of filtering loaded listings. */
  showOnly?: boolean
}

// pseudoId: a pseudo filter's trade id. A listing found by it carries the trade
// site's own total in pseudoMods, read before adding the lines up here.
// ids: the trade stat numbers ("stat_681332047") searched. A listing mod that
// names its stat (its hash) must be one of them: the same wording can be a
// local or a global stat, and only the searched one counts.
type ColumnSource =
  | { kind: 'property', read: Reader }
  | { kind: 'total', stats: Array<{ ref: string, multiplier?: number }>, negated: boolean, pseudoId?: string }
  | { kind: 'mod', refs: string[], ids: string[], domains: string[], negated: boolean, labels?: Record<string, string>, pseudoId?: string }

// "explicit.stat_1", "{empty}fractured.stat_1" → "stat_1".
const statNumber = (tradeId: string) => tradeId.replace(/^{[^}]*}/, '').replace(/^[^.]*\./, '')

function columnSource (filter: StatFilter): ColumnSource | null {
  const id = filter.tradeId[0]
  if (id == null) return null
  const property = PROPERTIES[id]
  if (property) return { kind: 'property', read: property.read }
  // A PoE 2 granted skill's row, "Grants Skill: Eternal Screams": its level.
  if (id.startsWith('skill.')) return { kind: 'property', read: skillLevel(filter.statRef.replace(/^Grants Skill: /, '')) }
  // Any other item.* filter (map rewards, heist jobs...) has nothing to read.
  if (id.startsWith('item.')) return null
  // A cluster jewel's resistance total is searched by its lines, not a pseudo id.
  const clusterStats = clusterResColumnStats(filter)
  if (clusterStats) return { kind: 'total', stats: clusterStats, negated: false }
  if (id.startsWith('pseudo.')) {
    const stats = pseudoRuleStats(filter.statRef)
    const negated = filter.roll?.isNegated ?? false
    if (stats) return { kind: 'total', stats, negated, pseudoId: id }
    // A pseudo with no rule here (an added mod's "Pseudo" kind): the mod wherever it is on the listing.
    return { kind: 'mod', refs: [filter.statRef], ids: [], domains: ['pseudo'], negated, pseudoId: id }
  }
  // A swap pick searches the mod as other elements too: read whichever the listing has.
  const pick = filter.swapPick
  return {
    kind: 'mod',
    refs: pick ? pick.keys.map(k => k.ref) : [filter.statRef],
    // A swap pick's other elements are other stats: matched by their wording.
    // Only plain stat numbers with no search hint: a {div_by_N} id counts scaled, and
    // other ids (effect_*, timeless) may not be what a listing's hash names.
    ids: pick || !filter.tradeId.every(t => /^[a-z]+\.stat_\d+$/.test(t)) ? [] : filter.tradeId.map(statNumber),
    // An id can start with a search hint such as {empty}: the domain comes after it.
    domains: filter.tradeId.map(tradeId => tradeId.replace(/^{[^}]*}/, '').split('.')[0]),
    negated: filter.roll?.isNegated ?? false,
    ...(pick ? { labels: Object.fromEntries(pick.keys.map(k => [k.ref, k.label])) } : {})
  }
}

// A swap-picked row's header: "Any" or the picked element in place of the item's own.
function pickedLabel (filter: StatFilter): string | null {
  const pick = filter.swapPick
  if (!pick) return null
  return pick.keys.length > 1 ? 'Any' : statColumnLabel(pick.keys[0].ref)
}

/** Every ticked number filter that a listing can answer, in the filter list's order. */
export function pickStatColumns (stats: readonly FilterOrGroup[]): StatColumn[] {
  const columns: StatColumn[] = []
  for (const [index, filter] of stats.entries()) {
    if (filter.group != null) continue
    if (filter.disabled || filter.not || filter.option || !filter.roll) continue
    // A value every listing must equal adds nothing to compare.
    if (filter.roll.better === 0 && filter.roll.min === filter.roll.max) continue
    const source = columnSource(filter)
    if (!source) continue
    const id = filter.tradeId[0]
    columns.push({
      // The index: a corrupted item can have two filters on one stat.
      key: `${index}|${filter.tradeId.join('|')}|${filter.statRef}`,
      label: PROPERTIES[id]?.label ?? (id.startsWith('skill.') ? 'Skill' : null) ?? pickedLabel(filter) ?? statColumnLabel(filter.statRef),
      title: filter.text,
      // A number this map hasn't got (added on the map strip): the minimum asked for.
      yours: filter.mapExtra
        ? (typeof filter.roll.min === 'number' ? filter.roll.min : 0)
        : filter.roll.value,
      better: filter.roll.better ?? 0,
      dp: filter.roll.dp,
      source,
      ...(PROPERTIES[id]?.showOnly ? { showOnly: true } : {})
    })
  }
  return columns
}

const ADDED_KIND_WORDS: Record<AddedModKind, string> = {
  pseudo: 'pseudo total',
  explicit: 'explicit',
  implicit: 'implicit',
  crafted: 'crafted',
  fractured: 'fractured',
  enchant: 'enchant',
  rune: 'augment'
}

// An added mod as the row the column reads: the same sources a ticked row has.
function statDp (ref: string): boolean {
  const found = STAT_BY_REF_V2(ref)
  if (!found) return false
  return 'stats' in found ? found.stats.some(st => st.dp) : Boolean(found.dp)
}

// The ref is the game's negated wording ("#% reduced Effect of Shock on you"):
// a line with it is read as a negative number, but shown and searched as positive.
function refNegated (ref: string): boolean {
  const found = STAT_BY_REF_V2(ref)
  const stat = found && ('stats' in found ? found.stats.find(st => st.ref === ref) : found)
  return Boolean(stat?.matchers.find(m => m.string === ref)?.negate)
}

function addedAsFilter (mod: AddedMod): StatFilter {
  const min = typeof mod.min === 'number' ? mod.min : undefined
  const max = typeof mod.max === 'number' ? mod.max : undefined
  return {
    tradeId: mod.tradeId,
    statRef: mod.statRef,
    text: mod.statRef,
    tag: mod.kind as StatFilter['tag'],
    sources: [],
    disabled: mod.disabled,
    roll: {
      value: 0,
      min,
      max,
      default: { min: 0, max: 0 },
      // Decimals when the stat has them, or the range asked for does.
      dp: statDp(mod.statRef) || [min, max].some(n => n != null && !Number.isInteger(n)),
      isNegated: refNegated(mod.statRef),
      better: 1
    }
  }
}

// Your item's own number for an added mod it has anyway, else none: its row's
// number, or (with no row for it, as under a total) its own lines added up.
function ownNumber (mod: AddedMod, stats: readonly FilterOrGroup[], item?: Pick<ParsedItem, 'statsByType'>): number | null {
  // A row of the same kind: an explicit row isn't the item's implicit, nor a pseudo total.
  const kinds: string[] = mod.kind === 'explicit' ? ['explicit', 'fractured'] : [mod.kind]
  for (const row of stats) {
    if (row.group != null || !row.roll || row.statRef !== mod.statRef) continue
    const domain = (row.tradeId[0] ?? '').replace(/^{[^}]*}/, '').split('.')[0]
    if (!kinds.includes(domain)) continue
    return row.roll.value
  }
  if (mod.kind === 'pseudo' || !item) return null
  const values = item.statsByType
    .filter(calc => calc.stat.ref === mod.statRef && kinds.includes(calc.type))
    .flatMap(calc => calc.sources.map(src => src.contributes?.value ?? src.stat.roll?.value))
    .filter((v): v is number => typeof v === 'number')
  const total = sum(values)
  return total != null && refNegated(mod.statRef) ? -total : total
}

function rangeText (mod: AddedMod): string {
  const min = typeof mod.min === 'number' ? mod.min : null
  const max = typeof mod.max === 'number' ? mod.max : null
  if (min != null && max != null) return `${min} to ${max}`
  if (min != null) return `${min} or more`
  if (max != null) return `${max} or less`
  return 'any value'
}

/**
 * A column for each mod added under the stats ("Add a mod to search for"), after the
 * item's own. A Not group's mods get none: no listing has them.
 */
export function pickAddedColumns (filters: Pick<ItemFilters, 'addedMods' | 'addedGroups'>, stats: readonly FilterOrGroup[] = [], item?: Pick<ParsedItem, 'statsByType'>): StatColumn[] {
  const mods = filters.addedMods ?? []
  if (!mods.length) return []
  const groups: AddedGroup[] = addedGroupsOf(filters)
  const columns: StatColumn[] = []
  for (const [index, mod] of mods.entries()) {
    if (mod.disabled || !mod.tradeId.length) continue
    const group = groups.find(g => g.id === groupOfMod(mod, groups))
    if (!group || group.type === 'not') continue
    const row = addedAsFilter(mod)
    const source = columnSource(row)
    if (!source) continue
    const id = mod.tradeId[0]
    const own = ownNumber(mod, stats, item)
    columns.push({
      // The index: the same mod can sit in a group twice.
      key: `added|${index}|${group.id}|${mod.kind}|${mod.statRef}`,
      label: PROPERTIES[id]?.label ?? statColumnLabel(mod.statRef),
      title: `${mod.statRef}\nAdded mod (${ADDED_KIND_WORDS[mod.kind] ?? mod.kind}), ${rangeText(mod)}`,
      yours: own == null ? null : roundRoll(own, row.roll!.dp),
      better: 1,
      dp: row.roll!.dp,
      source
    })
  }
  return columns
}

/** Every column the listings get: the item's ticked rows, then the added mods. */
export function pickAllColumns (stats: readonly FilterOrGroup[], filters: Pick<ItemFilters, 'addedMods' | 'addedGroups'>, item?: Pick<ParsedItem, 'statsByType'>): StatColumn[] {
  return [...pickStatColumns(stats), ...pickAddedColumns(filters, stats, item)]
}

interface ListingStat {
  ref: string
  domain: string
  value: number
  /** The trade stat number the listing names for this line ("stat_681332047"), when it does. */
  id?: string
  /** A pseudo line: the trade site's own pseudo id ("pseudo.pseudo_total_life"). */
  pseudoId?: string
}

const LISTS: Array<[keyof ListingItem, string]> = [
  ['implicitMods', 'implicit'],
  ['enchantMods', 'enchant'],
  ['fracturedMods', 'fractured'],
  ['craftedMods', 'crafted'],
  ['explicitMods', 'explicit'],
  ['utilityMods', 'explicit'],
  // PoE 2: what the socketed runes and soul cores give, searched by rune.* ids.
  ['runeMods', 'rune'],
  ['scourgeMods', 'scourge']
]

const MOD_TYPES: Record<string, ModifierType> = {
  implicit: ModifierType.Implicit,
  enchant: ModifierType.Enchant,
  fractured: ModifierType.Fractured,
  crafted: ModifierType.Crafted,
  explicit: ModifierType.Explicit,
  scourge: ModifierType.Scourge,
  rune: 'rune' as ModifierType
}

function parseStatLines (text: string, domain: string, category: ItemCategory | undefined, out: ListingStat[], hash?: string) {
  const type = MOD_TYPES[domain] ?? ModifierType.Explicit
  const lines = linesToStatStrings(text.split('\n'), true)
  const start = out.length
  let line = lines.next()
  while (!line.done) {
    const found = tryParseTranslation(line.value, type, category) ??
      tryParseTranslation(line.value, ModifierType.Explicit, category)
    if (found?.roll) out.push({ ref: found.stat.ref, domain, value: found.roll.value })
    line = lines.next(Boolean(found))
  }
  // The listing's hash names one stat: only a line read as exactly one stat takes it.
  if (hash && out.length === start + 1) out[start].id = statNumber(hash.replace(/^stat\./, ''))
}

// A pseudo line ("+45% total to Fire Resistance"): its number, and which pseudo it is,
// by the hash when sent, else by its wording with the numbers as #.
function parsePseudoLine (mod: ListingMod, out: ListingStat[]) {
  const text = modText(mod).trim()
  const hash = typeof mod === 'string' ? undefined : mod.hash
  const nums = text.match(/-?\d+(?:\.\d+)?/g)?.map(Number)
  if (!nums?.length) return
  // Signs aside: "-15% total" is the "+#% total" stat; PoE 2's refs have no "+".
  const ref = text.replace(/[+-]?\d+(?:\.\d+)?/g, '#')
  const pseudoId = hash?.startsWith('stat.pseudo.')
    ? hash.slice('stat.'.length)
    : [ref, ref.replace(/^#/, '+#')].map(r => pseudoStatByRef(r)?.trade.ids.pseudo?.[0]).find(Boolean)
  if (!pseudoId) return
  out.push({ ref, domain: 'pseudo', value: nums.reduce((a, b) => a + b, 0) / nums.length, pseudoId })
}

const parsed = new WeakMap<ListingItem, ListingStat[]>()

function listingStats (item: ListingItem, category: ItemCategory | undefined): ListingStat[] {
  let stats = parsed.get(item)
  if (stats) return stats
  stats = []
  for (const [list, listDomain] of LISTS) {
    for (const mod of (item[list] ?? []) as ListingMod[]) {
      const text = modText(mod)
      // Only explicitMods mixes kinds. Elsewhere a mod's own domain can be a
      // mechanic like "eldritch", while its list says what the filters search.
      const domain = list === 'explicitMods' ? (modDomain(mod) || listDomain) : listDomain
      if (text) parseStatLines(text, domain, category, stats, typeof mod === 'string' ? undefined : mod.hash)
    }
  }
  for (const mod of item.pseudoMods ?? []) parsePseudoLine(mod, stats)
  parsed.set(item, stats)
  return stats
}

/** A listing's explicit-kind stats (explicit, fractured, crafted) with their numbers, for telling which of several mods it has. */
export function listingExplicitStats (item: ListingItem | undefined, category: ItemCategory | undefined): Array<{ ref: string, value: number }> {
  if (!item) return []
  return listingStats(item, category)
    .filter(stat => !['implicit', 'enchant', 'rune', 'pseudo', 'scourge'].includes(stat.domain))
    .map(({ ref, value }) => ({ ref, value }))
}

/** A fractured mod still counts as an explicit one on the trade site. */
function domainMatches (domains: string[], domain: string): boolean {
  // The trade site's pseudo lines are only read by their pseudo id.
  if (domain === 'pseudo') return false
  if (domains.includes(domain)) return true
  // A pseudo counts the mod wherever it is on the item.
  if (domains.includes('pseudo')) return true
  return domains.includes('explicit') && !['implicit', 'enchant', 'crafted', 'rune', 'scourge'].includes(domain)
}

// The listing's line is the searched stat: by its stat number when the listing names it, else by its wording.
function modMatches (stat: ListingStat, source: Extract<ColumnSource, { kind: 'mod' }>): boolean {
  if (!domainMatches(source.domains, stat.domain)) return false
  if (stat.id && source.ids.length) return source.ids.includes(stat.id)
  return source.refs.includes(stat.ref)
}

function sum (values: number[]): number | null {
  return values.length ? values.reduce((a, b) => a + b, 0) : null
}

/** This listing's number for a column, or null when it can't be read. */
export function listingStatValue (item: ListingItem | undefined, column: StatColumn, category: ItemCategory | undefined): number | null {
  if (!item) return null
  const { source } = column
  if (source.kind === 'property') return source.read(item) ?? null
  const stats = listingStats(item, category)
  // The trade site's own total, when the search asked for it.
  if (source.pseudoId) {
    const own = stats.find(stat => stat.pseudoId === source.pseudoId)
    if (own) return source.negated ? -own.value : own.value
  }
  // A swap pick: the search wants any one element at the roll, so show the best one, not a sum.
  if (source.kind === 'mod' && source.labels) {
    const best = bestPicked(stats, source)
    return best && (source.negated ? -best.value : best.value)
  }
  const total = source.kind === 'total'
    ? sum(stats.flatMap(stat => {
        const info = stat.domain === 'pseudo' ? undefined : source.stats.find(s => ruleStatMatches(s.ref, stat.ref))
        return info ? [stat.value * (info.multiplier ?? 1)] : []
      }))
    : sum(stats
        .filter(stat => modMatches(stat, source))
        .map(stat => stat.value))
  // A "reduced" filter shows its number as positive, so the listing's must match.
  return (total != null && source.negated) ? -total : total
}

// Each picked element's total on the listing (explicit and fractured add up), and the highest.
function bestPicked (stats: ListingStat[], source: Extract<ColumnSource, { kind: 'mod' }>): { ref: string, value: number } | null {
  let best: { ref: string, value: number } | null = null
  for (const ref of source.refs) {
    const value = sum(stats.filter(stat => stat.ref === ref && domainMatches(source.domains, stat.domain)).map(stat => stat.value))
    if (value != null && (best == null || value > best.value)) best = { ref, value }
  }
  return best
}

/** Which of a swap-picked row's keys the listing's number is for ("Cold"), or null. */
export function listingStatLabel (item: ListingItem | undefined, column: StatColumn, category: ItemCategory | undefined): string | null {
  const { source } = column
  if (!item || source.kind !== 'mod' || !source.labels) return null
  const best = bestPicked(listingStats(item, category), source)
  return best ? source.labels[best.ref] : null
}

export function formatStatValue (value: number | null, column: StatColumn): string {
  return value == null ? '–' : String(roundRoll(value, column.dp))
}

/** Where their number sits against yours. Neutral on purpose: higher isn't called good or bad. */
export interface StatTone {
  dir: 'higher' | 'lower'
  /** 0 to 1: how far from yours, full at {@link STAT_FULL_AT}. Fixed to yours, so it never shifts as listings load. */
  strength: number
}

/** A listing this far from yours, as a share of yours, gets full colour. Real listings for one search sit close together. */
export const STAT_FULL_AT = 0.05

export function statTone (value: number | null, column: StatColumn): StatTone | null {
  if (value == null || column.yours == null) return null
  // The filter's own rounding, or the same mods on a listing could look different.
  // `yours` went through it already, and a second pass can change the number.
  const diff = roundRoll(value, column.dp) - column.yours
  if (diff === 0) return null
  const share = column.yours === 0 ? 1 : Math.abs(diff) / Math.abs(column.yours)
  return {
    dir: diff > 0 ? 'higher' : 'lower',
    strength: Math.round(Math.min(1, share / STAT_FULL_AT) * 100) / 100
  }
}

const STAT_WIDTH = 50
const MORE_WIDTH = 22
const MIN_COLUMNS = 1
const DEFAULT_COLUMNS = 4

/** How many stat columns fit once the table's other columns have their room. */
export function statColumnsThatFit (tableWidth: number, otherColumnsWidth: number, textScale: number, total = 0): number {
  if (tableWidth <= 0) return DEFAULT_COLUMNS
  const fit = (reserved: number) => Math.floor((tableWidth - reserved * textScale) / (STAT_WIDTH * textScale))
  const all = fit(otherColumnsWidth)
  // Hiding any means room for the "+N" column as well.
  return Math.max(MIN_COLUMNS, total > all ? fit(otherColumnsWidth + MORE_WIDTH) : all)
}
