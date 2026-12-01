// PoE 2 Map mods' Planner tab, as PoE 1's (../planner.ts) for waystones: pick
// a reward, tick the waystone mods that add it, say how many a waystone needs
// (and how many of them prefixes or suffixes), and get a stash search and a
// trade search for such waystones. Pure logic, no Vue; PoE 2 only.
//
// The stash search can't count: "at least k of n" becomes every group of
// n-k+1 of the mods holding one of them (PoE 1's atLeastTerms). The trade site
// counts by itself.
import { atLeastTerms } from '../planner'
import { MAX_SEARCH_LENGTH, atLeast, uniqueToken } from '../regex'
import type { ModRating } from '../rules'
import { POE2_TOOLTIP_LINES, atLeastAny } from './waystone-regex'
import { familyKey } from './waystone-rules'
import type { RewardKey, WaystoneFamily } from './waystone-rules'

// Monster effectiveness is a cost, not a goal.
export type Poe2PlanGoal = Exclude<RewardKey, 'effect'>
export const POE2_PLAN_GOALS: Poe2PlanGoal[] = ['rarity', 'pack', 'waystones', 'magicRare']

export interface Poe2PlannerState {
  goal: Poe2PlanGoal
  // Ticked or unticked by hand (first lines); the rest follow your ratings:
  // a mod rated Bad starts unticked.
  on?: string[]
  off?: string[]
  need: number
  pre: number
  suf: number
  // The waystone's own total for the goal ("Item Rarity: +80%"), 0 for none.
  total: number
  // Lowest waystone tier on the trade search, 0 for any.
  tier: number
}

export const DEFAULT_POE2_PLANNER: Poe2PlannerState = { goal: 'rarity', need: 2, pre: 0, suf: 0, total: 0, tier: 15 }

export function plannerState (saved: Partial<Poe2PlannerState> | undefined): Poe2PlannerState {
  const s = { ...DEFAULT_POE2_PLANNER, ...(saved && typeof saved === 'object' ? saved : {}) }
  return POE2_PLAN_GOALS.includes(s.goal) ? s : { ...s, goal: DEFAULT_POE2_PLANNER.goal }
}

export interface Poe2PlanRow {
  mod: WaystoneFamily
  key: string
  value: number
  prefix: boolean
  desecrated: boolean
}

// Mods that add a real share of the goal (half the best one's or more), best first.
export function poe2PlanRows (mods: WaystoneFamily[] | undefined, goal: Poe2PlanGoal): Poe2PlanRow[] {
  const rows = (mods ?? []).map(mod => ({
    mod,
    key: familyKey(mod),
    value: mod.rewards[goal] ?? 0,
    prefix: mod.kind === 'P',
    desecrated: mod.source === 'desecrated'
  })).filter(r => r.value > 0)
  const best = Math.max(0, ...rows.map(r => r.value))
  return rows.filter(r => r.value * 2 >= best).sort((a, b) => b.value - a.value || a.key.localeCompare(b.key))
}

// Mods the list leaves out that you rated Bad: the searches still avoid them.
export function poe2RatedAvoid (mods: WaystoneFamily[] | undefined, listed: Poe2PlanRow[], ratings: Record<string, ModRating>): Poe2PlanRow[] {
  const shown = new Set(listed.map(r => r.key))
  return (mods ?? []).filter(m => ratings[familyKey(m)] === 'deadly' && !shown.has(familyKey(m)))
    .map(mod => ({ mod, key: familyKey(mod), value: 0, prefix: mod.kind === 'P', desecrated: mod.source === 'desecrated' }))
}

// Ticked by hand, or not rated Bad. The default ticks (poe2Ticks) are fewer.
export function isTicked (row: Poe2PlanRow, state: Poe2PlannerState, ratings: Record<string, ModRating>): boolean {
  if (state.on?.includes(row.key)) return true
  if (state.off?.includes(row.key)) return false
  return ratings[row.key] !== 'deadly'
}

// A goal can have 20+ mods: all ticked, "2 of 26" is too many groups for a
// stash search. So only the best start ticked, at most this many and no more
// than the stash search fits; the rest are listed unticked and left out
// (neither counted nor avoided) until you tick or untick them.
export const POE2_DEFAULT_TICKS = 8

export interface Poe2Ticks {
  ticked: Set<string>
  // The rows the searches see: ticked ones, and unticked ones they avoid
  // (unticked by hand or rated Bad). Left-out rows aren't in it.
  searchRows: Poe2PlanRow[]
  // Listed but left out: unticked by default, not avoided.
  left: Set<string>
}

export function poe2Ticks (rows: Poe2PlanRow[], state: Poe2PlannerState, ratings: Record<string, ModRating>, universe: string[], alsoAvoid: Poe2PlanRow[] = []): Poe2Ticks {
  const hand = (r: Poe2PlanRow) => !!(state.on?.includes(r.key) || state.off?.includes(r.key))
  const avoided = rows.filter(r => !isTicked(r, state, ratings))
  const byHand = rows.filter(r => hand(r) && isTicked(r, state, ratings))
  const free = rows.filter(r => !hand(r) && isTicked(r, state, ratings))
  const at = (n: number): Poe2Ticks => {
    const on = new Set([...byHand, ...free.slice(0, n)].map(r => r.key))
    return {
      ticked: on,
      searchRows: rows.filter(r => on.has(r.key) || avoided.includes(r)),
      left: new Set(free.slice(n).map(r => r.key))
    }
  }
  const most = Math.min(POE2_DEFAULT_TICKS, free.length)
  for (let n = most; n >= 0; n--) {
    const t = at(n)
    const s = poe2PlanStashSearch(t.searchRows, t.ticked, state, universe, alsoAvoid)
    if (!s.problem && !s.tooLong) return t
  }
  return at(most)
}

export function toggled (state: Poe2PlannerState, key: string, ticked: boolean): Poe2PlannerState {
  const on = (state.on ?? []).filter(k => k !== key)
  const off = (state.off ?? []).filter(k => k !== key)
  return { ...state, on: ticked ? on : [...on, key], off: ticked ? [...off, key] : off }
}

export function poe2PlanProblem (rows: Poe2PlanRow[], ticked: Set<string>, state: Poe2PlannerState): string | null {
  const on = rows.filter(r => ticked.has(r.key))
  if (state.need > on.length) return `Tick at least ${state.need} mods.`
  const pre = on.filter(r => r.prefix).length
  if (state.pre > pre) return `Tick at least ${state.pre} prefixes (${pre} ticked).`
  const suf = on.length - pre
  if (state.suf > suf) return `Tick at least ${state.suf} suffixes (${suf} ticked).`
  return null
}

// The tooltip line each goal's total is on ("Item Rarity: +80%"). Monster
// Rarity is "Monster Rarity: +23%" on 0.5 waystones; older copies had "Magic
// Monsters" and "Rare Monsters" lines, and the rare one stands in for it.
const TOTAL_PREFIX: Partial<Record<Poe2PlanGoal, string>> = {
  rarity: 'em rarity: \\+',
  pack: 'ck size: \\+',
  waystones: 'op chance: \\+',
  magicRare: '(ster rarity|re monsters): \\+'
}
export const hasTotal = (goal: Poe2PlanGoal) => goal in TOTAL_PREFIX

export interface Poe2PlanSearch {
  text: string
  length: number
  tooLong: boolean
  problem?: string
  tokens: Record<string, string>
}

const TOKEN_LENGTHS = [6, 5, 4]

// `universe`: every waystone mod's lines (one string per mod, lines joined by \n).
export function poe2PlanStashSearch (rows: Poe2PlanRow[], ticked: Set<string>, state: Poe2PlannerState, universe: string[], alsoAvoid: Poe2PlanRow[] = []): Poe2PlanSearch {
  let res: Poe2PlanSearch | null = null
  for (const len of TOKEN_LENGTHS) {
    res = stashSearchAt(len, rows, ticked, state, universe, alsoAvoid)
    if (res.problem || !res.tooLong) return res
  }
  return res!
}

function stashSearchAt (minToken: number, rows: Poe2PlanRow[], ticked: Set<string>, state: Poe2PlannerState, universe: string[], alsoAvoid: Poe2PlanRow[]): Poe2PlanSearch {
  const tokens: Record<string, string> = {}
  const none = (problem: string, tooLong = false): Poe2PlanSearch => ({ text: '', length: 0, tooLong, problem, tokens })
  const problem = poe2PlanProblem(rows, ticked, state)
  if (problem) return none(problem)
  const tokenOf = (r: Poe2PlanRow): string | null => {
    const mine = r.mod.lines.join('\n').toLowerCase()
    const others = universe.filter(u => u.toLowerCase() !== mine)
    // A line another mod shows too ("Area contains # additional Abysses" is a
    // mod of its own and a line of the Abyssal one) can't stand for this mod.
    const shared = new Set(others.flatMap(o => o.toLowerCase().split('\n')))
    const own = r.mod.lines.filter(l => !shared.has(l.toLowerCase()))
    const t = uniqueToken((own.length ? own : r.mod.lines).join('\n'), [...others, ...POE2_TOOLTIP_LINES], minToken)
    if (t) tokens[r.key] = t
    return t
  }
  const on = rows.filter(r => ticked.has(r.key)).map(r => ({ r, t: tokenOf(r) }))
  const lost = on.filter(x => !x.t).map(x => x.r.key)
  if (lost.length) return none(`No stash search text for ${lost.join(', ')}. Untick it or use the trade search.`)
  const onTok = on as Array<{ r: Poe2PlanRow, t: string }>
  const terms: string[] = []
  for (const g of [
    atLeastTerms(onTok.map(x => x.t), state.need),
    atLeastTerms(onTok.filter(x => x.r.prefix).map(x => x.t), state.pre),
    atLeastTerms(onTok.filter(x => !x.r.prefix).map(x => x.t), state.suf)
  ]) {
    if (g === 'too-many') return none('Too many combinations for a stash search.', true)
    if (g) terms.push(...g)
  }
  const avoid = [...rows.filter(r => !ticked.has(r.key)), ...alsoAvoid].map(tokenOf).filter((t): t is string => !!t)
  if (avoid.length) terms.push(`"!${[...new Set(avoid)].join('|')}"`)
  const prefix = TOTAL_PREFIX[state.goal]
  // Waystone Drop Chance can pass 999%.
  if (state.total > 0 && prefix) terms.push(`"${prefix}${state.goal === 'waystones' ? atLeastAny(state.total) : atLeast(state.total)}%"`)
  const text = [...new Set(terms)].join(' ')
  return { text, length: text.length, tooLong: text.length > MAX_SEARCH_LENGTH, tokens }
}

// PoE 2 trade's waystone filters for each goal's total.
// The site's "Monster Rarity" is map_rare_monsters, as in the price check.
const TOTAL_FILTER: Partial<Record<Poe2PlanGoal, string>> = { rarity: 'map_iir', pack: 'map_packsize', waystones: 'map_bonus', magicRare: 'map_rare_monsters' }
const MAX_TRADE_FILTERS = 35

// A mod's trade stat: `statOf` reads PoE 2's stat data ("explicit.stat_…", or
// the desecrated one for a desecrated mod). null when the data lacks it.
export type StatOf = (mod: WaystoneFamily) => string | null

// The texts to look a mod's stat up by, best first: all its lines (a two-line
// stat's matcher holds both), its first line, then with its lowest roll for
// each # (a stat written with fixed numbers, "for 3 out of every 10 seconds").
export function statLookups (mod: WaystoneFamily): string[] {
  const out = [mod.lines.join('\n'), mod.lines[0]]
  const rolls = mod.tiers?.[0]
  if (rolls?.length) {
    const fill = (t: string) => { let i = 0; return t.replace(/#/g, () => String(rolls[Math.min(i++, rolls.length - 1)][0])) }
    out.push(fill(mod.lines.join('\n')), fill(mod.lines[0]))
  }
  return [...new Set(out)]
}

// Ticked mods the trade search can't name (no stat in the trade data): it
// leaves them out, so the counts there are of the rest.
export function noTradeStat (rows: Poe2PlanRow[], ticked: Set<string>, statOf: StatOf): string[] {
  return rows.filter(r => ticked.has(r.key) && !statOf(r.mod)).map(r => r.key)
}

// null when the counts can't be met (poe2PlanProblem says why).
export function poe2PlanTradeQuery (rows: Poe2PlanRow[], ticked: Set<string>, state: Poe2PlannerState, statOf: StatOf, alsoAvoid: Poe2PlanRow[] = []) {
  if (poe2PlanProblem(rows, ticked, state)) return null
  const ids = (list: Poe2PlanRow[]) => [...new Set(list.map(r => statOf(r.mod)).filter((id): id is string => !!id))]
  const on = rows.filter(r => ticked.has(r.key))
  const stats: Array<{ type: string, value?: { min: number }, filters: Array<{ id: string }> }> = []
  const off = ids([...rows.filter(r => !ticked.has(r.key)), ...alsoAvoid])
  if (off.length) stats.push({ type: 'not', filters: off.map(id => ({ id })) })
  const count = (list: Poe2PlanRow[], min: number) => {
    const f = ids(list)
    if (min > 0 && f.length) stats.push({ type: 'count', value: { min }, filters: f.map(id => ({ id })) })
  }
  count(on, state.need)
  count(on.filter(r => r.prefix), state.pre)
  count(on.filter(r => !r.prefix), state.suf)
  let used = 0
  for (const s of stats) {
    s.filters = s.filters.slice(0, Math.max(0, MAX_TRADE_FILTERS - used))
    used += s.filters.length
    if (s.value) s.value.min = Math.min(s.value.min, s.filters.length)
  }
  const total = TOTAL_FILTER[state.goal]
  const mapFilters: Record<string, { min: number, max?: number }> = {}
  if (state.tier > 0) mapFilters.map_tier = { min: state.tier }
  if (state.total > 0 && total) mapFilters[total] = { min: state.total }
  return {
    filters: {
      type_filters: { filters: { category: { option: 'map.waystone' } } },
      ...(Object.keys(mapFilters).length ? { map_filters: { filters: mapFilters } } : {})
    },
    stats: stats.filter(s => s.filters.length)
  }
}
