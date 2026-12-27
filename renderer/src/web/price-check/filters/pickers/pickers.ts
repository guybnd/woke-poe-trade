// Item pickers: items whose worth is in which of a short, known list they
// rolled get a picker in the price check in place of those rows, the way PoE
// 2's Mageblood has its lookup (poe2/mageblood.ts). A Thread of Hope's ring,
// an Impossible Escape's keystone, a Forbidden jewel's notable by class, a
// cluster jewel's notables from its enchant's pool, a Kulemak unique's mods
// from its own pool...
//
// This file is the search side, with no data loading, so tests and the
// request build use it alone: which items get which picker, which of their
// rows it stands in for, the picks it opens with, and the trade query.
// options.ts lists what each picker offers (game data, the tree, the pools);
// ItemPicker.vue is the box.
//
// A pick is a key: the trade filters it searches, "<id>" or "<id>#<option>",
// joined with "+" for a mod with several lines. The key alone builds the
// query, so the list of options never has to be loaded to search.
import type { ParsedItem } from '@/parser'
import type { Stat } from '@/assets/data'
import { ModifierMechanic, ModifierType } from '@/parser/modifiers'
import { FilterTag } from '../interfaces'
import type { FilterOrGroup, ItemFilters, PickerFilter, PickerKind } from '../interfaces'
import type { TradeRequest } from '../../trade/pathofexile-trade'

type Game = 'poe1' | 'poe2'

export interface PickerDef {
  kind: PickerKind
  /** The box's head line. */
  title: string
  games: readonly Game[]
  match: (item: ParsedItem, game: Game) => boolean
  /** The stat rows the picker stands in for: by ref, and whether the line is rolled
   *  (not one of the unique's fixed lines: Grip's Presence, the Lich's magnitudes). */
  rows: (ref: string, rolled: boolean) => boolean
  /** Most picks at once. */
  max: number
  /** chips: a short list, all on show. search: a long list behind a typed
   *  "Add" box, the picks listed above it. */
  look: 'chips' | 'search'
  /** At least N of the picks, not all of them: a count group. */
  count?: true
}

const named = (...names: string[]) => (item: ParsedItem) => names.includes(item.info.refName)

const CLUSTER_NOTABLE = /^1 Added Passive Skill is /
const FORBIDDEN = /^Allocates .+ if you have the matching modifier on Forbidden (Flame|Flesh)$/

export const PICKERS: readonly PickerDef[] = [
  {
    kind: 'ring',
    title: 'Ring',
    games: ['poe1', 'poe2'],
    match: (item) => hasRow(item, isRingRef),
    rows: ref => isRingRef(ref),
    max: 1,
    look: 'chips'
  },
  {
    kind: 'radius',
    title: 'Radius',
    games: ['poe2'],
    match: (item) => hasRow(item, ref => ref === 'Upgrades Radius to #'),
    rows: ref => ref === 'Upgrades Radius to #',
    max: 1,
    look: 'chips'
  },
  {
    kind: 'keystone',
    title: 'Keystone',
    games: ['poe1', 'poe2'],
    match: (item) => hasRow(item, isKeystoneRef),
    rows: isKeystoneRef,
    max: 1,
    look: 'search'
  },
  {
    kind: 'forbidden',
    title: 'Notable',
    games: ['poe1'],
    match: named('Forbidden Flame', 'Forbidden Flesh'),
    rows: ref => FORBIDDEN.test(ref),
    max: 1,
    look: 'search'
  },
  {
    kind: 'megalo',
    title: 'Notables',
    games: ['poe1', 'poe2'],
    match: named('Megalomaniac'),
    rows: ref => CLUSTER_NOTABLE.test(ref) || ref === 'Allocates #',
    max: 12,
    look: 'search'
  },
  {
    kind: 'cluster',
    title: 'Other notables it can have',
    games: ['poe1'],
    match: (item) => item.rarity !== 'Unique' && /^(Large|Medium) Cluster Jewel$/.test(item.info.refName),
    // The jewel's own notables stay rows (with their places on the jewel, and the
    // size and type picker's handling); "Adds # Passive Skills" keeps its tuned range.
    // The box offers the enchant's other notables: at least N of those you pick.
    rows: () => false,
    max: 12,
    look: 'chips',
    count: true
  },
  {
    kind: 'pale',
    title: 'Affinities',
    games: ['poe2'],
    match: named("Pale Sovereign's Demand"),
    rows: ref => /^Grants (Lesser|Moderate|Greater) .+ Affinity$/.test(ref),
    max: 3,
    look: 'search'
  },
  {
    kind: 'grip',
    title: 'Mods',
    games: ['poe2'],
    match: named('Grip of Kulemak'),
    rows: (_ref, explicit) => explicit,
    max: 4,
    look: 'search'
  },
  {
    kind: 'lich',
    title: 'Mods',
    games: ['poe2'],
    match: named('The Unborn Lich'),
    rows: (_ref, explicit) => explicit,
    max: 4,
    look: 'search'
  },
  {
    kind: 'cane',
    title: 'Unveiled mods',
    games: ['poe1'],
    match: named('Cane of Kulemak'),
    rows: (_ref, explicit) => explicit,
    max: 4,
    look: 'search'
  },
  {
    kind: 'prism',
    title: 'Skill',
    games: ['poe2'],
    match: named('Prism of Belief'),
    rows: ref => ref === '# to Level of all # Skills',
    max: 1,
    look: 'search'
  },
  {
    kind: 'auls',
    title: 'No reservation',
    games: ['poe1'],
    match: named("Aul's Uprising"),
    rows: ref => / has no Reservation$/.test(ref),
    max: 1,
    look: 'search'
  },
  {
    kind: 'split',
    title: 'Bonuses',
    games: ['poe1', 'poe2'],
    match: named('Split Personality'),
    rows: ref => SPLIT_REFS.includes(ref) || /^Can Allocate Passive Skills from the .+'s starting point$/.test(ref),
    max: 2,
    look: 'chips'
  },
  {
    kind: 'imbued',
    title: 'Imbued support',
    games: ['poe1'],
    match: (item) => Boolean(item.imbuedGem),
    rows: ref => /^Supported by Level 1 /.test(ref),
    max: 1,
    look: 'search'
  }
]

// PoE 1's Split Personality bonuses (the game's PerPointToClassStartUnique
// mods), as the trade site lists them.
export const SPLIT_REFS = ['+# to Strength', '+# to Dexterity', '+# to Intelligence', '+# to maximum Life', '+# to maximum Mana',
  '+# to maximum Energy Shield', '+# to Accuracy Rating', '+# to Armour', '+# to Evasion Rating']

export function isRingRef (ref: string) { return /^Only affects Passives in (.+ Ring|# Ring)$/.test(ref) }
export function isKeystoneRef (ref: string) { return /^Passive(s| Skills) in Radius of .+ can be Allocated\nwithout being connected to your tree/.test(ref) }

function hasRow (item: ParsedItem, test: (ref: string) => boolean) {
  return item.statsByType.some(c => test(c.stat.ref))
}

export function pickerOf (item: ParsedItem, game: Game): PickerDef | null {
  return PICKERS.find(p => p.games.includes(game) && p.match(item, game)) ?? null
}

// The trade kinds a picker searches, in the order they're tried.
const KINDS = ['explicit', 'enchant', 'imbued', 'pseudo', 'implicit', 'skill']
export function tradeId (stat: Stat): string | null {
  for (const k of KINDS) { const id = stat.trade.ids[k]?.[0]; if (id) return id }
  return null
}

export interface PickFilter { id: string, option?: number }

export function filterKey (f: PickFilter): string { return f.option != null ? `${f.id}#${f.option}` : f.id }
export function pickKey (filters: readonly PickFilter[]): string { return filters.map(filterKey).sort().join('+') }
export function keyFilters (key: string): PickFilter[] {
  return key.split('+').filter(Boolean).map(part => {
    const at = part.lastIndexOf('#')
    return at > 0 ? { id: part.slice(0, at), option: Number(part.slice(at + 1)) } : { id: part }
  })
}

/** A stat line's trade filter. An option stat (PoE 2's "# Ring") carries the
 *  option its line names. */
export function statFilter (stat: Stat, option: number | undefined): PickFilter | null {
  const id = tradeId(stat)
  if (!id) return null
  return stat.trade.option && typeof option === 'number' ? { id, option } : { id }
}

// PoE 2 lists a Megalomaniac's notables as enchants, not explicits (megalo/poe2/pool.ts).
const ALLOCATES = 'explicit.stat_2954116742'
// Armour, Evasion Rating and Critical Hit Chance list the local id first, which is only on armour
// and weapons themselves. Grip of Kulemak is a ring: its lines are the global ones.
const RING_IDS: Record<string, string> = {
  'explicit.stat_1062208444': 'explicit.stat_2866361420',
  'explicit.stat_124859000': 'explicit.stat_2106365538',
  'explicit.stat_2375316951': 'explicit.stat_587431675'
}
export function siteFilter (kind: PickerKind, f: PickFilter): PickFilter {
  if (kind === 'grip' && RING_IDS[f.id]) return { ...f, id: RING_IDS[f.id] }
  return kind === 'megalo' && f.id === ALLOCATES ? { ...f, id: 'enchant.stat_2954116742' } : f
}

/** The item's own picks: one per mod the picker stands in for. */
export function itemPicks (item: ParsedItem, def: PickerDef): string[] {
  const out: string[] = []
  for (const mod of item.newMods) {
    const filters: PickFilter[] = []
    for (const s of mod.stats) {
      if (mod.info.type === ModifierType.Implicit || !def.rows(s.stat.ref, isRolled(item, s.stat.ref, mod.info.generation != null || mod.info.mechanic === ModifierMechanic.Unveiled))) continue
      const f = statFilter(s.stat, s.translation.value ?? s.roll?.value)
      if (f) filters.push(siteFilter(def.kind, f))
    }
    if (filters.length) out.push(pickKey(filters))
  }
  return [...new Set(out)].slice(0, def.max)
}

/** The box as the price check opens it: the item's own picks. */
export function initPicker (item: ParsedItem, def: PickerDef, game: Game): PickerFilter {
  const picks = itemPicks(item, def)
  return {
    kind: def.kind,
    picks,
    must: def.kind === 'megalo' ? [...picks] : undefined,
    // A PoE 2 Megalomaniac can come with only two notables, a PoE 1 one always has 3.
    need: def.count ? 1 : (def.kind === 'megalo' && game === 'poe2') ? 2 : undefined,
    num: def.kind === 'prism' ? prismLevel(item) : undefined,
    disabled: false
  }
}

// A unique's line that isn't one of its fixed lines (the price check's own
// rule, create-stat-filters.ts): what a Kulemak picker stands in for.
// Without a fixed list (Cane of Kulemak), a prefix or suffix (an unveiled mod) is rolled.
function isRolled (item: ParsedItem, ref: string, affix: boolean): boolean {
  const fixed = item.info.unique?.fixedStats
  return fixed ? !fixed.includes(ref) : affix
}
// The rows a picker can take: the item's mods, never a pseudo total, an implicit or a property.
const NOT_ROWS: readonly string[] = [FilterTag.Pseudo, FilterTag.Implicit, FilterTag.Property]
const isRowTag = (tag: string) => !NOT_ROWS.includes(tag)

// "+3 to Level of all Shadow Extraction Skills": at least that level.
function prismLevel (item: ParsedItem): PickerFilter['num'] {
  const s = item.newMods.flatMap(m => m.stats).find(s => s.stat.ref === '# to Level of all # Skills')
  return { min: s?.roll?.value ?? '', max: '' }
}

/** Price check presets: the picker takes its rows' place. */
export function usePicker (item: ParsedItem, filters: ItemFilters, stats: FilterOrGroup[], game: Game): FilterOrGroup[] {
  const def = pickerOf(item, game)
  if (!def) return stats
  filters.picker = initPicker(item, def, game)
  return stats.filter(s => s.group || !(isRowTag(s.tag) && def.rows(s.statRef, isRolled(item, s.statRef, s.tag === FilterTag.Variant || s.tag === FilterTag.Unveiled))))
}

/** How many of a Megalomaniac's Wants must match. PoE 2: enough to make 2 (or 3)
 *  notables with the Must, and `choice` when both are possible. With two Musts,
 *  and in PoE 1, the Wants fill the slots the Musts leave of 3. */
export function megaloWants (f: PickerFilter): { left: number, choice: boolean } {
  const must = f.picks.filter(k => f.must?.includes(k)).length
  const want = f.picks.length - must
  const choice = f.need != null && must < 2 && f.picks.length > 2
  return { left: Math.max(0, Math.min((choice ? f.need! : 3) - must, want)), choice }
}

type StatGroup = TradeRequest['query']['stats'][number]
type Filter = StatGroup['filters'][number]

const toFilter = (f: PickFilter, extra?: { min?: number, max?: number }): Filter =>
  ({ id: f.id, value: { ...(f.option != null ? { option: f.option } : {}), ...extra }, disabled: false })

const num = (v: number | '' | undefined) => typeof v === 'number' && Number.isFinite(v) ? v : undefined

/** The picker's stat groups: picks in the And group (a pick with several
 *  lines needs all of them), or a count group for "at least N of these". */
export function pickerGroups (f: PickerFilter): { and: Filter[], groups: StatGroup[] } {
  const def = PICKERS.find(p => p.kind === f.kind)
  if (!def || f.disabled) return { and: [], groups: [] }
  const picks = f.picks.slice(0, def.max)
  const and: Filter[] = []
  const groups: StatGroup[] = []
  const level = f.kind === 'prism' && f.num ? { min: num(f.num.min), max: num(f.num.max) } : undefined
  if (f.kind === 'megalo') {
    const must = picks.filter(k => f.must?.includes(k))
    const want = picks.filter(k => !must.includes(k))
    for (const k of must) and.push(...keyFilters(k).map(x => toFilter(x)))
    const { left } = megaloWants({ ...f, picks })
    if (left > 0) groups.push({ type: 'count', value: { min: left }, filters: want.flatMap(k => keyFilters(k).map(x => toFilter(x))) })
  } else if (def.count) {
    const need = Math.max(1, Math.min(f.need ?? picks.length, picks.length))
    if (picks.length) groups.push({ type: 'count', value: { min: need }, filters: picks.flatMap(k => keyFilters(k).map(x => toFilter(x))) })
  } else {
    for (const k of picks) and.push(...keyFilters(k).map(x => toFilter(x, level)))
  }
  return { and, groups }
}

/** Into the request, beside the price check's own groups. */
export function pickerRequest (query: TradeRequest['query'], filters: ItemFilters) {
  if (!filters.picker) return
  const { and, groups } = pickerGroups(filters.picker)
  if (!and.length && !groups.length) return
  query.stats[0].filters.push(...and)
  query.stats.push(...groups)
}
