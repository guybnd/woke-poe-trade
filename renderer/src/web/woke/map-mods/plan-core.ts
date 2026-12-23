// What the T17 planner (planner.ts) and the PoE 2 waystone planner
// (poe2/planner.ts) share: "at least k of the ticked mods" as a stash search
// and as a trade search. Each game passes its own mod texts, trade stats and
// totals.
//
// The stash search can't count, but "at least k of n" is the same as: every
// group of n-k+1 of the mods holds one of them. Each group becomes one quoted
// term (`|` is OR inside a term, terms must all match), so k-of-n needs
// C(n, n-k+1) terms, which only fits for a handful of mods. The trade site
// counts by itself.
import { MAX_SEARCH_LENGTH } from './regex'

export interface PlanCoreRow { key: string, prefix: boolean }
export interface PlanCounts {
  // Ticked or unticked by hand.
  on?: string[]
  off?: string[]
  // At least this many ticked mods, of which `pre` prefixes and `suf` suffixes.
  need: number
  pre: number
  suf: number
}

export function toggled<S extends PlanCounts> (state: S, key: string, ticked: boolean): S {
  const on = (state.on ?? []).filter(k => k !== key)
  const off = (state.off ?? []).filter(k => k !== key)
  return { ...state, on: ticked ? on : [...on, key], off: ticked ? [...off, key] : off }
}

function combos<T> (arr: T[], k: number): T[][] {
  if (k === 0) return [[]]
  if (arr.length < k) return []
  const [head, ...rest] = arr
  return [...combos(rest, k - 1).map(c => [head, ...c]), ...combos(rest, k)]
}

// "At least k of these" as stash terms; null when there aren't k of them,
// 'too-many' when it would take more terms than could ever fit.
export function atLeastTerms (tokens: string[], k: number): string[] | null | 'too-many' {
  if (k <= 0) return []
  if (k > tokens.length) return null
  const size = tokens.length - k + 1
  if (size === tokens.length) return [`"${tokens.join('|')}"`]
  // Even 3-letter tokens: 20 terms of 3 are over 250 characters.
  if (binomial(tokens.length, size) > 20) return 'too-many'
  return combos(tokens, size).map(c => `"${c.join('|')}"`)
}

function binomial (n: number, k: number): number {
  let r = 1
  for (let i = 1; i <= k; i++) r = r * (n - k + i) / i
  return r
}

// Why the counts can't be met by the ticked mods, for both searches.
export function planProblem (rows: PlanCoreRow[], ticked: Set<string>, state: PlanCounts): string | null {
  const on = rows.filter(r => ticked.has(r.key))
  if (state.need > on.length) return `Tick at least ${state.need} mods.`
  const pre = on.filter(r => r.prefix).length
  if (state.pre > pre) return `Tick at least ${state.pre} prefixes (${pre} ticked).`
  const suf = on.length - pre
  if (state.suf > suf) return `Tick at least ${state.suf} suffixes (${suf} ticked).`
  return null
}

export interface PlanSearch {
  text: string
  length: number
  tooLong: boolean
  // Why there's no search.
  problem?: string
  tokens: Record<string, string>
  // The shortest text each mod was allowed: above the last length when there
  // was room for longer, safer text (less chance to hit a rare's random name).
  minToken: number
}

export interface StashPlan<R> {
  // Text that finds this mod and no other, at least this long; null for none.
  tokenOf: (row: R, minToken: number) => string | null
  // Token lengths to try, longest first: the safest text that still fits.
  lengths: number[]
  // The term for the item's own total, when one is asked for.
  totalTerm: string | null
  alsoAvoid: R[]
}

export function stashSearch<R extends PlanCoreRow> (rows: R[], ticked: Set<string>, state: PlanCounts, plan: StashPlan<R>): PlanSearch {
  let res: PlanSearch | null = null
  for (const len of plan.lengths) {
    res = stashSearchAt(len, rows, ticked, state, plan)
    if (res.problem || !res.tooLong) return res
  }
  return res!
}

function stashSearchAt<R extends PlanCoreRow> (minToken: number, rows: R[], ticked: Set<string>, state: PlanCounts, plan: StashPlan<R>): PlanSearch {
  const tokens: Record<string, string> = {}
  const none = (problem: string, tooLong = false): PlanSearch => ({ text: '', length: 0, tooLong, problem, tokens, minToken })
  const problem = planProblem(rows, ticked, state)
  if (problem) return none(problem)
  const tokenOf = (r: R): string | null => {
    const t = plan.tokenOf(r, minToken)
    if (t) tokens[r.key] = t
    return t
  }
  const on = rows.filter(r => ticked.has(r.key)).map(r => ({ r, t: tokenOf(r) }))
  const lost = on.filter(x => !x.t).map(x => x.r.key)
  if (lost.length) return none(`No stash search text for ${lost.join(', ')}. Untick it or use the trade search.`)
  const onTok = on as Array<{ r: R, t: string }>
  const terms: string[] = []
  for (const g of [
    atLeastTerms(onTok.map(x => x.t), state.need),
    atLeastTerms(onTok.filter(x => x.r.prefix).map(x => x.t), state.pre),
    atLeastTerms(onTok.filter(x => !x.r.prefix).map(x => x.t), state.suf)
  ]) {
    if (g === 'too-many') return none('Too many combinations for a stash search.', true)
    if (g) terms.push(...g)
  }
  const avoid = [...rows.filter(r => !ticked.has(r.key)), ...plan.alsoAvoid].map(tokenOf).filter((t): t is string => !!t)
  if (avoid.length) terms.push(`"!${[...new Set(avoid)].join('|')}"`)
  if (plan.totalTerm) terms.push(plan.totalTerm)
  const text = [...new Set(terms)].join(' ')
  return { text, length: text.length, tooLong: text.length > MAX_SEARCH_LENGTH, tokens, minToken }
}

// MAX filters the trade site takes in one search.
const MAX_TRADE_FILTERS = 35

export interface TradeStatGroup {
  type: string
  value?: { min: number }
  filters: Array<{ id: string, value?: { min: number } }>
}

// The trade search's stat groups; null when the counts can't be met
// (planProblem says why). `total`: the stat for the item's own total.
export function tradeStatGroups<R extends PlanCoreRow> (rows: R[], ticked: Set<string>, state: PlanCounts, { idOf, alsoAvoid, total }: {
  idOf: (row: R) => string | null
  alsoAvoid: R[]
  total?: { id: string, min: number } | null
}): TradeStatGroup[] | null {
  if (planProblem(rows, ticked, state)) return null
  const ids = (list: R[]) => [...new Set(list.map(idOf).filter((id): id is string => !!id))]
  const on = rows.filter(r => ticked.has(r.key))
  const stats: TradeStatGroup[] = []
  // The total and the avoided mods first, so the counts are what a long list cuts.
  if (total) stats.push({ type: 'and', filters: [{ id: total.id, value: { min: total.min } }] })
  const off = ids([...rows.filter(r => !ticked.has(r.key)), ...alsoAvoid])
  if (off.length) stats.push({ type: 'not', filters: off.map(id => ({ id })) })
  const count = (list: R[], min: number) => {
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
  return stats.filter(s => s.filters.length)
}
