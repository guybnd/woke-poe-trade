// PoE 2's tree drawing (pob-builds/poe2/tree-paint.ts) stays cheap: the
// overlay draws without the graphics card by default, and a tree that redrew
// every node's art on each mouse move froze it (13 Dec). Zoomed out, specks
// are dots in one path per colour; panning inside the cache draws nothing new;
// the mouse finds a node anywhere on its art. Real PoE 2 tree data and art.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import * as Data from '@/assets/data'
import { loadPoe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import type { Poe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import type { TreeNode } from '@/web/woke/pob-builds/passive-tree'
import { nodeAt } from '@/web/woke/pob-builds/passive-tree'
import { middleKey } from '@/web/woke/pob-builds/poe2/tree-art'
import type { Poe2TreeArt, Poe2TreeArtFile } from '@/web/woke/pob-builds/poe2/tree-art'
import { artRadius, cacheBoxFor, cacheCovers, COLOUR, drawPlan, hoverRadius, MIDDLE_RADIUS, PAD, paintTree, scaledCovers, startRadius } from '@/web/woke/pob-builds/poe2/tree-paint'
import { ascendancyScale, HOLE, placedNodes } from '@/web/woke/pob-builds/poe2/tree-view'
import { MIDDLE } from '../../../scripts/build-poe2-tree-art.mjs'
import { encodeJpeg } from '../../../scripts/jpeg-encode.mjs'

const PUBLIC = path.join(__dirname, '../../../public')
const file = JSON.parse(fs.readFileSync(path.join(PUBLIC, 'images/poe2-tree/art.json'), 'utf8')) as Poe2TreeArtFile
const art: Poe2TreeArt = { file, icons: {} as CanvasImageSource, iconsOff: {} as CanvasImageSource, frames: {} as CanvasImageSource, background: {} as CanvasImageSource }

// A 2D context that counts what's drawn; every other call does nothing.
function context () {
  const counts = { drawImage: 0, strokes: 0, fills: 0 }
  const props: Record<string, unknown> = {
    drawImage: () => { counts.drawImage++ },
    stroke: () => { counts.strokes++ },
    fill: () => { counts.fills++ }
  }
  const g = new Proxy(props, {
    get: (t, k: string) => k in t ? t[k] : () => {},
    set: (t, k: string, v) => { t[k] = v; return true }
  }) as unknown as CanvasRenderingContext2D
  return { g, counts }
}

let data: Poe2PassiveTree
let tree: Map<number, TreeNode>
beforeAll(async () => {
  (globalThis as { Path2D?: unknown }).Path2D ??= class { moveTo () {} lineTo () {} arc () {} closePath () {} }
  Data.useGameData('poe2')
  data = await loadPoe2PassiveTree()
  tree = placedNodes(data, 'Witch3')
})

afterAll(() => { Data.useGameData('poe1') })

function paint (zoom: number, width = 1500, height = 1150) {
  const { g, counts } = context()
  const taken = new Set([...tree.values()].filter(n => n.kind === 'start').slice(0, 1).map(n => n.id))
  paintTree({
    g,
    view: { zoom, ox: width / 2, oy: height / 2 },
    width,
    height,
    px: 1.5,
    tree,
    data,
    art,
    middle: null,
    ascendancy: true,
    ascScale: ascendancyScale(data, 'Witch3'),
    colour: id => taken.has(id) ? COLOUR.nodeOn : null,
    comparing: false,
    setOf: () => undefined,
    idle: () => false,
    setColour: () => '#fff'
  })
  return counts
}

describe('PoE 2 tree drawing cost', () => {
  it('zoomed out, the whole tree is dots in a few paths: no art drawn per node, links in a few strokes', () => {
    const c = paint(0.02)
    // The medallion only (and nothing per node).
    expect(c.drawImage).toBeLessThan(5)
    expect(c.strokes).toBeLessThan(6)
    expect(c.fills).toBeLessThan(6)
  })

  it('zoomed in, art is drawn only for the nodes on screen', () => {
    const c = paint(0.3)
    expect(c.drawImage).toBeGreaterThan(5)
    // An icon and a frame for each node on screen: far from all 4,000+.
    expect(c.drawImage).toBeLessThan(600)
  })

  it('panning inside the cache keeps it; past its padding, zooming or resizing draws it again', () => {
    const v = { zoom: 0.05, ox: 100, oy: 200 }
    const box = cacheBoxFor(v, 800, 600, 1)
    expect(cacheCovers(box, v, 800, 600, 1)).toBe(true)
    expect(cacheCovers(box, { ...v, ox: v.ox + PAD - 1 }, 800, 600, 1)).toBe(true)
    expect(cacheCovers(box, { ...v, ox: v.ox + PAD + 1 }, 800, 600, 1)).toBe(false)
    expect(cacheCovers(box, { ...v, zoom: 0.06 }, 800, 600, 1)).toBe(false)
    expect(cacheCovers(box, v, 900, 600, 1)).toBe(false)
    expect(cacheCovers(null, v, 800, 600, 1)).toBe(false)
  })

  it('a wheel step in keeps the scaled picture standing in; a step out that would leave a gap draws at once', () => {
    const v = { zoom: 0.05, ox: 400, oy: 300 }
    const box = cacheBoxFor(v, 800, 600, 1)
    // In, around the panel's middle.
    const k = 1.2
    expect(scaledCovers(box, { zoom: v.zoom * k, ox: 400 - (400 - v.ox) * k, oy: 300 - (300 - v.oy) * k }, 800, 600, 1)).toBe(true)
    // Out, around the left edge: the scaled picture no longer reaches the right edge.
    const out = 1 / 1.2
    expect(scaledCovers(cacheBoxFor(v, 2000, 600, 1), { zoom: v.zoom * out, ox: v.ox * out, oy: v.oy }, 2000, 600, 1)).toBe(false)
  })
})

describe('PoE 2 tree hover and art sizes', () => {
  it('the mouse finds a keystone on the edge of its frame, not only near its middle', () => {
    const key = [...tree.values()].find(n => n.kind === 'key')!
    const raw = data.node(key.id)!
    const r = artRadius(art, raw, key, false, 1)
    expect(r).toBeGreaterThan(100)
    const view = { zoom: 0.3, ox: -key.x * 0.3, oy: -key.y * 0.3 }
    const k = ascendancyScale(data, 'Witch3')
    const edge = (r - 4) * 0.3
    expect(nodeAt([key], edge, 0, view, 2, n => hoverRadius(art, data.node(n.id), n, k))?.id).toBe(key.id)
    // The old size (by kind) missed it there.
    expect(nodeAt([key], edge, 0, view, 2)).toBeNull()
  })

  it('a class start is the small round socket, a placed ascendancy node shrinks with its ascendancy', () => {
    const start = [...tree.values()].find(n => n.kind === 'start')!
    expect(artRadius(art, data.node(start.id)!, start, true, 1)).toBe(startRadius(art))
    const placed = [...tree.values()].find(n => n.placed && n.kind === 'asc')!
    const k = ascendancyScale(data, 'Witch3')
    expect(k).toBeLessThan(1)
    const raw = data.node(placed.id)!
    expect(artRadius(art, raw, placed, true, k)).toBeCloseTo(artRadius(art, raw, { ...placed, placed: undefined }, true, 1) * k)
  })
})

describe('PoE 2 tree middle pictures', () => {
  it('every ascendancy in the game and every class has its picture, shipped', () => {
    for (const c of data.file.classes) {
      expect(file.middle?.[middleKey(null, c.name)], c.name).toBeDefined()
      for (const a of c.ascendancies.filter(x => x.name)) expect(file.middle?.[middleKey(a.id, c.name)], a.id).toBeDefined()
    }
    for (const url of Object.values(file.middle ?? {})) expect(fs.existsSync(path.join(PUBLIC, url)), url).toBe(true)
  })

  it('fits inside the medallion ring and around the ascendancy', () => {
    expect(MIDDLE_RADIUS).toBeLessThan(HOLE)
    expect(MIDDLE.units).toBe(2 * MIDDLE_RADIUS)
  })

  it('the JPEG encoder writes a baseline JPEG of the right size', () => {
    const img = { width: 20, height: 12, data: new Uint8Array(20 * 12 * 4).fill(200) }
    const jpg = encodeJpeg(img, 80)
    expect([...jpg.subarray(0, 2)]).toEqual([0xff, 0xd8])
    expect([...jpg.subarray(-2)]).toEqual([0xff, 0xd9])
    const sof = jpg.indexOf(Buffer.from([0xff, 0xc0]))
    expect(jpg.readUInt16BE(sof + 5)).toBe(12)
    expect(jpg.readUInt16BE(sof + 7)).toBe(20)
  })
})

describe('PoE 2 tree cache and ascendancy sizes (bug hunt 13 Dec)', () => {
  it('a cache drawn at another pixel ratio (UI size, monitor DPI) is drawn again: line widths and dots follow px', () => {
    const v = { zoom: 0.05, ox: 100, oy: 200 }
    const box = cacheBoxFor(v, 800, 600, 1.5)
    expect(cacheCovers(box, v, 800, 600, 1.5)).toBe(true)
    expect(cacheCovers(box, v, 800, 600, 1)).toBe(false)
    expect(cacheCovers(box, v, 800, 600, 2)).toBe(false)
    // Nor does the old picture stand in scaled while the wheel turns.
    const k = 1.2
    const zoomed = { zoom: v.zoom * k, ox: 400 - (400 - v.ox) * k, oy: 300 - (300 - v.oy) * k }
    expect(scaledCovers(box, zoomed, 800, 600, 1.5)).toBe(true)
    expect(scaledCovers(box, zoomed, 800, 600, 1)).toBe(false)
  })

  it('a placed ascendancy node is reached and ringed at its shrunk size, art loaded or not', () => {
    const k = ascendancyScale(data, 'Witch3')
    expect(k).toBeLessThan(1)
    const placed = [...tree.values()].filter(n => n.placed && n.kind === 'asc')
    expect(placed.length).toBeGreaterThan(3)
    for (const n of placed) {
      const flat = n.name ? 60 : 40
      // Before the art loads: the dot, shrunk as it's drawn.
      expect(hoverRadius(null, data.node(n.id), n, k)).toBeCloseTo(flat * k)
      // With art: the art, shrunk; the flat 40/60 no longer wins.
      expect(hoverRadius(art, data.node(n.id), n, k)).toBeCloseTo(Math.max(flat * k, artRadius(art, data.node(n.id)!, n, true, k)))
    }
    // A main tree node is unchanged.
    const small = [...tree.values()].find(n => n.kind === 'small' && !n.placed)!
    expect(hoverRadius(null, data.node(small.id), small, k)).toBe(hoverRadius(null, data.node(small.id), small, 1))
  })

  it('a weapon set ring on a placed ascendancy dot is the dot\'s shrunk size', () => {
    const k = ascendancyScale(data, 'Witch3')
    const n = [...tree.values()].find(m => m.placed && m.kind === 'asc' && !m.name)!
    const arcs: number[] = []
    const g = new Proxy({ arc: (_x: number, _y: number, r: number) => { arcs.push(r) } } as Record<string, unknown>, {
      get: (t, key: string) => key in t ? t[key] : () => {},
      set: (t, key: string, val) => { t[key] = val; return true }
    }) as unknown as CanvasRenderingContext2D
    const zoom = 2
    paintTree({
      g,
      view: { zoom, ox: -n.x * zoom + 400, oy: -n.y * zoom + 300 },
      width: 800,
      height: 600,
      px: 1,
      tree: new Map([[n.id, n]]),
      data,
      art: null,
      middle: null,
      ascendancy: false,
      ascScale: k,
      colour: () => COLOUR.nodeOn,
      comparing: false,
      setOf: () => 1,
      idle: () => false,
      setColour: () => '#fff'
    })
    expect(arcs).toHaveLength(1)
    expect(arcs[0]).toBeCloseTo(40 * k)
  })

  it('a wheel notch that changes nothing (at max or min zoom) leaves no wheel state behind', () => {
    const v = { zoom: 2, ox: 100, oy: 200 }
    const box = cacheBoxFor(v, 800, 600, 1)
    // Clamped notch: same view, the cache covers it. Blitted, and the wheel is over.
    expect(drawPlan({ box, fresh: true, wheeling: true, view: v, width: 800, height: 600, px: 1 })).toEqual({ plan: 'blit', wheeling: false })
    // So a later Fit (zoom changes, not the wheel) draws sharp at once, never the blurred stand-in.
    const fit = { zoom: 1.5, ox: 300, oy: 250 }
    expect(drawPlan({ box, fresh: true, wheeling: false, view: fit, width: 800, height: 600, px: 1 }).plan).toBe('paint')
    // A real notch in still scales the old picture until the wheel rests.
    const lo = cacheBoxFor({ zoom: 1, ox: 100, oy: 200 }, 800, 600, 1)
    expect(drawPlan({ box: lo, fresh: true, wheeling: true, view: { zoom: 1.2, ox: 400 - 300 * 1.2, oy: 300 - 100 * 1.2 }, width: 800, height: 600, px: 1 })).toEqual({ plan: 'scaled', wheeling: true })
    // A stale cache always paints.
    expect(drawPlan({ box, fresh: false, wheeling: true, view: v, width: 800, height: 600, px: 1 })).toEqual({ plan: 'paint', wheeling: false })
  })

  it('zooming out fast keeps the scaled picture until the wheel rests, even when it no longer fills the panel', () => {
    // Three notches out on a wide panel: the old picture, scaled, leaves dark edges.
    const v = { zoom: 0.3, ox: 1000, oy: 300 }
    const box = cacheBoxFor(v, 2000, 600, 1)
    const out = 1 / 1.2 ** 3
    const zoomed = { zoom: v.zoom * out, ox: 1000 - (1000 - v.ox) * out, oy: 300 - (300 - v.oy) * out }
    expect(scaledCovers(box, zoomed, 2000, 600, 1)).toBe(false)
    // Still the stand-in while the wheel turns: no full repaint per notch.
    expect(drawPlan({ box, fresh: true, wheeling: true, view: zoomed, width: 2000, height: 600, px: 1 })).toEqual({ plan: 'scaled', wheeling: true })
    // Once the wheel rests (the 150 ms timer ends wheeling), it's drawn sharp.
    expect(drawPlan({ box, fresh: true, wheeling: false, view: zoomed, width: 2000, height: 600, px: 1 })).toEqual({ plan: 'paint', wheeling: false })
    // A pixel ratio change still draws it again, wheel or not.
    expect(drawPlan({ box, fresh: true, wheeling: true, view: zoomed, width: 2000, height: 600, px: 1.5 })).toEqual({ plan: 'paint', wheeling: false })
    // No picture yet: paint.
    expect(drawPlan({ box: null, fresh: false, wheeling: true, view: zoomed, width: 2000, height: 600, px: 1 })).toEqual({ plan: 'paint', wheeling: false })
  })
})
