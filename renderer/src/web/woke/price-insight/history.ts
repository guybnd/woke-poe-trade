// Price history series for the price check chart. Pure functions.
//
// Five ranges:
// - 24h: the prices this app saved about every half hour (the Market module's snapshots)
// - 3 days: the last three days of poe.ninja's 7-day graph
// - 7 days: poe.ninja's own 7-day graph (every poe.ninja item has it)
// - League: daily prices the market tracker saved on this PC, plus today
// - My checks: this PC's log of checks of the same search (works for rares)

import type { DailyRow } from '../market/types'
import type { PriceLogEntry } from './price-log'
import { formatAmount, formatTimeOfDay } from '../ui/format'

export interface HistoryPoint { ts: number, chaos: number }

export type HistoryRange = 'day' | '3d' | 'week' | 'league' | 'mine'

export const RANGE_LABEL: Record<HistoryRange, string> = {
  'day': '24h',
  '3d': '3 days',
  'week': '7 days',
  'league': 'League',
  'mine': 'My checks'
}

const DAY_MS = 24 * 60 * 60 * 1000

/**
 * What hovering a point on the chart says (Guy, 14 Dec: "why can't I hover to see
 * price, why can't I see chaos and ex"): when, then the price in every unit that
 * means something here: divines (once a divine rate is known), exalts in PoE 2
 * (exalt = chaos per exalt), and chaos. A unit under 0.01 is left out.
 */
export function pointReadout (p: HistoryPoint, range: HistoryRange, divine: number | undefined, exalt: number | undefined): { when: string, prices: string[] } {
  const d = new Date(p.ts)
  const date = d.toLocaleDateString(undefined, { month: 'short', day: 'numeric' })
  // The app's own snapshots and your checks are times of day; poe.ninja's graphs are daily.
  const when = (range === 'day' || range === 'mine') ? `${date}, ${formatTimeOfDay(p.ts)}` : date
  const prices: string[] = []
  // Under a hundredth of one (0.004 div) reads as noise: left out.
  const add = (v: number, unit: string) => { if (v >= 0.01) prices.push(`${formatAmount(v)} ${unit}`) }
  if (divine && divine > 0) add(p.chaos / divine, 'div')
  if (exalt && exalt > 0) add(p.chaos / exalt, 'ex')
  add(p.chaos, 'c')
  if (!prices.length) prices.push(`${formatAmount(p.chaos)} c`)
  return { when, prices }
}

/** Shortest first: the order the chart's switch lists them in. */
export const RANGE_ORDER: readonly HistoryRange[] = ['day', '3d', 'week', 'league', 'mine']

/** Sorts ranges into RANGE_ORDER. */
export function orderRanges (ranges: Iterable<HistoryRange>): HistoryRange[] {
  const set = new Set(ranges)
  return RANGE_ORDER.filter(r => set.has(r))
}

/**
 * The view the chart opens on, by how old the league is (Guy, 2026-12-03):
 * 24h on day 1, 3 days on days 2 and 3, 7 days to day 7, then the whole league.
 * No start date known: 7 days.
 */
export function rangeForLeagueAge (startAt: number | null | undefined, now: number): HistoryRange {
  if (startAt == null || !(now >= startAt)) return 'week'
  const day = Math.floor((now - startAt) / DAY_MS) + 1
  if (day <= 1) return 'day'
  if (day <= 3) return '3d'
  if (day <= 7) return 'week'
  return 'league'
}

/** `want` when it can be drawn, else the next longer view that can, else the first that can. */
export function openingRange (want: HistoryRange, ranges: readonly HistoryRange[]): HistoryRange | null {
  if (ranges.includes(want)) return want
  const later = RANGE_ORDER.slice(RANGE_ORDER.indexOf(want) + 1).find(r => ranges.includes(r))
  return later ?? ranges[0] ?? null
}

/** The points of a daily line from the last `days` days (3 days: four points, three days of change). */
export function lastDays (points: HistoryPoint[], days: number, now: number): HistoryPoint[] {
  const from = now - days * DAY_MS - DAY_MS / 2
  return points.filter(p => p.ts >= from)
}

/** Saved half-hourly prices (market-series) as a line; a snapshot without the item is left out. */
export function savedSeries (times: number[], prices: Array<number | null> | undefined): HistoryPoint[] {
  if (!prices) return []
  const out: HistoryPoint[] = []
  times.forEach((ts, i) => {
    const c = prices[i]
    if (typeof c === 'number' && c > 0) out.push({ ts, chaos: c })
  })
  return out
}

/**
 * poe.ninja's graph: 7 values, % change against a week ago, today last
 * (null on days without a price). Turned into chaos with today = `chaos`.
 */
export function ninjaWeek (chaos: number, graph: Array<number | null> | undefined, now: number): HistoryPoint[] {
  if (!graph || !graph.length || !(chaos > 0)) return []
  const last = graph[graph.length - 1]
  if (typeof last !== 'number' || 1 + last / 100 <= 0) return []
  const today = 1 + last / 100
  const out: HistoryPoint[] = []
  graph.forEach((g, i) => {
    if (typeof g !== 'number') return
    const f = 1 + g / 100
    if (f <= 0) return
    out.push({ ts: now - (graph.length - 1 - i) * DAY_MS, chaos: chaos * f / today })
  })
  return out
}

export function leagueSeries (rows: Array<Pick<DailyRow, 'date' | 'ts' | 'chaos'>>, today: { chaos: number, ts: number } | null): HistoryPoint[] {
  const byDate = new Map<string, HistoryPoint>()
  for (const r of rows) {
    if (!(r.chaos > 0)) continue
    const prev = byDate.get(r.date)
    if (!prev || r.ts > prev.ts) byDate.set(r.date, { ts: r.ts, chaos: r.chaos })
  }
  const out = Array.from(byDate.values()).sort((a, b) => a.ts - b.ts)
  if (today && today.chaos > 0) {
    const lastDate = out.length ? new Date(out[out.length - 1].ts).toISOString().slice(0, 10) : ''
    if (lastDate === new Date(today.ts).toISOString().slice(0, 10)) out[out.length - 1] = today
    else out.push(today)
  }
  return out
}

export function mineSeries (entries: PriceLogEntry[]): HistoryPoint[] {
  return entries
    .filter(e => e.fair > 0)
    .map(e => ({ ts: e.ts, chaos: e.fair }))
    .sort((a, b) => a.ts - b.ts)
}

/** Change from the first point to the last, as a fraction (0.06 = +6%). */
export function seriesChange (points: HistoryPoint[]): number | null {
  if (points.length < 2) return null
  const a = points[0].chaos
  const b = points[points.length - 1].chaos
  return a > 0 ? b / a - 1 : null
}

export interface ChartGeometry {
  path: string
  area: string
  dots: Array<{ x: number, y: number, chaos: number, ts: number }>
  yTicks: Array<{ y: number, chaos: number }>
  xTicks: Array<{ x: number, label: string }>
  // The plot box and the times at its left and right edges (for patch marks).
  plot: { left: number, right: number, top: number, bottom: number, t0: number, t1: number }
}

/** Where a time falls on the chart, or null outside its range. */
export function timeX (geo: ChartGeometry, ts: number): number | null {
  const { left, right, t0, t1 } = geo.plot
  if (!(t1 > t0) || ts <= t0 || ts > t1) return null
  return left + (ts - t0) / (t1 - t0) * (right - left)
}

/** Lays points out on a width × height box with room for axis labels on the left and bottom. */
export function chartGeometry (points: HistoryPoint[], width: number, height: number, left = 34, bottom = 16, extend: HistoryPoint[] = []): ChartGeometry | null {
  if (points.length < 2) return null
  const top = 6
  const right = 6
  const minTs = points[0].ts
  const maxTs = points[points.length - 1].ts
  // `extend`: last league's line (same-day-line.ts) widens the box past today.
  const endTs = Math.max(maxTs, ...extend.map(p => p.ts))
  const values = points.concat(extend).map(p => p.chaos)
  let lo = Math.min(...values)
  let hi = Math.max(...values)
  if (hi - lo < hi * 0.02) { lo *= 0.98; hi *= 1.02 }
  const pad = (hi - lo) * 0.08
  lo = Math.max(lo - pad, 0)
  hi += pad
  const w = width - left - right
  const h = height - top - bottom
  const x = (ts: number) => left + (endTs === minTs ? w : (ts - minTs) / (endTs - minTs) * w)
  const y = (c: number) => top + (1 - (c - lo) / (hi - lo)) * h
  const dots = points.map(p => ({ x: x(p.ts), y: y(p.chaos), chaos: p.chaos, ts: p.ts }))
  const path = dots.map((d, i) => `${i ? 'L' : 'M'}${d.x.toFixed(1)},${d.y.toFixed(1)}`).join(' ')
  const base = (top + h).toFixed(1)
  const area = `${path} L${dots[dots.length - 1].x.toFixed(1)},${base} L${dots[0].x.toFixed(1)},${base} Z`
  const yTicks = [hi - pad, (hi + lo) / 2, lo + (lo > 0 ? pad : 0)].map(c => ({ y: y(c), chaos: c }))
  const span = maxTs - minTs
  const fmt = (ts: number) => {
    const d = new Date(ts)
    return span > 2 * DAY_MS
      ? d.toLocaleDateString(undefined, { month: 'short', day: 'numeric' })
      : formatTimeOfDay(d)
  }
  const xTicks = [
    { x: dots[0].x, label: fmt(minTs) },
    { x: dots[dots.length - 1].x, label: fmt(maxTs) }
  ]
  return { path, area, dots, yTicks, xTicks, plot: { left, right: left + w, top, bottom: top + h, t0: minTs, t1: endTs } }
}

// A chart label's size at the axis label size when nothing is measured yet
// (Inter at 11px: about 6 px a character, 13 tall), and the room between a
// label and its mark.
const CHAR_PX = 6
const LABEL_H = 13
const LABEL_PAD = 3
// How close a label may come to a drawn line's middle: its half width (the
// price line is 1.6 wide, last league's 2) and a little air.
const LINE_CLEAR = 3

/** The points of an SVG path made of M and L steps (the chart's lines). */
export function pathPoints (d: string): Array<[number, number]> {
  const out: Array<[number, number]> = []
  for (const m of d.matchAll(/[ML]\s*(-?[\d.]+)[,\s]+(-?[\d.]+)/g)) out.push([Number(m[1]), Number(m[2])])
  return out
}

interface Box { x1: number, x2: number, y1: number, y2: number }

/** Points along a polyline every half unit, within `pad` of x1..x2. */
function * along (line: Array<[number, number]>, x1: number, x2: number, pad: number): Generator<[number, number]> {
  for (let i = 1; i < line.length; i++) {
    const [ax, ay] = line[i - 1]
    const [bx, by] = line[i]
    if (Math.max(ax, bx) < x1 - pad || Math.min(ax, bx) > x2 + pad) continue
    const steps = Math.max(1, Math.ceil(Math.hypot(bx - ax, by - ay) * 2))
    for (let s = 0; s <= steps; s++) yield [ax + (bx - ax) * s / steps, ay + (by - ay) * s / steps]
  }
}

/** How far a box is from a polyline (0 when it touches or crosses it). */
function lineGap (b: Box, line: Array<[number, number]>): number {
  let best = Infinity
  for (const [x, y] of along(line, b.x1, b.x2, 20)) {
    const dx = Math.max(b.x1 - x, 0, x - b.x2)
    const dy = Math.max(b.y1 - y, 0, y - b.y2)
    best = Math.min(best, Math.hypot(dx, dy))
    if (best === 0) return 0
  }
  return best
}

/**
 * The top of a label box `h` tall centred in the widest open band between
 * `top` and `bottom` over x1..x2, the lines' heights there kept clear; null
 * when no band is tall enough.
 */
function middleY (lines: Array<Array<[number, number]>>, x1: number, x2: number, top: number, bottom: number, h: number): number | null {
  const taken: Array<[number, number]> = []
  for (const l of lines) {
    let lo = Infinity
    let hi = -Infinity
    for (const [, y] of along(l, x1, x2, LINE_CLEAR)) { lo = Math.min(lo, y); hi = Math.max(hi, y) }
    if (hi >= lo) taken.push([lo - LINE_CLEAR, hi + LINE_CLEAR])
  }
  taken.sort((a, b) => a[0] - b[0])
  let best: [number, number] | null = null
  let from = top
  for (const [a, b] of [...taken, [bottom, bottom] as [number, number]]) {
    const to = Math.min(a, bottom)
    if (to - from >= h && (!best || to - from > best[1] - best[0])) best = [from, to]
    from = Math.max(from, b)
  }
  return best ? (best[0] + best[1] - h) / 2 : null
}

export interface LabelRoom {
  /** The plot's top and bottom: a label sits along an edge or between the lines. */
  top: number
  bottom: number
  /** The price line: a label never crosses it. */
  price: Array<[number, number]>
  /** Other drawn lines (last league's): kept clear when there is room. */
  soft?: Array<Array<[number, number]>>
  /** The label text's measured size: width of a character and line height. */
  charPx?: number
  height?: number
}

/**
 * Which marks get their label, and where. A label goes at the right of its
 * line, or the left when it would pass `right`. Along the plot's top edge
 * first; when a drawn line runs there (a price peak at the patch), along the
 * bottom edge, then in the widest open band between the lines, then the same
 * on the other side of the mark. When last league's line leaves no room
 * anywhere, the first spot clear of the price line alone. A label that would
 * cross the price line wherever it goes, or overlap a label already placed
 * (or pass `left`), is left to the hover.
 */
export function placeLabels<M extends { x: number, label: string }> (marks: M[], left: number, right: number, gap = 4, room?: LabelRoom): Array<M & { showLabel: boolean, flip: boolean, y: number }> {
  const taken: Box[] = []
  const h = room?.height ?? LABEL_H
  const charPx = room?.charPx ?? CHAR_PX
  const top = room?.top ?? 0
  // The text's baseline from the top of its box.
  const base = h * 0.78
  const strict = room ? [room.price, ...(room.soft ?? [])] : []
  const passes = room ? (room.soft?.length ? [strict, [room.price]] : [strict]) : [[]]
  return [...marks].sort((a, b) => a.x - b.x).map(m => {
    const w = m.label.length * charPx
    const natural = m.x + LABEL_PAD + w > right
    let pick: { flip: boolean, box: Box } | null = null
    for (const lines of passes) {
      for (const flip of [natural, !natural]) {
        const x1 = flip ? m.x - LABEL_PAD - w : m.x + LABEL_PAD
        const x2 = x1 + w
        if (x1 < left || x2 > right) continue
        const ys = room
          ? [room.top, room.bottom - h, middleY(lines, x1, x2, room.top, room.bottom, h)]
          : [top]
        for (const y1 of ys) {
          if (y1 == null) continue
          const box = { x1, x2, y1, y2: y1 + h }
          const free = taken.every(t => box.x2 + gap <= t.x1 || box.x1 >= t.x2 + gap || box.y2 <= t.y1 || box.y1 >= t.y2)
          if (free && lines.every(l => lineGap(box, l) >= LINE_CLEAR)) { pick = { flip, box }; break }
        }
        if (pick) break
      }
      if (pick) break
    }
    if (pick) taken.push(pick.box)
    return { ...m, showLabel: pick != null, flip: pick?.flip ?? natural, y: (pick?.box.y1 ?? top) + base }
  })
}
