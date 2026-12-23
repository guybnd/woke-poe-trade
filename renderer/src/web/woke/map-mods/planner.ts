// Map mods' Planner tab: pick a bonus, tick the T17 mods that give it, say how
// many a map needs (and how many of them prefixes or suffixes), and get a stash
// search and a trade search for such maps.
// The counting itself is plan-core.ts, shared with PoE 2's waystone planner.
import { STATS_ITERATOR } from '@/assets/data'
import { bonusOf } from './bonuses'
import type { BonusKey, MapBonusData, MapBonusMod } from './bonuses'
import { stashSearch, tradeStatGroups } from './plan-core'
import type { PlanSearch } from './plan-core'
import { MIN_PREFIX, TOOLTIP_LINES, atLeast, uniqueToken } from './regex'
import type { MinStat } from './regex'
import type { ModRating } from './rules'

export { atLeastTerms, planProblem, toggled } from './plan-core'
export type { PlanSearch } from './plan-core'

// Only T17 mods give the more-X bonuses. Pack size comes with every mod, but a
// few T17 mods give 17-20% against the usual 5%, so it's a goal too; Atlas Drops
// and rarity barely differ, so they're columns only.
export type PlanGoal = 'currency' | 'maps' | 'threads' | 'p'
export const PLAN_GOALS: PlanGoal[] = ['currency', 'maps', 'threads', 'p']

export interface PlannerState {
  goal: PlanGoal
  // Picked on the Planner; until then the goal follows the farming goal (goal.ts).
  goalPicked?: boolean
  // Mods (by affix name) ticked or unticked by hand; the rest follow your
  // ratings: a mod with a line rated avoid starts unticked.
  on?: string[]
  off?: string[]
  // A map needs at least this many ticked mods, of which at least `pre`
  // prefixes and `suf` suffixes.
  need: number
  pre: number
  suf: number
  // The map's own total for the goal ("More Currency: +100%"), 0 for none.
  total: number
}

export const DEFAULT_PLANNER: PlannerState = { goal: 'currency', need: 2, pre: 0, suf: 0, total: 0 }

// The map property line each goal's total is on.
export const GOAL_MIN: Record<PlanGoal, MinStat> = { currency: 'currency', maps: 'maps', threads: 'scarabs', p: 'packSize' }
// The trade site's filter for that total.
const GOAL_TRADE: Record<Exclude<PlanGoal, 'p'>, string> = {
  currency: 'pseudo.pseudo_map_more_currency_drops',
  maps: 'pseudo.pseudo_map_more_map_drops',
  threads: 'pseudo.pseudo_map_more_scarab_drops'
}

export interface PlanRow {
  mod: MapBonusMod
  key: string
  // The mod's lines as Map mods lists them (this language), one per stat.
  matchers: string[]
  // Every wording of those stats ("reduced" for "increased" too).
  wordings: string[]
  // The trade site's stat for its first line.
  tradeId: string | null
  value: number
  prefix: boolean
}

let byRef: Map<string, { matchers: string[], all: string[], tradeId: string | null }> | null = null
function statsOf (ref: string) {
  // Built once the stat data is in (an empty map would stick).
  if (!byRef?.size) {
    byRef = new Map()
    for (const stat of STATS_ITERATOR('AreaMods')) {
      if (!stat.fromAreaMods) continue
      byRef.set(stat.ref, {
        matchers: stat.matchers.filter(m => !m.negate).map(m => m.string),
        all: stat.matchers.map(m => m.string),
        tradeId: stat.trade?.ids?.explicit?.[0] ?? null
      })
    }
  }
  return byRef.get(ref)
}

// T17 mods that give a real share of the goal (half the best one's or more:
// for pack size, the 17-20% ones, not the 5% every mod gives), best first.
export function planRows (data: MapBonusData | null, goal: PlanGoal): PlanRow[] {
  const rows = t17Rows(data, goal).filter(r => r.value > 0)
  const best = Math.max(0, ...rows.map(r => r.value))
  return rows.filter(r => r.value * 2 >= best).sort((a, b) => b.value - a.value || a.key.localeCompare(b.key))
}

// T17 mods the list leaves out that you rated avoid in Maps: the searches
// still avoid them.
export function ratedAvoid (data: MapBonusData | null, listed: PlanRow[], ratings: Record<string, ModRating>): PlanRow[] {
  const shown = new Set(listed.map(r => r.key))
  return t17Rows(data, 'currency').filter(r => !shown.has(r.key) && r.wordings.some(m => ratings[m] === 'deadly'))
}

function t17Rows (data: MapBonusData | null, goal: PlanGoal): PlanRow[] {
  if (!data) return []
  const rows: PlanRow[] = []
  for (const mod of data.mods) {
    if (!mod.t.includes('t17')) continue
    const value = bonusOf(mod, goal as BonusKey)
    const stats = mod.refs.map(statsOf)
    // The wording the mod rolls: Diluted is "less effect of Flasks", not "more".
    const matchers = stats.map(s => s?.all.find(w => mod.lines.some(l => sameWording(w, l))) ?? s?.matchers[0]).filter((m): m is string => !!m)
    if (!matchers.length) continue
    rows.push({ mod, key: mod.n, matchers, wordings: stats.flatMap(s => s?.all ?? []), tradeId: stats[0]?.tradeId ?? null, value, prefix: mod.g === 1 })
  }
  return rows
}

// "Players have (25-30)% less Defences" reads as "Players have #% less Defences".
export function sameWording (wording: string, line: string): boolean {
  const canon = (t: string) => t.toLowerCase().replace(/[+-]?\([0-9.]+-[0-9.]+\)|[+-]?[0-9.#]+/g, '#')
  return canon(wording) === canon(line)
}

// Other lines a T17 map's tooltip can show besides its T17 mods: its
// corruption implicits (poedb, 3.30).
const T17_OTHER_LINES = [
  'Area contains # additional guarded Exquisite Vaal Vessels',
  'Unique Monsters drop Corrupted Items',
  "Players' Vaal Skills do not apply Soul Gain Prevention",
  'Atlas Passives have #% increased Effect on Area',
  'Area is affected by # additional random Unallocated Notable Atlas Passives'
]

// What a T17 map's search must not match by mistake. Only T17 mods roll on T17
// maps (the game files: regular map mods have spawn weight 0 for uber_tier_map), so the
// tokens need only differ from those, which makes them much shorter than
// tokens unique among every map mod.
export function planUniverse (data: MapBonusData | null): string[] {
  if (!data) return []
  const out = new Set<string>(T17_OTHER_LINES)
  for (const mod of data.mods) {
    if (!mod.t.includes('t17')) continue
    for (const ref of mod.refs) for (const m of statsOf(ref)?.all ?? []) out.add(m)
  }
  return [...out]
}

export function isTicked (row: PlanRow, state: PlannerState, ratings: Record<string, ModRating>): boolean {
  if (state.on?.includes(row.key)) return true
  if (state.off?.includes(row.key)) return false
  return !row.wordings.some(m => ratings[m] === 'deadly')
}

// Longest-first: the safest text that still fits.
const TOKEN_LENGTHS = [6, 5, 4, 3]

// `universe`: every line a T17 map can show, `extra`: other tooltip text (map names).
export function planStashSearch (rows: PlanRow[], ticked: Set<string>, state: PlannerState, universe: string[], extra: string[], alsoAvoid: PlanRow[] = []): PlanSearch {
  const tokenOf = (r: PlanRow, minToken: number): string | null => {
    const mine = new Set([...r.matchers, ...r.wordings].map(m => m.toLowerCase()))
    const others = [...universe.filter(u => !mine.has(u.toLowerCase())), ...TOOLTIP_LINES, ...extra]
    // The first line that has a token of its own stands for the mod.
    for (const m of r.matchers) {
      const t = uniqueToken(m, others, minToken)
      if (t) return t
    }
    return null
  }
  const totalTerm = state.total > 0 ? `"${MIN_PREFIX[GOAL_MIN[state.goal]]}${atLeast(state.total)}%"` : null
  return stashSearch(rows, ticked, state, { tokenOf, lengths: TOKEN_LENGTHS, totalTerm, alsoAvoid })
}

// null when the counts can't be met (planProblem says why).
export function planTradeQuery (rows: PlanRow[], ticked: Set<string>, state: PlannerState, alsoAvoid: PlanRow[] = []) {
  // Pack size is a map filter on the site, the more-X totals are stats.
  const goalStat = state.goal === 'p' ? null : GOAL_TRADE[state.goal]
  const stats = tradeStatGroups(rows, ticked, state, {
    idOf: r => r.tradeId,
    alsoAvoid,
    total: state.total > 0 && goalStat ? { id: goalStat, min: state.total } : null
  })
  if (!stats) return null
  return {
    filters: {
      type_filters: { filters: { category: { option: 'map' } } },
      map_filters: {
        filters: {
          map_tier: { min: 17, max: 17 },
          ...(state.goal === 'p' && state.total > 0 ? { map_packsize: { min: state.total } } : {})
        }
      }
    },
    stats
  }
}
