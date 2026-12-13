// Drawing PoE 2's tree (BuildTreePoe2.vue) without stalling the overlay.
// The overlay draws without the graphics card unless the player turns it on,
// so a full redraw of every node's art costs tens of milliseconds, more on a
// big screen. The tree is drawn into a cache a little bigger than the panel
// and panning moves that picture; only zooming or a change to what's taken
// draws it again. Hovering draws on a layer of its own. Art smaller than a
// few screen pixels is drawn as dots, in one path per colour.
import type { Poe2PassiveTree, Poe2TreeNode } from '@/assets/data/poe2/passive-tree'
import type { TreeNode, View } from '../passive-tree'
import { frameOf, iconSizeOf } from './tree-art'
import type { Poe2TreeArt } from './tree-art'
import { HOLE, nodeRadius } from './tree-view'

// Art whose radius is under this many screen pixels is drawn as a dot.
export const SPECK = 3
// The cache reaches this many canvas pixels past each edge of the panel.
export const PAD = 320
// The middle illustration's radius in tree units: inside the medallion's gold
// ring, around the build's ascendancy (HOLE).
export const MIDDLE_RADIUS = HOLE - 10

// The radius a node's art covers in tree units; 0 when it has none.
// `k`: the ascendancy's shrink (ascendancyScale) for its placed nodes.
export function artRadius (a: Poe2TreeArt, raw: Poe2TreeNode, n: TreeNode, on: boolean, k: number): number {
  const s = n.placed ? k : 1
  if (raw.kind === 'start') return startRadius(a) * s
  const frame = frameOf(raw, on)
  const fu = frame ? a.file.frames[frame] : undefined
  if (fu) return fu[0] / 2 * s
  const size = iconSizeOf({ kind: raw.kind, icon: n.icon || raw.icon })
  return size ? a.file.icons[size] / 2 * s : 0
}

// A class start: the game's small round socket, a little bigger than an
// ascendancy's start, on the medallion's band.
export function startRadius (a: Poe2TreeArt): number {
  const u = a.file.frames.ascStart
  return u ? u[0] * 0.8 : 40
}

// The node's radius for the mouse: its art when the art is drawn, else its
// dot. A placed ascendancy node's dot shrinks with its ascendancy (k), as drawn.
export function hoverRadius (a: Poe2TreeArt | null, raw: Poe2TreeNode | undefined, n: TreeNode, k: number): number {
  const base = nodeRadius(n) * (n.placed ? k : 1)
  if (!base) return 0
  if (!a || !raw) return base
  return Math.max(base, artRadius(a, raw, n, true, k))
}

// Whether art this big (tree units) reads at this zoom.
export function artShows (radius: number, zoom: number, px: number): boolean {
  return radius * zoom >= SPECK * px
}

// The part of the tree the cache covers, in canvas pixels of the panel, and
// the pixel ratio it was drawn at (line widths and dot sizes follow it).
export interface CacheBox { zoom: number, ox: number, oy: number, w: number, h: number, px: number }

// Where a cache for this view sits: the panel plus PAD on each side.
export function cacheBoxFor (v: View, width: number, height: number, px: number, pad = PAD): CacheBox {
  return { zoom: v.zoom, ox: v.ox + pad, oy: v.oy + pad, w: width + 2 * pad, h: height + 2 * pad, px }
}

// Whether a cache drawn at `box` still covers the panel at view `v`: same
// zoom and pixel ratio, and panned less than its padding.
export function cacheCovers (box: CacheBox | null, v: View, width: number, height: number, px: number, pad = PAD): boolean {
  if (!box || box.zoom !== v.zoom || box.px !== px) return false
  const dx = box.ox - pad - v.ox
  const dy = box.oy - pad - v.oy
  return Math.abs(dx) <= pad && Math.abs(dy) <= pad && box.w >= width + 2 * pad && box.h >= height + 2 * pad
}

// Whether the cache, scaled to view `v`, still fills the whole panel (and
// was drawn at this pixel ratio).
export function scaledCovers (box: CacheBox, v: View, width: number, height: number, px: number): boolean {
  if (box.px !== px) return false
  const s = v.zoom / box.zoom
  const x = v.ox - box.ox * s
  const y = v.oy - box.oy * s
  return x <= 0 && y <= 0 && x + box.w * s >= width && y + box.h * s >= height
}

export interface DrawState {
  box: CacheBox | null
  // The cache shows what the tree shows now.
  fresh: boolean
  // The view was last changed by the mouse wheel.
  wheeling: boolean
  view: View
  width: number
  height: number
  px: number
}

// What a frame does with the cache: 'blit' it as it is, show it 'scaled'
// while the wheel turns (drawn sharp once it rests), or 'paint' the tree
// again. `wheeling`: whether the wheel's stand-in is still showing after it.
// While the wheel turns the scaled picture always stands in, even once it no
// longer fills the panel (the plain ground shows at the edges): a full paint
// is CPU-only and costs too much every few notches of a fast zoom-out. A
// pixel ratio change still paints. A frame the cache covers ends the wheel,
// so a notch that changed nothing (at max or min zoom) doesn't leave a later
// Fit blurred.
export function drawPlan (s: DrawState): { plan: 'blit' | 'scaled' | 'paint', wheeling: boolean } {
  const { box, view: v, width, height, px } = s
  if (s.fresh && cacheCovers(box, v, width, height, px)) return { plan: 'blit', wheeling: false }
  if (s.wheeling && s.fresh && box && box.zoom !== v.zoom && box.px === px) return { plan: 'scaled', wheeling: true }
  return { plan: 'paint', wheeling: false }
}

// Draws the cache onto the panel at view `v`, scaled when the zoom has moved
// on since it was drawn (shown until the next one is ready).
export function blitCache (g: CanvasRenderingContext2D, cache: CanvasImageSource, box: CacheBox, v: View) {
  const s = v.zoom / box.zoom
  // A tree point p sits at box.ox + p*box.zoom in the cache, v.ox + p*v.zoom on the panel.
  g.drawImage(cache, v.ox - box.ox * s, v.oy - box.oy * s, box.w * s, box.h * s)
}

export interface PaintInput {
  g: CanvasRenderingContext2D
  // Where the tree sits: canvas pixels = tree units * zoom + offset.
  view: View
  width: number
  height: number
  px: number
  tree: Map<number, TreeNode>
  data: Poe2PassiveTree
  art: Poe2TreeArt | null
  // The picture in the middle (the build's ascendancy, else its class).
  middle: CanvasImageSource | null
  // The build's ascendancy is drawn in the middle.
  ascendancy: boolean
  ascScale: number
  // A node's colour: taken, added, removed; null when not taken.
  colour: (id: number) => string | null
  // Comparing with a tree before this one.
  comparing: boolean
  // The weapon set a node is bought with, when taken.
  setOf: (id: number) => number | undefined
  // A passive of the weapon set you don't hold.
  idle: (id: number) => boolean
  setColour: (set: number) => string
}

export const COLOUR = {
  link: 'rgba(120, 110, 95, 0.35)',
  linkOn: '#c8a050',
  add: '#5ec26a',
  remove: '#e05a4a',
  node: 'rgba(90, 84, 74, 0.9)',
  nodeOn: '#d9b25f',
  lit: '#7fd4ff'
}
// The weapon set you don't hold, on the tree.
export const FADED = 0.3

// Draws the tree (no background, no hover) at d.view onto d.g.
export function paintTree (d: PaintInput) {
  const { g, view: v, width, height, px, tree: t, data, art: a } = d
  g.setTransform(v.zoom, 0, 0, v.zoom, v.ox, v.oy)
  g.imageSmoothingEnabled = true
  g.imageSmoothingQuality = 'high'
  if (a) {
    // The medallion the class starts sit on.
    const m = a.file.sheets.frames.coords.centre
    const [mw, mh] = a.file.frames.centre ?? [0, 0]
    if (m) g.drawImage(a.frames, m[0], m[1], m[2], m[3], -mw / 2, -mh / 2, mw, mh)
  }
  if (d.middle || d.ascendancy) {
    // The build's ascendancy or class picture inside the medallion's ring;
    // darkened under the ascendancy's passives so they read.
    g.save()
    g.beginPath()
    g.arc(0, 0, MIDDLE_RADIUS, 0, 2 * Math.PI)
    g.clip()
    if (d.middle) g.drawImage(d.middle, -MIDDLE_RADIUS, -MIDDLE_RADIUS, 2 * MIDDLE_RADIUS, 2 * MIDDLE_RADIUS)
    if (d.ascendancy) {
      g.fillStyle = d.middle ? 'rgba(10, 9, 8, 0.55)' : 'rgba(10, 9, 8, 0.82)'
      g.fillRect(-MIDDLE_RADIUS, -MIDDLE_RADIUS, 2 * MIDDLE_RADIUS, 2 * MIDDLE_RADIUS)
    }
    g.restore()
  }

  // Off the canvas by more than this (tree units) isn't drawn.
  const margin = Math.max(300, 12 * px / v.zoom)
  const x0 = -v.ox / v.zoom - margin
  const y0 = -v.oy / v.zoom - margin
  const x1 = (width - v.ox) / v.zoom + margin
  const y1 = (height - v.oy) / v.zoom + margin
  const seen = (n: { x: number, y: number }) => n.x >= x0 && n.x <= x1 && n.y >= y0 && n.y <= y1

  // Links, one path per look: grey, or lit when both ends are taken.
  const paths = new Map<string, Path2D>()
  const pathOf = (key: string) => { let p = paths.get(key); if (!p) { p = new Path2D(); paths.set(key, p) } return p }
  for (const link of data.file.links) {
    const na = t.get(link[0])
    const nb = t.get(link[1])
    if (!na || !nb || na.kind === 'mastery' || nb.kind === 'mastery' || na.option || nb.option) continue
    // Only links on one side of the tree: main tree, or this ascendancy.
    if ((na.asc != null) !== (nb.asc != null)) continue
    if ((na.asc != null && !na.placed) || (nb.asc != null && !nb.placed)) continue
    if (!seen(na) && !seen(nb)) continue
    if (data.node(link[0])?.hideLinks || data.node(link[1])?.hideLinks) continue
    const ca = d.colour(na.id)
    const cb = d.colour(nb.id)
    const on = ca && cb ? (ca === COLOUR.remove || cb === COLOUR.remove ? COLOUR.remove : ca === COLOUR.add || cb === COLOUR.add ? COLOUR.add : COLOUR.linkOn) : null
    const faded = on != null && (d.idle(na.id) || d.idle(nb.id))
    const p = pathOf(`${on ?? COLOUR.link}|${faded ? 1 : 0}`)
    if (link.length === 4 && na.asc == null) {
      // An arc around its group's centre, the short way.
      const [, , cx, cy] = link
      const r = Math.hypot(na.x - cx, na.y - cy)
      const s = Math.atan2(na.y - cy, na.x - cx)
      let sweep = Math.atan2(nb.y - cy, nb.x - cx) - s
      if (sweep > Math.PI) sweep -= 2 * Math.PI
      if (sweep < -Math.PI) sweep += 2 * Math.PI
      p.moveTo(na.x, na.y)
      p.arc(cx, cy, r, s, s + sweep, sweep < 0)
    } else {
      p.moveTo(na.x, na.y)
      p.lineTo(nb.x, nb.y)
    }
  }
  g.lineCap = 'round'
  // Grey first, so the build's lit path sits on top.
  const grey = (k: string) => k.startsWith(`${COLOUR.link}|`) ? 0 : 1
  for (const [key, p] of [...paths].sort(([x], [y]) => grey(x) - grey(y))) {
    const [colour, faded] = key.split('|')
    const on = colour !== COLOUR.link
    g.strokeStyle = colour
    g.globalAlpha = faded === '1' ? FADED : 1
    // In screen pixels, so the build reads at any zoom.
    g.lineWidth = Math.max(on ? 14 : 6, (on ? 3 : 1.2) * px / v.zoom)
    g.stroke(p)
  }
  g.globalAlpha = 1

  // Nodes: the game's art where it reads; dots, one path per colour, where
  // it's a speck. A taken node's dot never gets smaller than a few pixels, so
  // the build stands out zoomed out.
  const dots = new Map<string, Path2D>()
  const rings: Array<() => void> = []
  for (const n of t.values()) {
    const base = nodeRadius(n)
    if (!base || !seen(n)) continue
    const raw = data.node(n.id)
    const col = d.colour(n.id)
    const on = col === COLOUR.nodeOn || col === COLOUR.add
    const set = d.setOf(n.id)
    const faded = set != null && d.idle(n.id)
    const r = a && raw ? artRadius(a, raw, n, on, d.ascScale) : 0
    let drawn = 0
    if (a && raw && r && artShows(r, v.zoom, px)) {
      g.globalAlpha = faded ? FADED : 1
      drawn = drawArt(g, a, raw, n, on, d.ascScale)
      g.globalAlpha = 1
    }
    if (!drawn) {
      const dr = Math.max(base * (n.placed ? d.ascScale : 1), (col ? 3.5 : 1.5) * px / v.zoom)
      const p = dotPath(dots, `${col ?? COLOUR.node}|${faded ? 1 : 0}`)
      if (n.kind === 'key') {
        p.moveTo(n.x, n.y - dr); p.lineTo(n.x + dr, n.y); p.lineTo(n.x, n.y + dr); p.lineTo(n.x - dr, n.y); p.closePath()
      } else {
        p.moveTo(n.x + dr, n.y)
        p.arc(n.x, n.y, dr, 0, 2 * Math.PI)
      }
    }
    const rr = drawn || Math.max(base * (n.placed ? d.ascScale : 1), (col ? 3.5 : 1.5) * px / v.zoom)
    // New and lost points stand out from what you have.
    if (drawn && d.comparing && (col === COLOUR.add || col === COLOUR.remove)) {
      rings.push(() => ring(g, n, rr, col, Math.max(rr * 0.12, 2 * px / v.zoom), 1))
    }
    // A weapon set passive: a ring in its set's colour (PoB 2's colours).
    if (set) rings.push(() => ring(g, n, rr, d.setColour(set), Math.max(rr * 0.35, 2 * px / v.zoom), faded ? FADED : 1))
  }
  for (const [key, p] of dots) {
    const [colour, faded] = key.split('|')
    g.fillStyle = colour
    g.globalAlpha = faded === '1' ? FADED : 1
    g.fill(p)
  }
  g.globalAlpha = 1
  for (const draw of rings) draw()
  g.globalAlpha = 1
}

function dotPath (dots: Map<string, Path2D>, key: string): Path2D {
  let p = dots.get(key)
  if (!p) { p = new Path2D(); dots.set(key, p) }
  return p
}

function ring (g: CanvasRenderingContext2D, n: TreeNode, r: number, colour: string, width: number, alpha: number) {
  g.beginPath()
  g.arc(n.x, n.y, r, 0, 2 * Math.PI)
  g.strokeStyle = colour
  g.lineWidth = width
  g.globalAlpha = alpha
  g.stroke()
}

// Draws a node's icon and frame from the game's art, on or off; returns the
// radius it covers in tree units (0: nothing to draw it with).
function drawArt (g: CanvasRenderingContext2D, a: Poe2TreeArt, raw: Poe2TreeNode, n: TreeNode, on: boolean, k: number): number {
  const s = n.placed ? k : 1
  if (raw.kind === 'start') {
    // A class start: the small round socket, lit on the build's own.
    const fc = a.file.sheets.frames.coords.ascStart
    if (!fc) return 0
    const r = startRadius(a) * s
    const was = g.globalAlpha
    if (!on) g.globalAlpha = was * 0.45
    g.drawImage(a.frames, fc[0], fc[1], fc[2], fc[3], n.x - r, n.y - r, 2 * r, 2 * r)
    g.globalAlpha = was
    return r
  }
  const frame = frameOf(raw, on)
  const fc = frame ? a.file.sheets.frames.coords[frame] : undefined
  const fu = frame ? a.file.frames[frame] : undefined
  const size = iconSizeOf({ kind: raw.kind, icon: n.icon || raw.icon })
  const coords = a.file.sheets.icons.coords
  const ic = size ? coords[`${size}:${n.icon}`] ?? coords[`${size}:${raw.icon}`] : undefined
  if (!fc && !ic) return 0
  if (ic && size) {
    const u = a.file.icons[size] * s
    g.drawImage(on ? a.icons : a.iconsOff, ic[0], ic[1], ic[2], ic[3], n.x - u / 2, n.y - u / 2, u, u)
  }
  if (fc && fu) g.drawImage(a.frames, fc[0], fc[1], fc[2], fc[3], n.x - fu[0] * s / 2, n.y - fu[1] * s / 2, fu[0] * s, fu[1] * s)
  return (fu ? fu[0] / 2 : (size ? a.file.icons[size] / 2 : 0)) * s
}
