// PoE 2's own price check rows and chips (the PoE 2 price check picks, Dec
// 2026), added to the presets PoE 1's code builds. Loaded only for PoE 2
// (web/woke/game.ts registers it through ../poe2-hooks.ts).
//
// - The skill a sceptre, wand or staff grants, searched from its level up
//   (trade2's skill.* ids). Ticked on sceptres, at level 19 or more, or at the
//   skill's max level ("(Max Level 18)"). A unique that grants a levelled skill
//   gets an item level chip too (its skill level comes from item level).
// - Augmentable sockets: ticked when the item has more than its base can have
//   without corruption (two on two-handed weapons and body armour, else one).
// - Each row says which folding section it sits in (StatFilter.fold).
// - Spirit, augmentable (rune) sockets, a skill gem's support sockets, and the
//   socketed runes' and soul cores' lines (trade2's rune.* ids).
// - Desecrated and crafted mods marked, for their look and hover. They keep
//   searching as explicit: trade2's explicit ids find desecrated and crafted
//   copies too (checked live), desecrated.* and crafted.* only those.
// - Djinn Barya and Inscribed Ultimatum by area level, not item level.
// - Magic waystones get the waystone number rows a rare one has; no
//   suggested quality on waystones.
// - A Sanctified chip, on for a sanctified item.
// - Mageblood: the legacy rows give way to the Mageblood lookup (mageblood.ts).
import { CLIENT_STRINGS as _$, STAT_BY_MATCH_STR } from '@/assets/data'
import { ItemCategory, ItemRarity, type ParsedItem } from '@/parser'
import { ModifierType } from '@/parser/modifiers'
import { tryParseTranslation } from '@/parser/stat-translations'
import { calcPropBounds, propBase } from '@/parser/calc-q20'
import { TRIAL_ITEMS } from '@/parser/poe2/steps'
import { calculatedStatToFilter, createExactStatFilters, type FiltersCreationContext } from '../create-stat-filters'
import { createFilters } from '../create-item-filters'
import { propToFilter } from '../pseudo/item-property'
import { FilterTag, type FilterOrGroup, type FilterPreset, type InternalTradeId, type ItemFilters, type StatFilter } from '../interfaces'
import type { Poe2PriceRows, PresetOptions } from '../poe2-hooks'
import type { TradeRequest } from '../../trade/pathofexile-trade'
import { magebloodRequest, useMagebloodLookup } from './mageblood'

// trade2's stat groups our ModifierType has no name for.
const SKILL = 'skill' as ModifierType
const RUNE = 'rune' as ModifierType

export const TIPS = {
  skill: (name: string, level: number) => `The skill this base grants: ${name}, level ${level}. Searched at this level or higher.`,
  spirit: "Spirit: the base and its Spirit mods. Quality doesn't raise Spirit. Ticked only when mods raised it.",
  runeSockets: 'Augmentable sockets, for runes and soul cores.',
  extraSockets: (usual: number) => `More augmentable sockets than this base has without corruption (${usual}). Ticked for you.`,
  gemSockets: 'Support gem sockets on this skill gem.',
  rune: 'From a socketed rune or soul core. Searched as an augment.',
  desecrated: 'Desecrated modifier',
  crafted: 'Crafted modifier'
} as const

function ctxOf (item: ParsedItem, opts: PresetOptions): FiltersCreationContext {
  return { item, searchInRange: opts.searchStatRange, filters: [], groups: [], statsByType: [] }
}

// A number row searched from the item's own number up.
function numberRow (ctx: FiltersCreationContext, ref: string, tradeId: string, value: number, on: boolean, tip: string): StatFilter {
  const f = propToFilter({ ref, tradeId: tradeId as InternalTradeId, roll: { value, min: value, max: value }, sources: [], disabled: !on }, ctx)
  if (f.roll) { f.roll.min = value; f.roll.default.min = value }
  f.tip = tip
  return f
}

// "Level 17 Purity of Lightning" → a row "Grants Skill: Purity of Lightning",
// from level 17. A skill with no level (a spear's Spear Throw) has no row.
// The game can add the skill's cap: "Level 17 Eternal Screams (Max Level 18)".
const SKILL_LINE = /^Level (\d+) (.+?)(?: \(Max Level (\d+)\))?$/
// A granted skill this high is worth asking for on its own.
const HIGH_SKILL_LEVEL = 19
export function parseSkillLine (line: string): { name: string, level: number, max?: number } | null {
  const m = SKILL_LINE.exec(line)
  return m ? { name: m[2], level: Number(m[1]), max: m[3] ? Number(m[3]) : undefined } : null
}
export function skillRows (item: ParsedItem, ctx: FiltersCreationContext): StatFilter[] {
  const out: StatFilter[] = []
  for (const line of item.grantedSkills ?? []) {
    const skill = parseSkillLine(line)
    if (!skill) continue
    const { name, level, max } = skill
    const ids = STAT_BY_MATCH_STR(`${_$.GRANTS_SKILL ?? 'Grants Skill: '}Level # ${name}`)?.stat.trade.ids[SKILL]
    if (!ids?.length) continue
    const on = item.category === ItemCategory.Sceptre || level >= HIGH_SKILL_LEVEL || (max != null && level >= max)
    const f = numberRow(ctx, `Grants Skill: ${name}`, ids[0], level, on, TIPS.skill(name, level))
    f.tradeId = ids
    f.itemTip = name
    f.fold = 'skill'
    out.push(f)
  }
  return out
}

// What the socketed runes and soul cores give, one row a line, off.
export function runeRows (item: ParsedItem, opts: PresetOptions): StatFilter[] {
  const out: StatFilter[] = []
  for (const line of item.runeMods ?? []) {
    const parsed = tryParseTranslation({ string: line, unscalable: true }, RUNE, item.category)
    if (!parsed?.stat.trade.ids[RUNE]?.length) continue
    const modifier = { info: { type: RUNE, tags: [] }, stats: [parsed] }
    const f = calculatedStatToFilter({ stat: parsed.stat, type: RUNE, sources: [{ modifier, stat: parsed, contributes: parsed.roll }] }, opts.searchStatRange, item)
    f.tradeId = parsed.stat.trade.ids[RUNE]
    f.tag = FilterTag.Enchant
    f.origin = 'rune'
    f.tip = TIPS.rune
    f.disabled = true
    f.fold = 'rune'
    if (f.roll) { f.roll.min = f.roll.value; f.roll.default.min = f.roll.value }
    out.push(f)
  }
  return out
}

// The mods behind Spirit (PoE 2's refs, so no stat() check in PoE 1's data).
const SPIRIT_STATS = { flat: ['# to Spirit'], incr: ['#% increased Spirit'] }

// Spirit as the item shows it, with the usual search range. Quality doesn't
// raise Spirit in PoE 2, so there's no 20% quality step as armour has (Guy's
// Omen Sceptre read Spirit 100 and the row said 120). Every sceptre base has
// the same Spirit, so the row starts ticked only when Spirit mods raised it.
function spiritRow (item: ParsedItem, ctx: FiltersCreationContext): StatFilter {
  const { roll, sources } = calcPropBounds(item.spirit!, SPIRIT_STATS, item)
  // Raised: a Spirit mod, or a socketed rune or soul core (counted in the base
  // sum but not a source).
  const raised = sources.length > 0 || propBase(item.spirit!, SPIRIT_STATS, item) < item.spirit! - 0.5
  const f = propToFilter({ ref: 'Spirit: #', tradeId: 'item.spirit', roll, sources, disabled: item.category !== ItemCategory.Sceptre || !raised }, ctx)
  f.tip = TIPS.spirit
  return f
}

// `base`: the base item preset, which prices the base, so nothing its mods
// or socketed runes give (Spirit, rune lines) is a row there.
function topRows (item: ParsedItem, opts: PresetOptions, base: boolean): StatFilter[] {
  const ctx = ctxOf(item, opts)
  const rows: StatFilter[] = []
  if (item.spirit && !base) rows.push(spiritRow(item, ctx))
  if (item.runeSockets) {
    const extra = item.runeSockets > usualRuneSockets(item)
    const f = numberRow(ctx, 'Augmentable Sockets: #', 'item.rune_sockets', item.runeSockets, extra, TIPS.runeSockets)
    if (extra) f.tip = TIPS.extraSockets(usualRuneSockets(item))
    rows.push(f)
  }
  if (item.gemSockets) rows.push(numberRow(ctx, 'Gem Sockets: #', 'item.gem_sockets', item.gemSockets, false, TIPS.gemSockets))
  for (const f of rows) f.fold ??= 'item'
  rows.push(...skillRows(item, ctx))
  if (!base) rows.push(...runeRows(item, opts))
  return rows
}

// A ticked Spirit row already counts the Spirit mods: they start unticked,
// so the search doesn't narrow twice.
function untickSpiritMods (stats: FilterOrGroup[]) {
  const spirit = stats.find((s): s is StatFilter => !s.group && s.tradeId[0] === 'item.spirit')
  if (!spirit || spirit.disabled) return
  for (const s of stats) {
    if (!s.group && s !== spirit && (SPIRIT_STATS.flat.includes(s.statRef) || SPIRIT_STATS.incr.includes(s.statRef))) s.disabled = true
  }
}

// A row whose every mod is desecrated (or crafted) wears that look.
function markOrigins (stats: FilterOrGroup[]) {
  for (const row of stats) {
    for (const f of row.group ? row.stats : [row]) {
      if (f.origin || f.tag === FilterTag.Pseudo || f.tag === FilterTag.Property || !f.sources.length) continue
      const origin = f.sources[0].modifier.info.origin
      if (origin && f.sources.every(s => s.modifier.info.origin === origin)) f.origin = origin
    }
  }
}

// What a base can have without corruption: two on two-handed weapons and body
// armour, one on the rest. A corrupted extra socket goes past it.
const TWO_SOCKET_CLASSES = new Set<ItemCategory | undefined>([
  ItemCategory.TwoHandedAxe, ItemCategory.TwoHandedMace, ItemCategory.TwoHandedSword,
  ItemCategory.Staff, ItemCategory.Warstaff, ItemCategory.Talisman, ItemCategory.Bow, ItemCategory.Crossbow,
  ItemCategory.BodyArmour
])
export function usualRuneSockets (item: ParsedItem): number {
  return TWO_SOCKET_CLASSES.has(item.category) ? 2 : 1
}

// A unique whose granted skill has a level: its level comes from item level.
function grantsLevelledSkill (item: ParsedItem): boolean {
  return (item.grantedSkills ?? []).some(line => parseSkillLine(line) != null)
}

function tweakFilters (item: ParsedItem, filters: ItemFilters, base: boolean) {
  if (item.rarity === ItemRarity.Unique && item.itemLevel && !filters.itemLevel && grantsLevelledSkill(item)) {
    filters.itemLevel = { value: item.itemLevel, disabled: true }
  }
  // A waystone's quality isn't something to ask for.
  if (item.category === ItemCategory.Map && filters.quality?.suggested) delete filters.quality
  // Trial items: the area level is the item, not its item level.
  if (TRIAL_ITEMS.has(item.info.refName) && item.areaLevel) {
    if (filters.itemLevel) filters.itemLevel.disabled = true
    filters.areaLevel = { value: item.areaLevel, disabled: false }
  }
  // On, except on the base item preset, which prices the base.
  if (item.isSanctified) filters.sanctified = { disabled: base }
}

function presets (item: ParsedItem, out: { presets: FilterPreset[], active: string }, opts: PresetOptions) {
  let { presets, active } = out
  // A magic waystone's numbers, as a rare one's: its own preset, first.
  if (item.category === ItemCategory.Map && item.rarity === ItemRarity.Magic && item.waystone &&
    !presets.some(p => p.id === 'filters.preset_pseudo')) {
    const own: FilterPreset = {
      id: 'filters.preset_pseudo',
      filters: createFilters(item, { ...opts, exact: true }),
      stats: createExactStatFilters(item, item.statsByType, { ...opts, mode: 'props' })
    }
    presets = [own, ...presets]
    active = own.id
  }
  for (const preset of presets) {
    tweakFilters(item, preset.filters, preset.id === 'filters.preset_base_item')
    preset.stats = useMagebloodLookup(item, preset.filters, preset.stats)
    markOrigins(preset.stats)
    const rows = topRows(item, opts, preset.id === 'filters.preset_base_item')
    if (!rows.length) continue
    // Under the item's own properties.
    let at = 0
    while (at < preset.stats.length && !preset.stats[at].group && (preset.stats[at] as StatFilter).tag === FilterTag.Property) at++
    preset.stats.splice(at, 0, ...rows)
    untickSpiritMods(preset.stats)
  }
  return { presets, active }
}

type Groups = Record<string, { filters: Record<string, unknown> } | undefined>
function put (query: TradeRequest['query'], group: string, key: string, value: unknown) {
  const groups = (query.filters ??= {} as TradeRequest['query']['filters']) as unknown as Groups
  const g = groups[group] ??= { filters: {} }
  g.filters[key] = value
}

const ROW_FILTERS: Record<string, [group: string, key: string]> = {
  'item.spirit': ['equipment_filters', 'spirit'],
  'item.rune_sockets': ['equipment_filters', 'rune_sockets'],
  'item.gem_sockets': ['misc_filters', 'gem_sockets']
}

function request (query: TradeRequest['query'], filters: ItemFilters, stats: FilterOrGroup[]) {
  for (const stat of stats) {
    if (stat.group || stat.disabled || !stat.roll) continue
    const to = ROW_FILTERS[stat.tradeId[0]]
    if (!to) continue
    const { min, max } = stat.roll
    put(query, to[0], to[1], { min: typeof min === 'number' ? min : undefined, max: typeof max === 'number' ? max : undefined })
  }
  if (filters.sanctified && !filters.sanctified.disabled) put(query, 'misc_filters', 'sanctified', { option: 'true' })
  magebloodRequest(query, filters)
}

export const POE2_PRICE_ROWS: Poe2PriceRows = { presets, request }
