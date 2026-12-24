// Matching an unidentified unique's art (main/src/woke/unid-art-match.ts).
import { describe, expect, it } from 'vitest'
import { makeTemplate, prepareShot, cellPxFor, scoreCandidate, finishGuess, cropSquare, CELL, type Candidate, type Rgba, type Square } from '../../../main/src/woke/unid-art-match'

const SIZE = 47

// Every candidate in one go; the app scores them a few at a time (unid-art.ts).
function rankByArt (shot: Square, cellPx: number, candidates: Candidate[], cells = { w: 1, h: 1 }) {
  const prepared = prepareShot(shot, cellPx, cellPxFor(cells.w, cells.h))
  return finishGuess(candidates, candidates.map(c => scoreCandidate(prepared, c.template)))
}

// A 47 px icon: a coloured shape on a see-through ground.
function icon (paint: (x: number, y: number) => [number, number, number] | null): Rgba {
  const data = new Uint8Array(SIZE * SIZE * 4)
  for (let y = 0; y < SIZE; y++) {
    for (let x = 0; x < SIZE; x++) {
      const c = paint(x, y)
      if (!c) continue
      const o = (y * SIZE + x) * 4
      data[o] = c[0]; data[o + 1] = c[1]; data[o + 2] = c[2]; data[o + 3] = 255
    }
  }
  return { width: SIZE, height: SIZE, data }
}

const c = SIZE / 2
const ICONS: Record<string, Rgba> = {
  ring: icon((x, y) => { const d = Math.hypot(x - c, y - c); return d > 12 && d < 20 ? [200, 40, 30] : null }),
  disc: icon((x, y) => Math.hypot(x - c, y - c) < 16 ? [190, 60 + x * 2, 40] : null),
  cross: icon((x, y) => (Math.abs(x - c) < 5 || Math.abs(y - c) < 5) && Math.hypot(x - c, y - c) < 21 ? [210, 50, 50] : null),
  diamond: icon((x, y) => Math.abs(x - c) + Math.abs(y - c) < 19 ? [170 - y, 30, 60 + y * 2] : null)
}

function candidates (names: string[], twins: Record<string, string> = {}): Candidate[] {
  return names.map(name => {
    const art = twins[name] ?? name
    return { name, art, template: makeTemplate(ICONS[art]) }
  })
}

// The square around the mouse: dark slots, a tinted hovered slot holding the art,
// the mouse somewhere inside it, a little noise and a brightness change.
function square (art: string | null, windowHeight: number, opts: { quad?: boolean, at?: [number, number], gain?: number } = {}) {
  const cell = windowHeight * CELL * (opts.quad ? 0.5 : 1)
  const side = Math.round(windowHeight * CELL * 3.4)
  const data = new Uint8Array(side * side * 4)
  const [fx, fy] = opts.at ?? [0.3, 0.7]
  const ox = Math.round(side / 2 - cell * fx)
  const oy = Math.round(side / 2 - cell * fy)
  const gain = opts.gain ?? 1
  let seed = 7
  const noise = () => { seed = (seed * 16807) % 2147483647; return (seed / 2147483647 - 0.5) * 14 }
  const img = art ? ICONS[art] : null
  for (let y = 0; y < side; y++) {
    for (let x = 0; x < side; x++) {
      let col = [22, 24, 32]
      const gx = (((x - ox) % cell) + cell) % cell
      const gy = (((y - oy) % cell) + cell) % cell
      if (gx < 1 || gy < 1) col = [52, 48, 40]
      const inCell = x >= ox && x < ox + cell && y >= oy && y < oy + cell
      if (inCell) {
        col = [40, 46, 72]
        if (img) {
          const u = Math.floor((x - ox) / cell * SIZE)
          const v = Math.floor((y - oy) / cell * SIZE)
          const io = (v * SIZE + u) * 4
          const al = img.data[io + 3] / 255
          col = col.map((k, i) => k * (1 - al) + img.data[io + i] * al)
        }
      }
      const o = (y * side + x) * 4
      const [r, g, b] = col.map(k => Math.max(0, Math.min(255, k * gain + noise())))
      data[o] = b; data[o + 1] = g; data[o + 2] = r; data[o + 3] = 255
    }
  }
  return { square: { width: side, height: side, data, mx: side / 2, my: side / 2 }, cellPx: windowHeight * CELL }
}

describe('unid art match', () => {
  const names = Object.keys(ICONS)

  it.each([
    ['ring', 1080, {}],
    ['disc', 1440, { at: [0.9, 0.1] as [number, number], gain: 0.85 }],
    ['cross', 1080, { quad: true }],
    ['diamond', 2160, { gain: 1.15 }]
  ])('picks %s at %ip', (art, height, opts) => {
    const { square: sq, cellPx } = square(art, height, opts)
    const res = rankByArt(sq, cellPx, candidates(names))
    expect(res.ranked[0].name).toBe(art)
    expect(res.sure).toBe(true)
  })

  it('is not sure on an empty slot (a ground label or a chat link)', () => {
    const { square: sq, cellPx } = square(null, 1080)
    expect(rankByArt(sq, cellPx, candidates(names)).sure).toBe(false)
  })

  it('ignores art in the next slot: the mouse is on an empty one', () => {
    const { square: sq, cellPx } = square('ring', 1080, { at: [0.5, 0.5] })
    expect(rankByArt({ ...sq, mx: sq.mx + cellPx }, cellPx, candidates(names)).sure).toBe(false)
    expect(rankByArt(sq, cellPx, candidates(names)).sure).toBe(true)
  })

  it('names both twins that share art, and is still sure of the art', () => {
    const { square: sq, cellPx } = square('ring', 1080)
    const res = rankByArt(sq, cellPx, candidates(['ring', 'Replica ring', 'disc'], { 'Replica ring': 'ring' }))
    expect(res.ranked.slice(0, 2).map(r => r.name).sort()).toEqual(['Replica ring', 'ring'])
    expect(res.sure).toBe(true)
  })

  it('skips an icon that is all see-through', () => {
    expect(makeTemplate({ width: 4, height: 4, data: new Uint8Array(64) })).toBeNull()
  })
})

// PoE 2 reads bigger items too (belts 2x1, armour 2x3, staves 1x4).
describe('unid art match: items of several cells', () => {
  const PX = 47
  function bigIcon (w: number, h: number, paint: (u: number, v: number) => [number, number, number] | null): Rgba {
    const W = PX * w; const H = PX * h
    const data = new Uint8Array(W * H * 4)
    for (let y = 0; y < H; y++) {
      for (let x = 0; x < W; x++) {
        const c = paint(x / W, y / H)
        if (!c) continue
        const o = (y * W + x) * 4
        data[o] = c[0]; data[o + 1] = c[1]; data[o + 2] = c[2]; data[o + 3] = 255
      }
    }
    return { width: W, height: H, data }
  }
  // Real art is textured all over: a body armour silhouette, painted with its own pattern.
  const body = (u: number, v: number) => Math.abs(u - 0.5) < 0.2 + 0.2 * Math.min(1, v * 3) && v > 0.05 && v < 0.95
  const BIG: Record<string, Rgba> = {
    plate: bigIcon(2, 3, (u, v) => body(u, v) ? [140 + 70 * Math.sin(u * 23) * Math.cos(v * 17), 120 + 50 * Math.sin(v * 31), 70] : null),
    robe: bigIcon(2, 3, (u, v) => body(u, v) ? [60 + 40 * Math.cos(u * 11 + v * 29), 50 + 60 * Math.sin(v * 13), 150 + 60 * Math.sin(u * 19)] : null),
    vest: bigIcon(2, 3, (u, v) => body(u, v) ? [120 + 80 * Math.sin((u + v) * 27), 90 + 40 * Math.cos(u * 37), 40 + 30 * Math.sin(v * 41)] : null)
  }

  // A grid at windowHeight, the item's top left cell at (2, 3), mouse on one of its cells.
  function kept (art: string | null, windowHeight: number, cells: { w: number, h: number }, mouse: [number, number]) {
    const cellPx = windowHeight * CELL
    const W = Math.round(cellPx * 8); const H = Math.round(cellPx * 12)
    const data = new Uint8Array(W * H * 4)
    const ox = Math.round(cellPx * 2); const oy = Math.round(cellPx * 3)
    const img = art ? BIG[art] : null
    let seed = 11
    const noise = () => { seed = (seed * 16807) % 2147483647; return (seed / 2147483647 - 0.5) * 14 }
    for (let y = 0; y < H; y++) {
      for (let x = 0; x < W; x++) {
        let col = [22, 24, 32]
        if (x % cellPx < 1 || y % cellPx < 1) col = [52, 48, 40]
        const u = (x - ox) / (cellPx * cells.w); const v = (y - oy) / (cellPx * cells.h)
        if (u >= 0 && u < 1 && v >= 0 && v < 1) {
          col = [40, 46, 72]
          if (img) {
            const io = (Math.floor(v * img.height) * img.width + Math.floor(u * img.width)) * 4
            const al = img.data[io + 3] / 255
            col = col.map((k, i) => k * (1 - al) + img.data[io + i] * al)
          }
        }
        const o = (y * W + x) * 4
        const [r, g, b] = col.map(k => Math.max(0, Math.min(255, k + noise())))
        data[o] = b; data[o + 1] = g; data[o + 2] = r; data[o + 3] = 255
      }
    }
    const mx = Math.round(ox + cellPx * mouse[0]); const my = Math.round(oy + cellPx * mouse[1])
    return { shot: cropSquare({ width: W, height: H, data, cellPx, mx, my }, cells), cellPx }
  }

  const cells = { w: 2, h: 3 }
  const cands = (): Candidate[] => Object.keys(BIG).map(name => ({ name, art: name, template: makeTemplate(BIG[name], cells) }))

  it.each([
    ['plate', 1080, [0.5, 0.5]],
    ['robe', 1440, [1.6, 2.7]],
    ['vest', 1080, [1.2, 1.1]]
  ] as Array<[string, number, [number, number]]>)('picks the 2x3 %s at %ip', (art, height, mouse) => {
    const { shot, cellPx } = kept(art, height, cells, mouse)
    const res = rankByArt(shot, cellPx, cands(), cells)
    expect(res.ranked[0].name).toBe(art)
    expect(res.sure).toBe(true)
  })

  it('is not sure on an empty 2x3 slot', () => {
    const { shot, cellPx } = kept(null, 1080, cells, [0.5, 0.5])
    expect(rankByArt(shot, cellPx, cands(), cells).sure).toBe(false)
  })

  it('crops to the item size around the mouse', () => {
    const sq = { width: 100, height: 200, data: new Uint8Array(100 * 200 * 4), cellPx: 10, mx: 50, my: 100 }
    expect(cropSquare(sq, { w: 1, h: 1 })).toMatchObject({ width: 26, height: 26, mx: 13, my: 13 })
    expect(cropSquare(sq, { w: 2, h: 4 })).toMatchObject({ width: 46, height: 86 })
    expect(cropSquare({ ...sq, mx: 5 }, { w: 1, h: 1 })).toMatchObject({ width: 18, mx: 5 })
  })
})
