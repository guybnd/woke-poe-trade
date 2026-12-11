// The prices under the one ruler's joins (LootRuler) never sit on top of each
// other. Stretches can be narrow (PoE 2's Currency ruler on the Alt+F card:
// ten steps in about 380 px), so a price that would run into a neighbour is
// left out and its price goes into the stretch's hover instead. The current
// step's joins and the item's own step's joins are placed first and always kept.
export interface JoinLike { x: number, text: string, sub?: string, cur?: boolean }
export interface SegLike { a: number, b: number, cur?: boolean }

// Space kept between two prices, px.
export const JOIN_GAP = 4

// A price near an edge hangs inward, so it never runs off the bar.
export const joinEdge = (x: number): 'left' | 'mid' | 'right' => x < 6 ? 'left' : x > 94 ? 'right' : 'mid'

const near = (a: number, b: number) => Math.abs(a - b) < 0.01

// A join at the edge of the current step (or itself marked current).
export function keyJoin (j: JoinLike, segs: readonly SegLike[]): boolean {
  return !!j.cur || segs.some(s => s.cur && (near(s.a, j.x) || near(s.b, j.x)))
}

// Which joins show (true) at ruler width `W` px; `measure` gives a text's width in px.
export function thinJoins (joins: readonly JoinLike[], segs: readonly SegLike[], W: number, measure: (t: string) => number): boolean[] {
  const boxes = joins.map((j, i) => {
    const w = measure(j.text) + (j.sub ? 3 + measure(j.sub) : 0)
    const px = j.x / 100 * W
    const e = joinEdge(j.x)
    const l = e === 'left' ? px - 2 : e === 'right' ? px - w + 2 : px - w / 2
    return { i, l, r: l + w, key: keyJoin(j, segs) }
  })
  const kept: Array<{ l: number, r: number }> = []
  const shown = joins.map(() => false)
  const byX = [...boxes].sort((a, b) => a.l - b.l)
  for (const b of [...byX.filter(b => b.key), ...byX.filter(b => !b.key)]) {
    if (!b.key && kept.some(k => b.l < k.r + JOIN_GAP && b.r + JOIN_GAP > k.l)) continue
    kept.push(b)
    shown[b.i] = true
  }
  return shown
}

// A stretch's hover naming the prices left out at its edges, or undefined.
export function droppedTitle (seg: SegLike & { name: string }, joins: readonly JoinLike[], shown: readonly boolean[]): string | undefined {
  const from = joins.find((j, i) => !shown[i] && near(j.x, seg.a))
  const to = joins.find((j, i) => !shown[i] && near(j.x, seg.b))
  if (!from && !to) return undefined
  if (from && to) return `${seg.name}: ${from.text} to ${to.text}`
  return from ? `${seg.name} from ${from.text}` : `${seg.name} up to ${to!.text}`
}
