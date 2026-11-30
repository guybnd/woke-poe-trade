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

export interface RulerSeg { key: number, a: number, b: number, name: string, css: Record<string, string>, off?: boolean, cur?: boolean, title?: string }

// The steps' segments: Faint (under Small), then Small to Tink, each from its
// start to the next one's.
export function segsOf (sc: PriceScale, starts: readonly number[], name: (s: number) => string, css: (s: number) => Record<string, string>): RulerSeg[] {
  const out: RulerSeg[] = [{ key: 0, a: 0, b: xOf(sc, starts[0]), name: name(0), css: css(0) }]
  for (let s = 1; s <= 5; s++) out.push({ key: s, a: xOf(sc, starts[s - 1]), b: s < 5 ? xOf(sc, starts[s]) : 100, name: name(s), css: css(s) })
  return out
}
