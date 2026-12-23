// Draws the passive tree on a canvas with the game's own art. Thousands of
// sprites, so it only runs when the view or the trees change, never on hover.
import { drawnRadius, linkState, nodeState, NODE_RADIUS } from './passive-tree'
import type { NodeState, SpriteSheet, TreeArt, TreeNode, View } from './passive-tree'
import { spareSheet } from './spare-sheets'

// The art is cut at this fraction of tree size.
const ART_SCALE = 0.3835

export type Sheets = Map<string, HTMLImageElement>

function loadImage (url: string): Promise<HTMLImageElement | null> {
  return new Promise(resolve => {
    const img = new Image()
    img.onload = () => { resolve(img) }
    img.onerror = () => { resolve(null) }
    img.src = url
  })
}

// Loads what it can. A sheet that fails is drawn from the app's spare copy;
// with no spare it's left out, and what needs it falls back to a plain dot, so
// the tree still works offline.
export async function loadSheets (art: TreeArt): Promise<Sheets> {
  const spares = new Map(Object.values(art.sprites).map(s => [s.url, s.spare ?? spareSheet(s.url)]))
  const sheets: Sheets = new Map()
  await Promise.all(Array.from(spares, async ([url, spare]) => {
    const img = await loadImage(url) ?? (spare ? await loadImage(spare) : null)
    if (img) sheets.set(url, img)
  }))
  return sheets
}

export interface DrawInput {
  ctx: CanvasRenderingContext2D
  width: number
  height: number
  view: View
  // Canvas pixels per CSS pixel, for line widths.
  px: number
  nodes: Map<number, TreeNode>
  art: TreeArt
  sheets: Sheets
  from: Set<number>
  to: Set<number>
  colours: Record<'keep' | 'add' | 'remove' | 'off' | 'bg', string>
  // Round backdrops drawn under the lines: the ascendancy bubbles.
  bubbles?: Array<{ x: number, y: number, r: number }>
}

export function drawTree (d: DrawInput) {
  const { ctx, width, height, view, px, nodes, art, sheets, from, to, colours } = d
  const X = (x: number) => x * view.zoom + view.ox
  const Y = (y: number) => y * view.zoom + view.oy
  const state = (id: number) => nodeState(id, from, to)

  const sprite = (kind: string, key: string, x: number, y: number): boolean => {
    const sheet: SpriteSheet | undefined = art.sprites[kind]
    const img = sheet && sheets.get(sheet.url)
    const c = sheet?.coords[key]
    if (!img || !c) return false
    const w = c[2] / ART_SCALE * view.zoom
    const h = c[3] / ART_SCALE * view.zoom
    ctx.drawImage(img, c[0], c[1], c[2], c[3], X(x) - w / 2, Y(y) - h / 2, w, h)
    return true
  }

  ctx.fillStyle = colours.bg
  ctx.fillRect(0, 0, width, height)
  const bg = art.sprites.background
  const bgImg = bg && sheets.get(bg.url)
  if (bgImg) {
    const pattern = ctx.createPattern(bgImg, 'repeat')
    if (pattern) {
      ctx.fillStyle = pattern
      ctx.fillRect(0, 0, width, height)
    }
  }

  // Off screen by more than this is skipped: the biggest sprite's half width.
  const margin = 500 * view.zoom
  const onScreen = (x: number, y: number) => {
    const sx = X(x)
    const sy = Y(y)
    return sx > -margin && sx < width + margin && sy > -margin && sy < height + margin
  }

  const groupSheet = art.sprites.groupBackground
  const groupImg = groupSheet && sheets.get(groupSheet.url)
  if (groupImg) {
    for (const [x, y, key, half] of art.groups) {
      const c = groupSheet.coords[key]
      if (!c || !onScreen(x, y)) continue
      const w = c[2] / ART_SCALE * view.zoom
      const h = c[3] / ART_SCALE * view.zoom
      if (half) {
        ctx.drawImage(groupImg, c[0], c[1], c[2], c[3], X(x) - w / 2, Y(y) - h, w, h)
        ctx.save()
        ctx.translate(X(x), Y(y))
        ctx.scale(1, -1)
        ctx.drawImage(groupImg, c[0], c[1], c[2], c[3], -w / 2, -h, w, h)
        ctx.restore()
      } else {
        ctx.drawImage(groupImg, c[0], c[1], c[2], c[3], X(x) - w / 2, Y(y) - h / 2, w, h)
      }
    }
  }

  for (const b of d.bubbles ?? []) {
    ctx.beginPath()
    ctx.arc(X(b.x), Y(b.y), b.r * view.zoom, 0, 2 * Math.PI)
    ctx.fillStyle = colours.bg
    ctx.fill()
    ctx.strokeStyle = colours.off
    ctx.lineWidth = 2 * px
    ctx.stroke()
  }

  // Lines, dim first so lit ones sit on top. Nodes on one orbit of one group
  // join along the orbit, as in the game.
  const line = (lit: NodeState, colour: string, width: number) => {
    ctx.strokeStyle = colour
    ctx.lineWidth = width * px
    ctx.beginPath()
    for (const n of nodes.values()) {
      if (!drawnRadius(n) || n.kind === 'mastery') continue
      for (const id of n.out) {
        const m = nodes.get(id)
        if (!m || !drawnRadius(m) || m.kind === 'mastery') continue
        // A class start links to its ascendancies' starts: no line between.
        if ((n.kind === 'ascstart') !== (m.kind === 'ascstart') && (n.kind === 'start' || m.kind === 'start')) continue
        // The atlas's paired gateways (Mortal, Cryptic) link to each other,
        // but the game draws no line: one would run straight across the tree.
        if (n.kind === 'wormhole' && m.kind === 'wormhole') continue
        if (linkState(state(n.id), state(m.id)) !== lit) continue
        ctx.moveTo(X(n.x), Y(n.y))
        const centre = n.group === m.group && n.radius === m.radius && n.radius > 0 ? art.groups[n.group] : null
        if (centre) {
          let turn = m.angle - n.angle
          while (turn > Math.PI) turn -= 2 * Math.PI
          while (turn < -Math.PI) turn += 2 * Math.PI
          ctx.arc(X(centre[0]), Y(centre[1]), n.radius * view.zoom, n.angle - Math.PI / 2, m.angle - Math.PI / 2, turn < 0)
        } else {
          ctx.lineTo(X(m.x), Y(m.y))
        }
      }
    }
    ctx.stroke()
  }
  line('', colours.off, 1.5)
  line('remove', colours.remove, 3.5)
  line('keep', colours.keep, 3.5)
  line('add', colours.add, 4)

  // Masteries have no lit art here, so a ring says which you have.
  for (const n of nodes.values()) {
    if (n.kind !== 'mastery' || !onScreen(n.x, n.y)) continue
    sprite('masteryInactive', n.icon, n.x, n.y)
    const s = state(n.id)
    if (s) {
      ctx.beginPath()
      ctx.arc(X(n.x), Y(n.y), (NODE_RADIUS.mastery ?? 70) * view.zoom + px, 0, 2 * Math.PI)
      ctx.strokeStyle = s === 'add' ? colours.add : s === 'remove' ? colours.remove : colours.keep
      ctx.lineWidth = 2 * px
      ctx.stroke()
    }
  }

  for (const n of nodes.values()) {
    const r = drawnRadius(n)
    if (!r || n.kind === 'mastery' || !onScreen(n.x, n.y)) continue
    const s = state(n.id)
    const on = s === 'keep' || s === 'add'
    const drawn = drawNodeArt(sprite, n, on)
    if (!drawn) {
      ctx.beginPath()
      ctx.arc(X(n.x), Y(n.y), Math.max(2 * px, r * 0.55 * view.zoom), 0, 2 * Math.PI)
      ctx.fillStyle = s === 'keep' ? colours.keep : s === 'add' ? colours.add : s === 'remove' ? colours.remove : colours.off
      ctx.fill()
    }
    // New and lost points stand out from what you have.
    if (s === 'add' || s === 'remove') {
      ctx.beginPath()
      ctx.arc(X(n.x), Y(n.y), r * view.zoom + 2 * px, 0, 2 * Math.PI)
      ctx.strokeStyle = s === 'add' ? colours.add : colours.remove
      ctx.lineWidth = 2 * px
      ctx.stroke()
    }
  }
}

function drawNodeArt (sprite: (kind: string, key: string, x: number, y: number) => boolean, n: TreeNode, on: boolean): boolean {
  switch (n.kind) {
    case 'jewel':
      return sprite('frame', on ? 'JewelFrameAllocated' : 'JewelFrameUnallocated', n.x, n.y)
    case 'key':
      return sprite(on ? 'keystoneActive' : 'keystoneInactive', n.icon, n.x, n.y) &&
        sprite('frame', on ? 'KeystoneFrameAllocated' : 'KeystoneFrameUnallocated', n.x, n.y)
    case 'notable':
      return sprite(on ? 'notableActive' : 'notableInactive', n.icon, n.x, n.y) &&
        sprite('frame', on ? 'NotableFrameAllocated' : 'NotableFrameUnallocated', n.x, n.y)
    case 'wormhole':
      return sprite(on ? 'wormholeActive' : 'wormholeInactive', n.icon, n.x, n.y) &&
        sprite('frame', on ? 'WormholeFrameAllocated' : 'WormholeFrameUnallocated', n.x, n.y)
    case 'small':
      return sprite(on ? 'normalActive' : 'normalInactive', n.icon, n.x, n.y) &&
        sprite('frame', on ? 'PSSkillFrameActive' : 'PSSkillFrame', n.x, n.y)
    default:
      return false
  }
}
