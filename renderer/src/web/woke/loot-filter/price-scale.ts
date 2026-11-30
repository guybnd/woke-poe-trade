// The one ruler's scale (Guy's R1, 2026-11-30): a log price line from under
// Small (Faint) to past Tink, each step as wide as its price range, so the
// needle and the handles sit where the price is.
export interface PriceScale { lo: number, hi: number }

// From the five step starts (Small to Tink): an eighth of Small's price at the
// left edge, four times Tink's at the right.
export function scaleOf (starts: readonly number[]): PriceScale {
  const s0 = starts[0] > 0 ? starts[0] : 0.01
  const top = Math.max(...starts.filter(v => v > 0), s0)
  return { lo: s0 / 8, hi: Math.max(top * 4, s0 * 2) }
}

// Where a price sits, 0 to 100.
export function xOf (sc: PriceScale, v: number): number {
  if (!(v > sc.lo)) return 0
  if (v >= sc.hi) return 100
  return Math.log(v / sc.lo) / Math.log(sc.hi / sc.lo) * 100
}

// The price at a spot, the other way round.
export function vOf (sc: PriceScale, x: number): number {
  const t = Math.min(100, Math.max(0, x)) / 100
  return sc.lo * (sc.hi / sc.lo) ** t
}

export interface RulerSeg {
  key: number
  a: number
  b: number
  name: string
  // The step's label look: background, color, borderColor.
  css: Record<string, string>
  off?: boolean
  cur?: boolean
  title?: string
  // Squeezed out by the line (greyed tag, hatched stretch), or Faint's zone.
  ghost?: boolean
  zone?: boolean
  // Hatch in its edge colour over its own colour (a dark step, Small).
  lightEdge?: boolean
  // The step's on/off eye on its tag; a tag that opens the step's settings.
  eye?: { on: boolean, label: string, title?: string, attrs?: Record<string, unknown> }
  clickable?: boolean
  tagAttrs?: Record<string, unknown>
  nameAttrs?: Record<string, unknown>
  stretchAttrs?: Record<string, unknown>
}

// The steps' segments: Faint (under Small), then Small to Tink, each from its
// start to the next one's.
export function segsOf (sc: PriceScale, starts: readonly number[], name: (s: number) => string, css: (s: number) => Record<string, string>): RulerSeg[] {
  const out: RulerSeg[] = [{ key: 0, a: 0, b: xOf(sc, starts[0]), name: name(0), css: css(0) }]
  for (let s = 1; s <= 5; s++) out.push({ key: s, a: xOf(sc, starts[s - 1]), b: s < 5 ? xOf(sc, starts[s]) : 100, name: name(s), css: css(s) })
  return out
}

// The rulers as tiles (Guy 2026-11-30: "buggy as hell" at Uber plus, steps
// drawn on top of each other and a sliver between Normal and Decent). Every
// step gets exactly one slot, left to right, no gaps and no overlaps, each at
// least as wide as its name (and its eye): Faint, then the steps Strictness
// squeezes out side by side in the zone under the line, then the steps that
// show, each as wide as its price range allows. Prices map onto the tiles
// piecewise (log inside each tile), so handles, needles and joins sit on the
// tile edges.
export interface Tile {
  // 0 Faint, 1 Small ... 5 Tink.
  step: number
  // Squeezed out by the line: greyed in the zone under it.
  ghost: boolean
  a: number
  b: number
  // Too narrow for the full name: its first letter.
  short: boolean
}
export interface TileJoin {
  // The step that starts here, its handle (0 is the line) and price.
  step: number
  handle: number
  value: number
  x: number
}
export interface Tiled {
  tiles: Tile[]
  joins: TileJoin[]
  x: (v: number) => number
  v: (x: number) => number
}
export interface TileOpts {
  // The bar's width in px, and each tile's least width in px: the full name,
  // or the letter (the least that still reads).
  width: number
  minPx: (step: number, ghost: boolean, short: boolean) => number
  // The log scale's ends.
  lo: number
  hi: number
  // Each step's own start price (Small to Tink), before the line holds it:
  // a squeezed step keeps the width it would have had (Guy 2026-11-30).
  own?: readonly number[]
}

// Steps with a price range of their own; the others are squeezed out.
export function stepsShown (starts: readonly number[]): { shown: number[], squeezed: number[] } {
  const shown: number[] = []
  const squeezed: number[] = []
  for (let s = 1; s <= 5; s++) {
    if (s === 5 || starts[s] > starts[s - 1] + 1e-9) shown.push(s)
    else squeezed.push(s)
  }
  return { shown, squeezed }
}

// Widths at least `min`, the rest shared by `nat` (water filling), summing to 100.
function fill (nat: number[], min: number[]): number[] {
  const total = min.reduce((a, b) => a + b, 0)
  if (total >= 100) return min.map(m => m / total * 100)
  const fixed = new Set<number>()
  for (let pass = 0; pass <= nat.length; pass++) {
    const free = nat.map((n, i) => fixed.has(i) ? 0 : n).reduce((a, b) => a + b, 0)
    const room = 100 - [...fixed].reduce((a, i) => a + min[i], 0)
    if (free <= 0) {
      // Nothing left to stretch: share the room by the minimums.
      const rest = nat.map((_, i) => i).filter(i => !fixed.has(i))
      const w = min.slice()
      const extra = (room - rest.reduce((a, i) => a + min[i], 0)) / Math.max(1, rest.length)
      for (const i of rest) w[i] = min[i] + extra
      if (!rest.length) { const k = 100 / w.reduce((a, b) => a + b, 0); return w.map(x => x * k) }
      return w
    }
    const k = room / free
    const under = nat.map((n, i) => i).filter(i => !fixed.has(i) && nat[i] * k < min[i])
    if (!under.length) return nat.map((n, i) => fixed.has(i) ? min[i] : n * k)
    for (const i of under) fixed.add(i)
  }
  return min.map(m => m / total * 100)
}

export function tilesOf (starts: readonly number[], o: TileOpts): Tiled {
  const lg = (v: number) => Math.log(Math.max(v, 1e-9))
  // The ends always outside the line and Tink, so every join maps.
  const own = o.own ?? starts
  const lo = Math.min(o.lo, Math.max(Math.min(starts[0], ...own.filter(v => v > 0)), 1e-6) / 2)
  const hi = Math.max(o.hi, starts[4] * 1.25)
  const span = lg(hi) - lg(lo)
  const clampV = (v: number) => Math.min(Math.max(v, lo), hi)
  const frac = (a: number, b: number) => Math.max(0, (lg(clampV(b)) - lg(clampV(a))) / span * 100)
  const { shown, squeezed } = stepsShown(starts)
  const line = starts[0]
  // Squeezed steps keep their own price range under the line: from their own
  // price to the next squeezed one's (or the line), in order.
  const gFrom: number[] = []
  for (const s of squeezed) gFrom.push(Math.min(line, Math.max(own[s - 1], gFrom[gFrom.length - 1] ?? 0)))
  const zoneFrom = gFrom.length ? Math.min(...gFrom) : line
  const order = [{ step: 0, ghost: false }, ...squeezed.map(step => ({ step, ghost: true })), ...shown.map(step => ({ step, ghost: false }))]
  const nat = order.map((t, i) => {
    if (t.step === 0) return frac(lo, zoneFrom)
    if (t.ghost) { const g = i - 1; return frac(gFrom[g], g + 1 < gFrom.length ? gFrom[g + 1] : line) }
    return frac(starts[t.step - 1], t.step < 5 ? starts[shown[shown.indexOf(t.step) + 1] - 1] : hi)
  })
  const pct = (px: number) => px / Math.max(1, o.width) * 100
  const full = order.map(t => pct(o.minPx(t.step, t.ghost, false)))
  // Every tile as wide as its prices give it; only one too narrow to read
  // gets the least width (its letter).
  const w = fill(nat, order.map(t => pct(o.minPx(t.step, t.ghost, true))))
  let at = 0
  const tiles: Tile[] = order.map((t, i) => {
    const a = at
    at += w[i]
    return { ...t, a, b: i === order.length - 1 ? 100 : at, short: w[i] + 1e-6 < full[i] }
  })
  const zoneEnd = tiles[squeezed.length].b
  const joins: TileJoin[] = shown.map((s, i) => i === 0
    ? { step: s, handle: 0, value: starts[0], x: zoneEnd }
    : { step: s, handle: s - 1, value: starts[s - 1], x: tiles.find(t => t.step === s && !t.ghost)!.a })
  // Breakpoints, log price to spot.
  const all: Array<[number, number]> = [[lg(lo), 0], ...joins.map((j): [number, number] => [lg(j.value), j.x]), [lg(hi), 100]]
  const pts = all.filter((p, i) => i === 0 || p[0] > all[i - 1][0])
  const x = (v: number) => {
    const l = lg(v)
    if (l <= pts[0][0]) return 0
    for (let i = 1; i < pts.length; i++) {
      if (l <= pts[i][0]) return pts[i - 1][1] + (l - pts[i - 1][0]) / (pts[i][0] - pts[i - 1][0]) * (pts[i][1] - pts[i - 1][1])
    }
    return 100
  }
  const v = (px: number) => {
    const p = Math.min(100, Math.max(0, px))
    for (let i = 1; i < pts.length; i++) {
      if (p <= pts[i][1] && pts[i][1] > pts[i - 1][1]) return Math.exp(pts[i - 1][0] + (p - pts[i - 1][1]) / (pts[i][1] - pts[i - 1][1]) * (pts[i][0] - pts[i - 1][0]))
    }
    return hi
  }
  return { tiles, joins, x, v }
}
