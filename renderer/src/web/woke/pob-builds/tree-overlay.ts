// What the build tree overlay draws: the active build's nodes and lines, in
// tree coordinates, with sample points along each line so the main process
// can tell which are already lit (allocated) in game.
import type { TreeMarks, TreeStroke } from '@ipc/types'
import type { TreeArt, TreeNode } from './passive-tree'
import { NODE_RADIUS } from './passive-tree'

// Drawn in game and read by the fit (main/src/woke/tree-fit.ts). Wormholes
// are the atlas tree's own (points you spend); the passive tree has none.
const FIT_KINDS = new Set(['small', 'notable', 'key', 'jewel', 'mastery', 'start', 'wormhole'])

export function fitPoints (nodes: Map<number, TreeNode>): { x: number[], y: number[], r: number[] } {
  const out = { x: [] as number[], y: [] as number[], r: [] as number[] }
  for (const n of nodes.values()) {
    if (!FIT_KINDS.has(n.kind)) continue
    out.x.push(n.x)
    out.y.push(n.y)
    out.r.push(NODE_RADIUS[n.kind] ?? 40)
  }
  return out
}

export interface BuildLine {
  a: number
  b: number
  // Set when the line follows an orbit: its centre and radius.
  arc: { cx: number, cy: number, r: number, from: number, to: number, ccw: boolean } | null
}

export interface BuildPath {
  // Build nodes the game draws (masteries and ascendancy left out).
  nodes: TreeNode[]
  lines: BuildLine[]
}

export function buildPath (all: Map<number, TreeNode>, ids: number[], art: TreeArt): BuildPath {
  const inBuild = new Set(ids)
  const drawn = (n: TreeNode | undefined): n is TreeNode => n != null && FIT_KINDS.has(n.kind) && n.kind !== 'mastery'
  const nodes = ids.map(id => all.get(id)).filter(drawn)
  const lines: BuildLine[] = []
  const seen = new Set<string>()
  for (const n of nodes) {
    for (const id of n.out) {
      const m = all.get(id)
      if (!drawn(m) || !inBuild.has(id)) continue
      // Paired atlas gateways: linked, but no line on screen (tree-draw.ts).
      if (n.kind === 'wormhole' && m.kind === 'wormhole') continue
      const key = n.id < m.id ? `${n.id}-${m.id}` : `${m.id}-${n.id}`
      if (seen.has(key)) continue
      seen.add(key)
      lines.push({ a: n.id, b: m.id, arc: arcOf(n, m, art) })
    }
  }
  return { nodes, lines }
}

// Same rule as tree-draw.ts: nodes on one orbit of one group join along it.
function arcOf (n: TreeNode, m: TreeNode, art: TreeArt): BuildLine['arc'] {
  const g = n.group === m.group && n.radius === m.radius && n.radius > 0 ? art.groups[n.group] : null
  if (!g) return null
  let turn = m.angle - n.angle
  while (turn > Math.PI) turn -= 2 * Math.PI
  while (turn < -Math.PI) turn += 2 * Math.PI
  return { cx: g[0], cy: g[1], r: n.radius, from: n.angle - Math.PI / 2, to: n.angle - Math.PI / 2 + turn, ccw: turn < 0 }
}

// Points along the middle of each line (clear of the node frames), flat x, y.
export function probesOf (path: BuildPath, all: Map<number, TreeNode>, at = [0.35, 0.42, 0.5, 0.58, 0.65]): number[][] {
  return path.lines.map(l => {
    const out: number[] = []
    for (const t of at) {
      if (l.arc) {
        const a = l.arc.from + (l.arc.to - l.arc.from) * t
        out.push(l.arc.cx + Math.cos(a) * l.arc.r, l.arc.cy + Math.sin(a) * l.arc.r)
      } else {
        const a = all.get(l.a)!
        const b = all.get(l.b)!
        out.push(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
      }
    }
    return out
  })
}

// ---- nodes taken in game that the build doesn't have ----

// Every line the game draws between two passives, outside the build: when
// one is lit, a point was spent there.
export function offBuildLines (all: Map<number, TreeNode>, ids: number[], art: TreeArt): BuildLine[] {
  const inBuild = new Set(ids)
  const every = buildPath(all, [...all.keys()], art).lines
  return every.filter(l => !(inBuild.has(l.a) && inBuild.has(l.b)))
}

// Points along most of each line, flat x, y. The main process skips any that
// land on a node's frame, so these may run close to the ends.
export function lineProbes (lines: BuildLine[], all: Map<number, TreeNode>): number[][] {
  return probesOf({ nodes: [], lines }, all, [0.12, 0.22, 0.32, 0.42, 0.5, 0.58, 0.68, 0.78, 0.88])
}

// The nodes to refund: off the build, joined by lit lines to something known
// to be taken (taken: the build's lit nodes and its class start). A lit line
// with no such link is left out: likely gold art read as a line, or a branch
// leaving the screen we can't follow. keep: nodes you'd take later anyway
// (a later tree of a levelling guide), never told to refund.
export function refundNodes (lines: BuildLine[], lit: boolean[], taken: Set<number>, keep: Set<number>): Set<number> {
  const next = new Map<number, number[]>()
  const link = (a: number, b: number) => { const l = next.get(a); if (l) l.push(b); else next.set(a, [b]) }
  lines.forEach((l, i) => { if (lit[i]) { link(l.a, l.b); link(l.b, l.a) } })
  const reached = new Set<number>()
  const queue = [...taken].filter(id => next.has(id))
  for (const id of queue) reached.add(id)
  while (queue.length) {
    const id = queue.pop()!
    for (const m of next.get(id) ?? []) {
      if (reached.has(m)) continue
      reached.add(m)
      queue.push(m)
    }
  }
  const out = new Set<number>()
  for (const id of reached) if (!taken.has(id) && !keep.has(id)) out.add(id)
  return out
}

// A node is taken when a lit line touches it; a class or ascendancy start
// always is.
export function takenNodes (path: BuildPath, lit: boolean[]): Set<number> {
  const taken = new Set<number>()
  path.lines.forEach((l, i) => { if (lit[i]) { taken.add(l.a); taken.add(l.b) } })
  for (const n of path.nodes) if (n.kind === 'start' || n.kind === 'ascstart') taken.add(n.id)
  return taken
}

// ---- the ascendancy, in its bubble on the tree ----

export { placeAscendancies } from './asc-layout'

const ASC_RADIUS: Record<string, number> = { asc: 40, ascstart: 40 }
const ASC_NOTABLE_RADIUS = 60

// The build's ascendancy: the one most of its ascendancy points are in, so a
// bloodline's one or two points don't win over the class's own. Null when it
// has none, or the data is older than ascendancy positions.
export function buildAscendancy (all: Map<number, TreeNode>, ids: number[]): string | null {
  const count = new Map<string, number>()
  for (const id of ids) {
    const n = all.get(id)
    if (n?.kind === 'asc' && n.asc) count.set(n.asc, (count.get(n.asc) ?? 0) + 1)
  }
  let best: string | null = null
  for (const [asc, n] of count) if (best == null || n > count.get(best)!) best = asc
  return best
}

export function ascRadius (n: TreeNode): number {
  return n.name ? ASC_NOTABLE_RADIUS : ASC_RADIUS[n.kind] ?? 40
}

// The build's path through its ascendancy, its start included.
export function ascPath (all: Map<number, TreeNode>, ids: number[], art: TreeArt, asc: string): BuildPath {
  const inBuild = new Set(ids)
  const nodes: TreeNode[] = []
  for (const n of all.values()) {
    // The start is never in a build's list, yet every path leaves from it.
    if (n.asc === asc && (inBuild.has(n.id) || n.kind === 'ascstart')) nodes.push(n)
  }
  const here = new Set(nodes.map(n => n.id))
  const lines: BuildLine[] = []
  const seen = new Set<string>()
  for (const n of nodes) {
    for (const id of n.out) {
      const m = all.get(id)
      if (!m || !here.has(id)) continue
      const key = n.id < m.id ? `${n.id}-${m.id}` : `${m.id}-${n.id}`
      if (seen.has(key)) continue
      seen.add(key)
      lines.push({ a: n.id, b: m.id, arc: arcOf(n, m, art) })
    }
  }
  // Its start isn't a point to take, and only shows where a line leaves it.
  return { nodes: nodes.filter(n => n.kind !== 'ascstart' || lines.some(l => l.a === n.id || l.b === n.id)), lines }
}

// ---- the drawing, on this page or by the native app ----

export const REFUND = 'rgba(235, 64, 52, 0.95)'

export function lineMarks (lines: BuildLine[], all: Map<number, TreeNode>): number[][] {
  return lines.map(l => {
    if (l.arc) return [l.arc.cx, l.arc.cy, l.arc.r, l.arc.from, l.arc.to]
    const a = all.get(l.a)!
    const b = all.get(l.b)!
    return [a.x, a.y, b.x, b.y]
  })
}
export function ringMarks (nodes: TreeNode[]): number[][] {
  return nodes.map(n => [n.x, n.y, n.kind === 'asc' || n.kind === 'ascstart' ? ascRadius(n) : NODE_RADIUS[n.kind] ?? 40])
}
// Taken in game, not in the plan: red over the lit line and a ring with a
// cross, the game's own refund colour.
export function refundMarks (lit: BuildLine[], refund: Set<number>, all: Map<number, TreeNode>): TreeStroke[] {
  if (!refund.size) return []
  const nodes = [...refund].map(id => all.get(id)).filter(n => n != null)
  return [{ colour: REFUND, lines: lineMarks(lit, all) }, { colour: REFUND, rings: ringMarks(nodes), cross: true }]
}

// The canvas covers the game window.
export function paintMarks (el: HTMLCanvasElement, { view, strokes }: TreeMarks) {
  const W = Math.round(window.innerWidth * devicePixelRatio)
  const H = Math.round(window.innerHeight * devicePixelRatio)
  if (el.width !== W || el.height !== H) { el.width = W; el.height = H }
  const ctx = el.getContext('2d')!
  ctx.clearRect(0, 0, W, H)
  // Game pixels to canvas pixels.
  const k = W / view.width
  const z = view.zoom * k
  const X = (x: number) => x * z + view.ox * k
  const Y = (y: number) => y * z + view.oy * k
  ctx.lineCap = 'round'
  ctx.shadowColor = 'rgba(0, 0, 0, 0.9)'
  ctx.shadowBlur = 4
  for (const s of strokes) {
    ctx.strokeStyle = s.colour
    if (s.lines) {
      ctx.lineWidth = Math.max(2.5, 11 * z)
      ctx.beginPath()
      for (const [a, b, c, d, e] of s.lines) {
        if (e == null) {
          ctx.moveTo(X(a), Y(b))
          ctx.lineTo(X(c), Y(d))
        } else {
          ctx.moveTo(X(a + c * Math.cos(d)), Y(b + c * Math.sin(d)))
          ctx.arc(X(a), Y(b), c * z, d, e, e < d)
        }
      }
      ctx.stroke()
    }
    ctx.lineWidth = Math.max(2, 8 * z) * (s.bold ? 1.5 : 1)
    for (const [cx, cy, size] of s.rings ?? []) {
      const r = size * 1.2 * z + 3
      const x = X(cx)
      const y = Y(cy)
      ctx.beginPath()
      ctx.arc(x, y, r, 0, 2 * Math.PI)
      if (s.cross) {
        const d = r * 0.5
        ctx.moveTo(x - d, y - d)
        ctx.lineTo(x + d, y + d)
        ctx.moveTo(x + d, y - d)
        ctx.lineTo(x - d, y + d)
      }
      ctx.stroke()
    }
  }
}
