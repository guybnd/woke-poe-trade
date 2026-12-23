// PoE 2 Net worth (pick A, 2026-12-17): the synced public tabs (poe2-stash.ts)
// as PoE 1's window shows a stash: item table lines, value by kind, and the
// per-sync history (main's poe2-stash-history.ts) for the chart, Per hour and
// Since last sync. Pure: no Vue, no requests.
import type { Category } from '../shared/price-trust'
import type { ValuedLine } from './valuation'
import type { SeriesPoint } from './ledger'
import { priceRatio } from './inflation'
import type { ReadPoint } from './play-time'
import type { Poe2StashItem } from './poe2-stash'

// ---------- what kind of item ----------

// The art's path inside a poecdn icon URL (".../gen/image/<base64 json>/..."):
// "2DItems/Currency/Runes/StrengthRune". '' when it can't be read.
export function iconPath (icon: string | undefined): string {
  const m = /\/gen\/image\/([^/]+)\//.exec(icon ?? '')
  if (!m) return ''
  try {
    const s = m[1].replace(/-/g, '+').replace(/_/g, '/')
    const json = typeof atob === 'function' ? atob(s) : Buffer.from(s, 'base64').toString('binary')
    const f = /"f":"([^"]+)"/.exec(json)
    return f ? f[1] : ''
  } catch {
    return ''
  }
}

// Where it is: the kinds a PoE 2 stash holds, most of them currency to the
// trade site (runes, essences, soul cores...), told apart by their art.
const KIND_RULES: Array<[RegExp, string]> = [
  [/\/Runes\/|SoulCore|Talisman/i, 'Runes'],
  [/\/Essence\//i, 'Essences'],
  [/PrecursorTablet/i, 'Tablets'],
  [/\/Abyss\//i, 'Abyss'],
  [/Expedition/i, 'Expedition'],
  [/\/Breach\//i, 'Breach'],
  [/Distilled|Delirium/i, 'Delirium'],
  [/Ritual|Omen/i, 'Ritual'],
  [/Sanctum|Ultimatum|Barya/i, 'Trials']
]
const CATEGORY_KINDS: Record<string, string> = {
  'weapon': 'Gear', 'armour': 'Gear', 'accessory': 'Gear', 'flask': 'Gear', 'jewel': 'Jewels', 'gem': 'Gems', 'map': 'Waystones', 'card': 'Cards', 'sanctum.relic': 'Trials'
}

export function kindOf (item: Pick<Poe2StashItem, 'icon' | 'category' | 'frameType'>): string {
  const p = iconPath(item.icon)
  for (const [re, kind] of KIND_RULES) if (re.test(p)) return kind
  if (item.category && item.category !== 'currency') return CATEGORY_KINDS[item.category] ?? 'Other'
  if (item.frameType === 4) return 'Gems'
  if (item.frameType === 5 || item.category === 'currency' || /\/Currency\//i.test(p)) return 'Currency'
  return 'Other'
}

// PoE 1's five categories, for the chart's By kind colours and the table.
export function categoryOfKind (kind: string): Category {
  switch (kind) {
    case 'Currency': return 'currency'
    case 'Tablets': case 'Breach': case 'Delirium': case 'Ritual': case 'Trials': return 'fragments'
    case 'Cards': return 'cards'
    case 'Gear': case 'Jewels': case 'Gems': return 'gear'
    default: return 'other'
  }
}

// ---------- the item table ----------

// Currency and cards stack into one row by name; anything else is its own
// item (each has its own mods and tooltip).
export function lineKey (i: Pick<Poe2StashItem, 'id' | 'frameType' | 'typeLine' | 'name'>): string {
  return i.frameType === 5 || i.frameType === 6 ? `${i.frameType}|${i.name}|${i.typeLine}` : `id|${i.id}`
}

export interface Poe2Priced { chaos: number, graph?: Array<number | null> }
export type PricedOf = (item: Poe2StashItem) => Poe2Priced | null

export interface Poe2Prefs {
  // Your own price for one, in chaos, by line key.
  mine?: Record<string, number>
  // Lines left out of the totals.
  ignored?: readonly string[]
}

export interface Poe2Ledger {
  lines: ValuedLine[]
  // The first item of each line (its tooltip, kind).
  first: Map<string, Poe2StashItem>
  chaos: number
  unpriced: number
  ignored: number
  byKind: Record<string, number>
  // Line count and value by kind (Where it is), biggest first, with the
  // icon of its most valuable line.
  kinds: Array<{ kind: string, chaos: number, icon: string }>
  tabs: Array<{ name: string, count: number, chaos: number }>
}

export function poe2Ledger (items: readonly Poe2StashItem[], priced: PricedOf, prefs: Poe2Prefs = {}): Poe2Ledger {
  const ignored = new Set(prefs.ignored ?? [])
  const byKey = new Map<string, { item: Poe2StashItem, count: number, tabs: string[], priced: Poe2Priced | null }>()
  const tabs = new Map<string, { name: string, count: number, chaos: number }>()
  for (const item of items) {
    const key = lineKey(item)
    const tab = item.tab || 'Unnamed tab'
    let g = byKey.get(key)
    if (!g) { g = { item, count: 0, tabs: [], priced: priced(item) }; byKey.set(key, g) }
    g.count += Math.max(1, item.stack)
    if (!g.tabs.includes(tab)) g.tabs.push(tab)
    let t = tabs.get(tab)
    if (!t) { t = { name: tab, count: 0, chaos: 0 }; tabs.set(tab, t) }
    t.count++
  }
  const lines: ValuedLine[] = []
  const first = new Map<string, Poe2StashItem>()
  const byKind: Record<string, number> = {}
  const top = new Map<string, { chaos: number, icon: string }>()
  let chaos = 0
  let unpriced = 0
  let out = 0
  for (const [key, g] of byKey) {
    const ninja = g.priced?.chaos ?? null
    const mine = prefs.mine?.[key]
    const unit = mine != null && mine >= 0 ? mine : ninja
    const kind = kindOf(g.item)
    const state = ignored.has(key) ? 'ignored' as const : unit == null || !(unit > 0) ? 'unpriced' as const : undefined
    const value = unit != null && unit > 0 ? unit * g.count : 0
    const line: ValuedLine = {
      key,
      name: g.item.name || g.item.typeLine,
      icon: g.item.icon ?? '',
      category: categoryOfKind(kind),
      count: g.count,
      unitChaos: unit ?? 0,
      chaos: value,
      tabs: g.tabs,
      tabIds: g.tabs,
      frame: g.item.frameType,
      tipName: g.item.name || g.item.typeLine,
      ...(g.priced?.graph ? { graph: g.priced.graph } : {}),
      ...(mine != null ? { mine: true } : {}),
      ninjaChaos: ninja,
      ...(state ? { state } : {})
    }
    lines.push(line)
    first.set(key, g.item)
    if (state === 'ignored') { out++; continue }
    if (state === 'unpriced') { unpriced++; continue }
    chaos += value
    byKind[kind] = (byKind[kind] ?? 0) + value
    const best = top.get(kind)
    if (!best || value > best.chaos) top.set(kind, { chaos: value, icon: line.icon })
    for (const t of g.tabs) tabs.get(t)!.chaos += value / g.tabs.length
  }
  const kinds = Object.entries(byKind).map(([kind, c]) => ({ kind, chaos: c, icon: top.get(kind)?.icon ?? '' })).sort((a, b) => b.chaos - a.chaos)
  return { lines, first, chaos, unpriced, ignored: out, byKind, kinds, tabs: [...tabs.values()].sort((a, b) => b.chaos - a.chaos || a.name.localeCompare(b.name)) }
}

// ---------- history ----------

export interface Poe2HistoryPoint {
  at: number
  chaos: number
  // The divine rate then, so the chart's line keeps that day's divines.
  divine?: number
  // The exalt's chaos price then, for price moves read in exalts.
  exalt?: number
  byKind: Record<string, number>
  counts?: Record<string, number>
  // Beside the counts: each line's price then, the lines at your own price,
  // and those you left out. Older points lack these.
  units?: Record<string, number>
  own?: string[]
  out?: string[]
  // What the total covers (poe2-stash.ts scopeOf).
  scope?: string | null
  // Since the sync before (splitFrom): what came in less what went out, and
  // what the sync before had, at its prices then and now. null: can't be told.
  // Points from before the two were apart lack `held`.
  gain?: number | null
  held?: Poe2Held | null
}

export interface Poe2Held { was: number, now: number }
export interface Poe2Split { gain: number, held: Poe2Held }

// Counts by line, for Since last sync: every line but those left out.
export function countsOf (l: Poe2Ledger): Record<string, number> {
  const out: Record<string, number> = {}
  for (const x of l.lines) if (x.state !== 'ignored') out[x.key] = x.count
  return out
}

export function pointOf (at: number, l: Poe2Ledger, divine: number | null, scope?: string | null, exalt?: number | null): Poe2HistoryPoint {
  const units: Record<string, number> = {}
  for (const x of l.lines) if (!x.state) units[x.key] = x.unitChaos
  return {
    at,
    chaos: l.chaos,
    ...(divine ? { divine } : {}),
    ...(exalt ? { exalt } : {}),
    byKind: { ...l.byKind },
    counts: countsOf(l),
    units,
    own: l.lines.filter(x => x.mine && x.state !== 'ignored').map(x => x.key),
    out: l.lines.filter(x => x.state === 'ignored').map(x => x.key),
    ...(scope !== undefined ? { scope } : {})
  }
}

// Two syncs of the same things: false while the first one hadn't read the whole
// stash, or when they count other categories.
function comparable (before: Poe2HistoryPoint, now: Poe2HistoryPoint): boolean {
  return before.scope !== null && (before.scope === undefined || now.scope === undefined || before.scope === now.scope)
}

// What happened between two syncs, loot and price moves apart (as PoE 1's
// valuation.ts diffStash and inflation.ts): `gain` is what came in less what
// went out, at the second one's prices (or its last one, for what is gone or
// lost its price), `held` all the first one had, at the first one's prices and
// the second's. The two add up to the change in worth: what left by then went
// out at the new price, so its price move is in `held` too. A line you priced yourself moves with you, not the market,
// and one with no price in either sync has no move. Lines you left out are in
// neither. null: the two can't be compared, or one was saved before prices
// were kept, so its loot and price moves can't be told apart.
export function splitFrom (before: Poe2HistoryPoint, now: Poe2HistoryPoint): Poe2Split | null {
  if (!comparable(before, now)) return null
  if (!before.counts || !before.units || !before.own || !before.out || !now.counts || !now.units || !now.own || !now.out) return null
  const out = new Set([...before.out, ...now.out])
  const own = new Set([...before.own, ...now.own])
  let gain = 0
  const held = { was: 0, now: 0 }
  for (const key of new Set([...Object.keys(before.counts), ...Object.keys(now.counts)])) {
    if (out.has(key)) continue
    const had = before.counts[key] ?? 0
    const has = now.counts[key] ?? 0
    const was = before.units[key]
    const is = now.units[key]
    gain += (has - had) * (is ?? was ?? 0)
    if (was == null || is == null || own.has(key)) continue
    held.was += had * was
    held.now += had * is
  }
  return { gain, held }
}

// A point's split over the one before it: worked out when it was saved, or
// from the two points while they still have their counts.
function splitAt (points: readonly Poe2HistoryPoint[], i: number): Poe2Split | null {
  if (i <= 0) return null
  const p = points[i]
  if (p.held !== undefined) return p.gain != null && p.held ? { gain: p.gain, held: p.held } : null
  return splitFrom(points[i - 1], p)
}
const gainAt = (points: readonly Poe2HistoryPoint[], i: number): number | null => splitAt(points, i)?.gain ?? null

// Today: what each sync since the last one before today brought in (or since
// today's first), and since the last sync. A stretch that can't be told is
// left out. null: no sync yet, or none of today can be told ("+0" after a
// sync saved by an older version would be made up).
export function gainToday (points: readonly Poe2HistoryPoint[], now: Poe2HistoryPoint, startOfDay: number): number | null {
  let from = -1
  for (let i = 0; i < points.length; i++) if (points[i].at < startOfDay) from = i
  if (from < 0) from = points.findIndex(p => p.at >= startOfDay)
  if (from < 0) return null
  const last = points[points.length - 1]
  const sinceLast = splitFrom(last, now)?.gain ?? null
  const gains: Array<number | null> = []
  for (let i = from + 1; i < points.length; i++) gains.push(gainAt(points, i))
  const told = [...gains, sinceLast].filter((g): g is number => g != null)
  // `now` is usually the last sync itself, which says nothing of its own.
  const onlyItself = sinceLast === 0 && gains.length > 0 && gains.every(g => g == null)
  return told.length && !onlyItself ? told.reduce((s, g) => s + g, 0) : null
}

// The chart's points, oldest first, in divines (each at its own day's rate,
// or today's when it wasn't kept). A point's change is its loot, as PoE 1's;
// none on points saved before loot and price moves were apart.
export function seriesOf (points: readonly Poe2HistoryPoint[], divine: number | null): SeriesPoint[] {
  const out: SeriesPoint[] = []
  for (const [i, p] of points.entries()) {
    const rate = p.divine ?? divine
    if (!rate) continue
    const byCategory: Record<Category, number> = { currency: 0, fragments: 0, cards: 0, gear: 0, other: 0 }
    for (const [k, c] of Object.entries(p.byKind)) byCategory[categoryOfKind(k)] += c / rate
    const gain = gainAt(points, i)
    out.push({ at: p.at, div: p.chaos / rate, byCategory, netDiv: gain == null ? null : gain / rate, top: [], daily: false })
  }
  return out
}

// Each sync's gain over the one before, for Per hour (play-time.ts playRate).
export function readPointsOf (points: readonly Poe2HistoryPoint[]): ReadPoint[] {
  return points.map((p, i) => ({ at: p.at, netChaos: gainAt(points, i) }))
}

// Each sync's price moves on what was held through it, in the unit you read
// (the divine or exalt that goes up isn't a move on the ones you hold), given
// in chaos at that unit's price now, as PoE 1's inflationByRead.
export function movePointsOf (points: readonly Poe2HistoryPoint[], unit: 'div' | 'ex' | 'chaos', unitNow: number | null): ReadPoint[] {
  const unitAt = (p: Poe2HistoryPoint) => unit === 'div' ? p.divine : unit === 'ex' ? p.exalt : undefined
  return points.map((p, i) => {
    const held = splitAt(points, i)?.held
    if (!held) return { at: p.at, netChaos: null }
    const u = unitAt(p)
    const move = held.now - held.was * priceRatio(unitAt(points[i - 1]), u)
    return { at: p.at, netChaos: u && unitNow ? move * unitNow / u : move }
  })
}

export interface SyncChange {
  key: string
  name: string
  icon: string
  frame: number
  delta: number
  chaos: number
}

// What came in and went out between the last two syncs, valued at today's
// prices, biggest first. chaos null: the sync before was saved without its
// prices, so what went out has no value. null: no sync before to compare with.
export function sinceLastSync (points: readonly Poe2HistoryPoint[], l: Poe2Ledger, readAt: number | null): { chaos: number | null, changes: SyncChange[] } | null {
  const i = readAt == null ? -1 : points.findIndex(p => p.at === readAt)
  const now = i >= 0 ? points[i] : null
  const before = i > 0 ? points[i - 1] : null
  if (!now?.counts || !before?.counts || !comparable(before, now)) return null
  const gain = gainAt(points, i)
  // Left out or counted again: your edit, not something that came or went.
  const out = new Set([...before.out ?? [], ...now.out ?? []])
  const lines = new Map(l.lines.map(x => [x.key, x]))
  const keys = new Set([...Object.keys(now.counts), ...Object.keys(before.counts)])
  const changes: SyncChange[] = []
  for (const key of keys) {
    if (out.has(key)) continue
    const delta = (now.counts[key] ?? 0) - (before.counts[key] ?? 0)
    if (!delta) continue
    const line = lines.get(key)
    // Gone since (sold, used): no line to name it, so not listed.
    if (!line) continue
    changes.push({ key, name: line.name, icon: line.icon, frame: line.frame, delta, chaos: line.state ? 0 : delta * line.unitChaos })
  }
  // Worth first; with no price (or the same), the bigger change, then the name.
  changes.sort((a, b) => Math.abs(b.chaos) - Math.abs(a.chaos) || Math.abs(b.delta) - Math.abs(a.delta) || a.name.localeCompare(b.name))
  return { chaos: gain, changes }
}
