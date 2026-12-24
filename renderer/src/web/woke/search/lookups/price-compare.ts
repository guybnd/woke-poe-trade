// Two price answers in Ctrl+Space, PoE 1 and PoE 2:
//   "mageblood history": today's price, yesterday's and a week ago, from
//     poe.ninja's trend (the three points the saved prices keep).
//   "mageblood vs headhunter": two items side by side: price, base, level,
//     and for uniques their mod lines, the ones they share lined up.
// Plain functions over the saved prices and a unique's lines.
import { changeSince } from '../search'
import { withoutRunicBases } from '../../shared/price-row'
import type { PriceItem } from '../../market/types'
import type { Lookup, LookupContext, LookupRow, LookupTableRow } from './types'

const norm = (s: string) => s.trim().toLowerCase().replace(/\s+/g, ' ')

/** The saved price row a typed name means: the exact name, else the only one it starts. Cheapest variant. */
export function priceRowOf (items: readonly PriceItem[], typed: string): PriceItem | null {
  const q = norm(typed)
  if (q.length < 3) return null
  const live = items.filter(i => i.chaos > 0 && !i.held)
  const exact = live.filter(i => i.name.toLowerCase() === q)
  const pool = exact.length ? exact : live.filter(i => i.name.toLowerCase().startsWith(q))
  if (!pool.length || new Set(pool.map(i => i.name)).size > 1) return null
  // The plain row when there is one ('' variant), else the cheapest.
  return pool.find(i => i.variant === '') ?? [...pool].sort((a, b) => a.chaos - b.chaos)[0]
}

// changeSince gives a fraction: 0.13 is up 13%.
const pctText = (f: number | null) => {
  if (f == null) return ''
  const n = Math.round(f * 100)
  return n > 0 ? `up ${n}%` : n < 0 ? `down ${-n}%` : 'flat'
}

export const priceHistoryLookup: Lookup = (query, ctx) => {
  const m = /^(?:(.+?) (?:history|price history|trend|this week)|(?:history|price history|trend)(?: of)? (.+))$/.exec(norm(query))
  if (!m) return []
  const row = priceRowOf(ctx.items, m[1] ?? m[2])
  if (!row) return []
  const week = changeSince(row.chaos, row.d7)
  const day = changeSince(row.chaos, row.d1)
  const item = { name: row.name, ...row.variant ? { variant: row.variant } : {} }
  const rows: LookupRow[] = [
    { label: 'Today', item, chaos: row.chaos },
    ...row.d1 != null ? [{ label: 'Yesterday', chaos: row.d1, note: pctText(day) }] : [],
    ...row.d7 != null ? [{ label: 'A week ago', chaos: row.d7, note: pctText(week) }] : []
  ]
  return [{
    id: `history:${row.name}:${row.variant}`,
    group: 'Answer',
    name: `${row.name}, this week`,
    sub: week != null ? `week: ${pctText(week)}` : 'no week yet',
    icon: 'fas fa-chart-line',
    tip: { name: row.name },
    sections: [
      { rows },
      ...row.d7 == null ? [{ text: ['poe.ninja has no week of prices for it yet.'] }] : []
    ],
    actions: []
  }]
}

export interface CompareFacts { base?: string, level?: number, lines: string[] }

// "+(40-66) to Strength" and "+50 to Strength" line up.
const wording = (line: string) => line.toLowerCase().replace(/\+?\(-?[\d.]+--?[\d.]+\)|[+-]?\d+(?:\.\d+)?/g, '#')

/** Mod lines of two items in rows: shared wordings first, then each one's own. */
export function lineUp (a: readonly string[], b: readonly string[]): Array<[string, string]> {
  const rest = [...b]
  const shared: Array<[string, string]> = []
  const onlyA: Array<[string, string]> = []
  for (const l of a) {
    const i = rest.findIndex(r => wording(r) === wording(l))
    if (i >= 0) shared.push([l, rest.splice(i, 1)[0]])
    else onlyA.push([l, ''])
  }
  return [...shared, ...onlyA, ...rest.map((l): [string, string] => ['', l])]
}

// A unique poe.ninja prices by version (Mageblood's flasks) reads as the range
// its result row shows, not as its cheapest version.
function priceSpan (ctx: LookupContext, name: string): { chaos: number | null, high?: number } {
  const all = withoutRunicBases(ctx.items.filter(i => i.name === name && i.chaos > 0 && !i.held)).map(i => i.chaos)
  if (!all.length) return { chaos: ctx.price(name) }
  const [low, high] = [Math.min(...all), Math.max(...all)]
  return high > low ? { chaos: low, high } : { chaos: low }
}

export function compareLookup (factsOf: (name: string) => CompareFacts | null, namesOf: (typed: string) => string | null): Lookup {
  return (query, ctx) => {
    const m = /^(.+?) (?:vs\.?|versus) (.+)$/.exec(norm(query))
    if (!m) return []
    const resolve = (typed: string) => priceRowOf(ctx.items, typed)?.name ?? namesOf(typed)
    const [a, b] = [resolve(m[1]), resolve(m[2])]
    if (!a || !b || a === b) return []
    const [fa, fb] = [factsOf(a), factsOf(b)]
    const note = (f: CompareFacts | null) => [f?.base, f?.level ? `level ${f.level}` : ''].filter(Boolean).join(' · ') || undefined
    const priced: LookupRow[] = [a, b].map((n, k) => ({ label: n, item: { name: n }, ...priceSpan(ctx, n), note: note(k ? fb : fa) }))
    const lines = lineUp(fa?.lines ?? [], fb?.lines ?? [])
    const shared = lines.filter(([x, y]) => x && y).length
    const rows: LookupTableRow[] = [
      { cells: [{ text: '', items: [{ name: a, label: a }] }, { text: '', items: [{ name: b, label: b }] }] },
      ...lines.map(([x, y]) => ({ cells: [x || '—', y || '—'] }))
    ]
    return [{
      id: `compare:${a}:${b}`,
      group: 'Answer',
      name: `${a} vs ${b}`,
      sub: priced.every(r => r.chaos != null) ? 'both priced' : 'price where poe.ninja has one',
      icon: 'fas fa-scale-balanced',
      sections: [
        { label: 'Price', rows: priced },
        ...lines.length ? [{ label: shared ? `Mods · ${shared} alike, lined up` : 'Mods', table: { head: ['', ''], rows } }] : []
      ],
      actions: []
    }]
  }
}

export interface CompareData { facts: (name: string) => CompareFacts | null, name: (typed: string) => string | null }

export type Poe1Unique = { b?: string, v?: Array<{ l?: number, i?: string[], e?: string[] }> }
export type Poe2Unique = { base?: string, level?: number, implicit?: string[], explicit?: string[], removed?: unknown }

/** Pure, for tests. `shown`: PoE 2's lines as they're read (ui/tooltip/poe2/hidden-lines.ts). */
export function compareData (poe1: Record<string, Poe1Unique> | null, poe2: Record<string, Poe2Unique> | null, shown: (lines: readonly string[] | undefined) => string[] = l => [...l ?? []]): CompareData {
  const facts = new Map<string, CompareFacts>()
  for (const [n, u] of Object.entries(poe1 ?? {})) {
    // The first variant that lists lines (Mageblood's "5 Flasks" lists none).
    const v = u.v?.find(x => x.i?.length || x.e?.length) ?? u.v?.[0]
    facts.set(n, { base: u.b, level: v?.l, lines: [...v?.i ?? [], ...v?.e ?? []].flatMap(l => l.split('\n')) })
  }
  for (const [n, u] of Object.entries(poe2 ?? {})) {
    if (u.removed) continue
    facts.set(n, { base: u.base, level: u.level, lines: [...shown(u.implicit), ...shown(u.explicit)] })
  }
  const lower = new Map([...facts.keys()].map(n => [n.toLowerCase(), n]))
  return {
    facts: n => facts.get(n) ?? null,
    name: typed => {
      const q = typed.trim().toLowerCase()
      if (q.length < 3) return null
      const exact = lower.get(q)
      if (exact) return exact
      const starts = [...lower].filter(([l]) => l.startsWith(q))
      return starts.length === 1 ? starts[0][1] : null
    }
  }
}
