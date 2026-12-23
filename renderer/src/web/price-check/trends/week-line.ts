// How far a curve runs level out of each point, as a part of the step to the next.
const LEVEL = 0.35

/** An SVG path through the points, edge to edge in a 100 by 100 box: min at the bottom, max at the top. */
export function smoothPath (points: number[], min: number, max: number): string {
  const round = (n: number) => Math.round(n * 100) / 100
  const step = 100 / Math.max(points.length - 1, 1)
  const x = (i: number) => round(i * step)
  const y = points.map(p => round(max > min ? (max - p) / (max - min) * 100 : 50))
  return y.map((yi, i) => i
    ? `C${round(x(i - 1) + step * LEVEL)},${y[i - 1]} ${round(x(i) - step * LEVEL)},${yi} ${x(i)},${yi}`
    : `M0,${yi}`).join(' ')
}
