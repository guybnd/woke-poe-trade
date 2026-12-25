// The Net worth window's numbers (pick A1 "Ledger"): per-tab values, the
// chart's points, big refreshes, liquid vs locked, price moves on what you
// hold, the goal's ETA and gains grouped per map. Pure: no Vue, no requests.
import { dayOf, emptyPrefs, itemKey, priceItem, stashItem } from './valuation'
import type { Category, DaySnapshot, DiffLine, HoldGuard, PriceOf, PricePrefs, StashDiff, StashItemLike, Valuation, ValuedLine } from './valuation'
import { formatTimeOfDay } from '../ui/format'

// ---------- per tab (D5) ----------

export interface TabLike { id: string, name: string, type?: string, colour?: string | null, items: StashItemLike[] }
export interface TabValue { id: string, name: string, type: string, colour: string | null, chaos: number }

// Your prices count; ignored items don't.
export function valueByTab (tabs: TabLike[], priceOf: PriceOf, prefs: PricePrefs = emptyPrefs(), guard?: HoldGuard): TabValue[] {
  const ignored = new Set(prefs.ignored)
  return tabs.map(t => {
    let chaos = 0
    for (const raw of t.items) {
      const item = stashItem(raw, priceOf.identify)
      const key = itemKey(item)
      if (ignored.has(key)) continue
      const p = priceItem(item, priceOf, prefs, key, guard)
      if (p && p.chaos > 0) chaos += p.chaos * item.stack
    }
    return { id: t.id, name: t.name, type: t.type ?? '', colour: t.colour ?? null, chaos }
  })
}

// ---------- liquid vs locked (D1) ----------

// Spendable now: currency and fragments. The rest needs selling first.
export const LIQUID: Category[] = ['currency', 'fragments']

export function liquidChaos (v: Valuation): number {
  return LIQUID.reduce((s, c) => s + v.byCategory[c], 0)
}

// ---------- chart points (B1, B2) ----------

export interface LedgerPoint {
  at: number
  chaos: number
  divine: number | null
  byCategory: Record<Category, number>
  // Against the read before (same tabs); null for the first, or after the tabs changed.
  netChaos: number | null
  // What changed most, for the hover: "12 × Divine Orb", "−4 × Maven's Writ".
  top: string[]
  // What the read adds to profit per hour when that isn't netChaos (a
  // purchase, spend.ts), and the chaos it left out as spent.
  counted?: number
  spent?: number
  // What your unsold Faustus listings were worth at the read, chaos (the
  // chart's band). Left out: not known then.
  listed?: number
}

const MAX_POINTS = 3000
// Older than this, a point keeps its value but not its "what changed".
const TOP_KEPT_MS = 7 * 86_400_000
const round1 = (n: number) => Math.round(n * 10) / 10

export function topChanges (diff: StashDiff | null, n = 3): string[] {
  if (!diff) return []
  const rows = [
    ...diff.added.map(l => ({ l, sign: '' })),
    ...diff.removed.map(l => ({ l, sign: '−' }))
  ].sort((a, b) => b.l.chaos - a.l.chaos).slice(0, n)
  return rows.map(({ l, sign }) => `${sign}${l.count > 1 ? `${l.count} × ` : ''}${l.name}`)
}

// Kept small: one point per read, chaos to 0.1, old points without "top".
export function addPoint (points: LedgerPoint[], p: LedgerPoint): LedgerPoint[] {
  const small: LedgerPoint = {
    ...p,
    chaos: round1(p.chaos),
    netChaos: p.netChaos == null ? null : round1(p.netChaos),
    byCategory: Object.fromEntries(Object.entries(p.byCategory).map(([k, v]) => [k, round1(v)])) as Record<Category, number>
  }
  if (p.counted != null) small.counted = round1(p.counted)
  else delete small.counted
  if (p.spent) small.spent = round1(p.spent)
  else delete small.spent
  if (p.listed) small.listed = round1(p.listed)
  else delete small.listed
  return [...points.filter(x => x.at !== p.at), small]
    .sort((a, b) => a.at - b.at)
    .slice(-MAX_POINTS)
    .map(x => x.top.length && p.at - x.at > TOP_KEPT_MS ? { ...x, top: [] } : x)
}

export type ChartRange = '3h' | '24h' | '7d' | 'league'
const RANGE_MS: Record<ChartRange, number> = { '3h': 3 * 3_600_000, '24h': 86_400_000, '7d': 7 * 86_400_000, 'league': Infinity }

export interface SeriesPoint {
  at: number
  div: number
  byCategory: Record<Category, number>
  netDiv: number | null
  top: string[]
  // From a day's last read, before refresh points were kept.
  daily: boolean
  // Divines spent on a purchase at this read (spend.ts), for the marker.
  spentDiv?: number
  // At Faustus at this read, when it was saved (LedgerPoint.listed).
  listedDiv?: number
}

const toDiv = (chaos: number, rate: number | null, fallback: number | null) => {
  const r = rate ?? fallback
  return r ? chaos / r : chaos
}

// Reads whose value a price glitch moved and a later read moved back. From
// the read before it, the price change so far (value change minus what came
// in, summed) jumps over 25% of the value, stays that way, and within a day
// falls back to half or less of its peak. Each read in between is drawn
// without its own share of it, so drift during the glitch and a return in
// steps are taken out too. The Witch at 7,075c for one read doubled a net
// worth; Rain Tempter at 98 div held for an hour of reads (1,947 div for 476).
const SPIKE_SHARE = 0.25
const SPIKE_UNDONE = 0.5
const SPIKE_MAX_MS = 24 * 3_600_000

// Each glitched read and the chaos to take off it.
export function priceGlitches (points: LedgerPoint[]): Map<number, number> {
  const out = new Map<number, number>()
  for (let i = 1; i < points.length - 1; i++) {
    const a = points[i - 1]
    if (!(a.chaos > 0) || out.has(a.at)) continue
    const excess: number[] = []
    let net = 0
    let peak = 0
    let end = -1
    let netDiv = 0
    for (let k = i; k < points.length && points[k].at - a.at <= SPIKE_MAX_MS; k++) {
      const n = points[k].netChaos
      if (n == null) break
      net += n
      const rk = points[k].divine
      if (rk) netDiv += n / rk
      const e = points[k].chaos - a.chaos - net
      if (k === i) {
        if (Math.abs(e) < a.chaos * SPIKE_SHARE) break
        // A glitched price moves the value in chaos and in divines alike. A
        // move of the divine rate doesn't: divines held go up in chaos and
        // stay put in divines, the rest stays put in chaos (it isn't a glitch).
        if (a.divine && rk) {
          const ed = points[k].chaos / rk - a.chaos / a.divine - netDiv
          if (Math.sign(ed) !== Math.sign(e) || Math.abs(ed) < (a.chaos / a.divine) * SPIKE_SHARE) break
        }
        peak = e
      } else if (Math.sign(e) !== Math.sign(peak) || Math.abs(e) <= Math.abs(peak) * SPIKE_UNDONE) {
        // Back: whatever is left counts as a real move from the start.
        if (Math.abs(peak) - Math.abs(e) >= a.chaos * SPIKE_SHARE) {
          end = k
          for (let m = 0; m < excess.length; m++) excess[m] -= e
        }
        break
      } else if (Math.abs(e) > Math.abs(peak)) peak = e
      excess.push(e)
    }
    if (end === -1) continue
    excess.forEach((e, m) => out.set(points[i + m].at, e))
    // The next run starts from the read that came back, never from a glitched one.
    i = end
  }
  return out
}

// A glitched read without the glitch, taken off the categories that rose
// (or fell) with it since the read before. What changed and spends stay.
export function unglitched (points: LedgerPoint[]): LedgerPoint[] {
  const glitches = priceGlitches(points)
  if (!glitches.size) return points
  let before: LedgerPoint | null = null
  return points.map((p, i) => {
    const off = glitches.get(p.at)
    if (off == null) { before = p; return p }
    const a = before ?? points[Math.max(0, i - 1)]
    const chaos = Math.max(0, p.chaos - off)
    const byCategory = { ...p.byCategory }
    const moved = (Object.keys(byCategory) as Category[]).map(c => [c, byCategory[c] - (a.byCategory[c] ?? 0)] as const)
    const same = moved.filter(([, d]) => Math.sign(d) === Math.sign(off))
    const total = same.reduce((s, [, d]) => s + d, 0)
    if (total !== 0) {
      for (const [c, d] of same) byCategory[c] = Math.max(0, byCategory[c] - off * d / total)
    } else {
      const k = p.chaos > 0 ? chaos / p.chaos : 0
      for (const c of Object.keys(byCategory) as Category[]) byCategory[c] *= k
    }
    return { ...p, chaos, byCategory }
  })
}

// Refresh points in range, with days before the first one filled from the
// daily snapshots. Values in divines, each at its own day's rate. A read a
// price glitch moved (priceGlitches) shows at the read before's prices.
export function seriesFor (allPoints: LedgerPoint[], days: Record<string, DaySnapshot>, range: ChartRange, now: number, divineNow: number | null): SeriesPoint[] {
  const points = unglitched(allPoints)
  const from = now - RANGE_MS[range]
  const firstPoint = points[0]?.at ?? Infinity
  const out: SeriesPoint[] = []
  for (const d of Object.values(days)) {
    if (d.at < from || d.at >= firstPoint) continue
    out.push({ at: d.at, div: toDiv(d.chaos, d.divine, divineNow), byCategory: catsDiv(d.byCategory, d.divine, divineNow), netDiv: null, top: [], daily: true })
  }
  for (const p of points) {
    if (p.at < from) continue
    out.push({
      at: p.at,
      div: toDiv(p.chaos, p.divine, divineNow),
      byCategory: catsDiv(p.byCategory, p.divine, divineNow),
      netDiv: p.netChaos == null ? null : toDiv(p.netChaos, p.divine, divineNow),
      top: p.top,
      daily: false,
      ...(p.spent ? { spentDiv: toDiv(p.spent, p.divine, divineNow) } : {}),
      ...(p.listed ? { listedDiv: toDiv(p.listed, p.divine, divineNow) } : {})
    })
  }
  return out.sort((a, b) => a.at - b.at)
}

function catsDiv (c: Record<Category, number>, rate: number | null, fallback: number | null): Record<Category, number> {
  const out = { ...c }
  for (const k of Object.keys(out) as Category[]) out[k] = toDiv(out[k], rate, fallback)
  return out
}

// ---------- goal (D6) ----------

// Days to reach the goal at the rate over the series; null when not rising
// or too little to go on (under a day of points).
export function goalEta (series: SeriesPoint[], goalDiv: number): { reached: boolean, days: number | null } {
  const last = series[series.length - 1]
  if (!last) return { reached: false, days: null }
  if (last.div >= goalDiv) return { reached: true, days: 0 }
  const first = series[0]
  const span = (last.at - first.at) / 86_400_000
  if (span < 1) return { reached: false, days: null }
  const perDay = (last.div - first.div) / span
  if (!(perDay > 0)) return { reached: false, days: null }
  return { reached: false, days: (goalDiv - last.div) / perDay }
}

// ---------- price moves on what you hold (D3) ----------

// poe.ninja's 7-day line holds the % change since its first day; the last
// step is the last day's change.
export function change24h (graph: Array<number | null> | undefined): number | null {
  const g = (graph ?? []).filter((v): v is number => v != null)
  if (g.length < 2) return null
  const a = 1 + g[g.length - 2] / 100
  const b = 1 + g[g.length - 1] / 100
  if (!(a > 0)) return null
  return b / a - 1
}

// The same, only when there's a price from yesterday: PoE 2's line is the
// app's own record, and the step after days it didn't run on isn't one day's.
export function changeSinceYesterday (graph: Array<number | null> | undefined): number | null {
  return graph && graph.length > 1 && graph[graph.length - 2] != null ? change24h(graph) : null
}

export interface PriceMove { key: string, name: string, icon?: string, change: number, valueChaos: number }

// What today's price moves did to what you hold: the 3 biggest, either way.
export function priceMoves (lines: Array<Pick<ValuedLine, 'key' | 'name' | 'chaos'> & { icon?: string }>, changeOf: (key: string) => number | null, n = 3): PriceMove[] {
  const out: PriceMove[] = []
  for (const l of lines) {
    const c = changeOf(l.key)
    if (c == null || c === 0 || !(c > -1)) continue
    out.push({ key: l.key, name: l.name, icon: l.icon, change: c, valueChaos: l.chaos - l.chaos / (1 + c) })
  }
  return out.sort((a, b) => Math.abs(b.valueChaos) - Math.abs(a.valueChaos)).slice(0, n)
}

// ---------- worth selling ----------

// poe.ninja's change over its 7-day line: the first priced day to the last.
// null under 3 days apart, or with no price on the last day.
export function change7d (graph: Array<number | null> | undefined): number | null {
  const g = graph ?? []
  const last = g[g.length - 1]
  const first = g.findIndex(v => v != null)
  if (typeof last !== 'number' || first < 0 || g.length - 1 - first < 3) return null
  const a = 1 + (g[first] as number) / 100
  const b = 1 + last / 100
  if (!(a > 0) || !(b > 0)) return null
  return b / a - 1
}

export interface SellLine { key: string, name: string, icon: string, count: number, chaos: number, d1: number, d7: number, lostChaos: number }

// Falling: down 5% today and 15% over the week, or a sharp 20% today with the
// week down too. A one-day dip on a steady item isn't a trend.
export const SELL_DAY = -0.05
export const SELL_WEEK = -0.15
export const SELL_SHARP = -0.2
// A thin market (poe.ninja had no price on this many of its 7 days): its
// moves are a few listings, not the market.
const SELL_THIN_GAPS = 3
// Held worth at least 1 divine (150 chaos before a divine rate is known).
export const sellMinChaos = (divine: number | null) => divine && divine > 0 ? divine : 150

// What you hold enough of that has started losing value, biggest first.
// Your own prices, held prices (a jump, a one-day price, a spike) and thin
// markets are left out: their trend can't be trusted.
export function worthSelling (lines: ReadonlyArray<Pick<ValuedLine, 'key' | 'name' | 'icon' | 'count' | 'chaos' | 'graph' | 'mine' | 'heldSince' | 'heldKind' | 'state'>>, minChaos: number): SellLine[] {
  const out: SellLine[] = []
  for (const l of lines) {
    if (l.state || l.mine || l.heldSince != null || l.heldKind || !(l.chaos >= minChaos) || !(l.chaos > 0)) continue
    const g = l.graph ?? []
    // Today's change needs both of the last two days priced, or it spans more.
    if (g.length < 7 || g.filter(v => v == null).length >= SELL_THIN_GAPS || g[g.length - 2] == null) continue
    const d1 = change24h(g)
    const d7 = change7d(g)
    if (d1 == null || d7 == null) continue
    const falling = (d1 <= SELL_DAY && d7 <= SELL_WEEK) || (d1 <= SELL_SHARP && d7 < 0)
    if (!falling) continue
    out.push({ key: l.key, name: l.name, icon: l.icon, count: l.count, chaos: l.chaos, d1, d7, lostChaos: l.chaos / (1 + d7) - l.chaos })
  }
  return out.sort((a, b) => b.chaos - a.chaos)
}

// ---------- what changed (C1, C2) ----------

// Recent refreshes' changes, kept small for the change view.
export const MAX_DIFFS = 200
export const DIFF_ROWS_KEPT = 8

export function keepDiff (diffs: StashDiff[], d: StashDiff): StashDiff[] {
  const small: StashDiff = { ...d, added: d.added.slice(0, DIFF_ROWS_KEPT), removed: d.removed.slice(0, DIFF_ROWS_KEPT) }
  // Kept for a crafting run started from an older point, a few at most.
  if (d.unpricedIn) small.unpricedIn = d.unpricedIn.slice(0, DIFF_ROWS_KEPT)
  if (d.unpricedOut) small.unpricedOut = d.unpricedOut.slice(0, DIFF_ROWS_KEPT)
  return [...diffs.filter(x => x.at !== d.at), small].sort((a, b) => a.at - b.at).slice(-MAX_DIFFS)
}

export interface ChangeGroup {
  key: string
  // "Map 9 · Crimson Temple · 4:12" or "Refresh 2:41 PM".
  title: string
  netChaos: number
  lines: Array<DiffLine & { dir: 'add' | 'remove' }>
  // Its reads' times, oldest first (the purchase switch finds them by time).
  reads: number[]
}

export interface RunLike { name: string, enteredAt: number, mapMs: number }

const rowsOf = (diffs: StashDiff[]) => {
  const byKey = new Map<string, DiffLine & { dir: 'add' | 'remove', net: number }>()
  for (const d of diffs) {
    for (const [list, dir] of [[d.added, 1], [d.removed, -1]] as const) {
      for (const l of list) {
        const r = byKey.get(l.key) ?? { ...l, count: 0, chaos: 0, dir: 'add' as const, net: 0 }
        r.net += dir * l.count
        r.chaos += dir * l.chaos
        byKey.set(l.key, r)
      }
    }
  }
  return [...byKey.values()]
    .filter(r => r.net !== 0)
    .map(r => ({ key: r.key, name: r.name, icon: r.icon, count: Math.abs(r.net), chaos: Math.abs(r.chaos), dir: r.net > 0 ? 'add' as const : 'remove' as const }))
    .sort((a, b) => b.chaos - a.chaos)
}

const clock = formatTimeOfDay
const mmss = (ms: number) => `${Math.floor(ms / 60_000)}:${String(Math.floor(ms / 1000) % 60).padStart(2, '0')}`

// C2: inside a session, each refresh's change goes to the map run before it
// (reads happen when you enter the hideout after a map).
export function groupByRuns (diffs: StashDiff[], runs: RunLike[], sessionStart: number): ChangeGroup[] {
  // A map's group takes its reads up to the first one after its map time
  // (the read on the way back to the hideout). Later reads before the next
  // map are hideout time: sales, crafting, trading. They aren't map loot.
  const groups = new Map<number, { idx: number, hub: boolean, ds: StashDiff[] }>()
  const closed = new Set<number>()
  for (const d of [...diffs].sort((a, b) => a.at - b.at)) {
    if (d.at < sessionStart) continue
    let idx = -1
    for (let i = 0; i < runs.length; i++) if (runs[i].enteredAt <= d.at) idx = i
    const hub = idx >= 0 && closed.has(idx)
    if (idx >= 0 && d.at >= runs[idx].enteredAt + runs[idx].mapMs) closed.add(idx)
    const order = idx * 2 + (hub ? 1 : 0)
    const g = groups.get(order) ?? { idx, hub, ds: [] }
    g.ds.push(d)
    groups.set(order, g)
  }
  return [...groups.entries()]
    .sort((a, b) => b[0] - a[0])
    .map(([, { idx, hub, ds }]) => {
      const run = runs[idx]
      return {
        key: hub ? `hub:${idx}` : `run:${idx}`,
        title: hub ? `Hideout after Map ${idx + 1}` : run ? `Map ${idx + 1} · ${run.name} · ${mmss(run.mapMs)}` : 'Before the first map',
        netChaos: ds.reduce((s, d) => s + d.netChaos, 0),
        lines: rowsOf(ds),
        reads: ds.map(d => d.at)
      }
    })
}

// C1: one group per refresh, newest first.
export function groupByRefresh (diffs: StashDiff[], n = 3): ChangeGroup[] {
  return diffs.slice(-n).reverse().map(d => ({
    key: `read:${d.at}`,
    title: `Refresh ${clock(d.at)}${dayOf(d.at) === dayOf(Date.now()) ? '' : ` · ${new Date(d.at).toLocaleDateString([], { month: 'short', day: 'numeric' })}`}`,
    netChaos: d.netChaos,
    lines: rowsOf([d]),
    reads: [d.at]
  }))
}

// ---------- table filters ----------

// tabs: the picked tab ids; none picked is every tab. A category and tabs can
// combine: the window shows each as a pill, so an empty table explains itself.
export interface TableFilter { cat: Category | 'all', tabs: string[], query: string, minChaos: number }

// A click on a tab label: adds or drops that tab; 'all' clears the pick.
export function toggleTab (tabs: string[], id: string): string[] {
  if (id === 'all') return []
  return tabs.includes(id) ? tabs.filter(t => t !== id) : [...tabs, id]
}

// ---------- the dock card (C1) ----------

export interface CardChange { key: string, name: string, icon: string, count: number, chaos: number }

// The last read's biggest changes either way (losses negative), ignored items
// left out.
export function topCardChanges (diff: StashDiff | null | undefined, ignored: string[], n = 3): CardChange[] {
  if (!diff) return []
  const off = new Set(ignored)
  const all = [
    ...diff.added.map(l => ({ key: l.key, name: l.name, icon: l.icon, count: l.count, chaos: l.chaos })),
    ...diff.removed.map(l => ({ key: l.key, name: l.name, icon: l.icon, count: -l.count, chaos: -l.chaos }))
  ].filter(l => !off.has(l.key) && l.chaos !== 0)
  return all.sort((a, b) => Math.abs(b.chaos) - Math.abs(a.chaos)).slice(0, n)
}

// Refresh from the card waits 10 minutes after a read (and longer if
// pathofexile.com asked us to slow down). 0: now.
export const CARD_REFRESH_GAP_MS = 10 * 60_000
export function refreshWaitMs (s: { lastReadAt: number | null, error: { retryAt?: number } | null } | null, now: number): number {
  if (!s) return 0
  const until = Math.max(s.lastReadAt != null ? s.lastReadAt + CARD_REFRESH_GAP_MS : 0, s.error?.retryAt ?? 0)
  return Math.max(0, until - now)
}

// Picked tabs first, then the rest (each in tab order).
export function selectedFirst<T extends { id: string }> (list: T[], picked: string[]): T[] {
  return [...list.filter(t => picked.includes(t.id)), ...list.filter(t => !picked.includes(t.id))]
}

export function filterLines<L extends { category: Category, tabIds: string[], name: string, chaos: number }> (lines: L[], f: TableFilter): L[] {
  const q = f.query.trim().toLowerCase()
  return lines.filter(l =>
    (f.cat === 'all' || l.category === f.cat) &&
    (!f.tabs.length || l.tabIds.some(t => f.tabs.includes(t))) &&
    (!q || l.name.toLowerCase().includes(q)) &&
    l.chaos >= f.minChaos)
}

// ---------- chart hover card ----------

// Where the hover card sits around a point (x, y in % of the chart): above,
// or below when the point is in the top half (the window's edge would cut
// it); centred, or opening inwards near the left and right edges.
export function tipPlacement (x: number, y: number): { below: boolean, align: 'center' | 'left' | 'right' } {
  return { below: y < 50, align: x < 25 ? 'left' : x > 75 ? 'right' : 'center' }
}
