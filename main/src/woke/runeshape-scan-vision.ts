// Runeshape scan (PoE 2), worker side: one frame of the whole game window.
// Looks for the Runeshape Combinations panel (fixed place, left side) and
// then the Uncharted Waters panel (anywhere), and once either has held still
// for a frame, OCRs what's needed: each Combinations row's reward name, or
// each Island Rumour. Positions go back as fractions of the window.
// Runs in the vision worker (OCR needs tesseract from ../vision).
import type { ImageData } from '../vision/utils'
import { readLine } from './read-line'
import type { LineImage, ScanOptions, ScanResult } from './map-scan-vision'
import { combinationsRegion, readCombinationRows } from './runeshape-vision'
import type { CombinationRow } from './runeshape-vision'
import { blueMask, findMapTooltip, findRumourPanels, lineImage, readMapTooltip, readRumourLines } from './rumour-vision'
import type { Rect } from './rumour-vision'

// A row needs this many icon cells to count as a Combinations row.
const MIN_ROW_CELLS = 2

interface Frac { x: number, y: number, width: number, height: number }

export interface RuneshapeCombos {
  kind: 'combos'
  rows: Array<{
    text: string
    textRect: Frac
    cellCount: number
    keys: Array<{ cellIndex: number, cellCount: number, rect: Frac, hash: string, hue: number }>
  }>
}

export interface RuneshapeRumours {
  kind: 'rumours'
  body: Frac
  lines: Array<{ text: string, rect: Frac }>
}

// A charted island's tooltip: its map's name names the rumour it was.
export interface RuneshapeMapTip {
  kind: 'map'
  title: string
  rect: Frac
  // The mod lines: the tip goes right of the tooltip, clear of the cursor.
  mods?: Frac
}

function crop (img: ImageData, r: Rect): ImageData {
  const rowBytes = r.width * 4
  const out = new Uint8Array(rowBytes * r.height)
  for (let y = 0; y < r.height; y++) {
    const from = ((r.y + y) * img.width + r.x) * 4
    out.set(img.data.subarray(from, from + rowBytes), y * rowBytes)
  }
  return { width: r.width, height: r.height, data: out }
}

// Crop pixels (offset by `o`) to fractions of the window.
function frac (r: Rect, o: { x: number, y: number }, W: number, H: number): Frac {
  return { x: (r.x + o.x) / W, y: (r.y + o.y) / H, width: r.width / W, height: r.height / H }
}

// The last frame's Combinations panel. While Expedition mode watches an open
// panel, most frames are the same to the pixel.
let last: { panel: ImageData, rows: CombinationRow[] } | null = null

function combinationRows (panel: ImageData): CombinationRow[] {
  if (last && last.panel.width === panel.width && last.panel.height === panel.height &&
    Buffer.compare(last.panel.data, panel.data) === 0) return last.rows
  const rows = readCombinationRows(panel)
  // A copy: readCombinationRows keeps its workings for as long as `panel`.
  last = rows.length ? { panel: { ...panel, data: panel.data.slice() }, rows } : null
  return rows
}

export function scanRuneshape (img: ImageData, opts: ScanOptions): ScanResult {
  const t0 = performance.now()
  const W = img.width
  const H = opts.refHeight ?? img.height
  const ox = opts.originX ?? 0
  const oy = opts.originY ?? 0
  const read = (sig: string) => (opts.instant === true || sig === opts.stableSig) && sig !== opts.lastReadSig

  // The Combinations panel.
  const region = opts.area ? areaRect(opts.area, W, img.height) : combinationsRegion(W, img.height)
  if (region.width > 0 && region.height > 0) {
    const panel = crop(img, region)
    const rows = combinationRows(panel).filter(r => r.cells.length >= MIN_ROW_CELLS)
    // Three rows of rune boxes, two of three boxes or more, a row of five, or
    // one with a gilded rune: a lone row of two boxes is too easy to find
    // elsewhere (the Uncharted Waters panel had one). A panel with nothing
    // gilded still gets its reward prices.
    const panelLike = rows.length >= 3 ||
      (rows.length === 2 && rows.every(r => r.cells.length >= 3)) ||
      rows.some(r => r.cells.length >= 5 || r.keys.length > 0)
    if (panelLike) {
      // Which cells are gilded, by row: rereading a row the cursor tints
      // gold changes nothing here, so the panel isn't read again for it.
      const sig = 'c:' + rows.map(r => `${Math.round(r.text.y / 6)}/${r.cells.length}/${r.keys.map(k => k.cellIndex).join('.')}`).join('|')
      if (!read(sig)) return { sig, elapsed: performance.now() - t0 }
      const origin = { x: region.x + ox, y: region.y + oy }
      // The reward texts go back as line images: main reads them in
      // parallel (one at a time here took ~600 ms for ten rows in game).
      const lineImages: LineImage[] = []
      const lineRows: number[] = []
      rows.forEach((r, i) => {
        if (r.text.width <= 0) return
        lineImages.push(lineImage(panel, r.text, false))
        lineRows.push(i)
      })
      const data: RuneshapeCombos = {
        kind: 'combos',
        rows: rows.map(r => ({
          text: '',
          textRect: frac(r.text, origin, W, H),
          cellCount: r.cells.length,
          keys: r.keys.map(k => ({ cellIndex: k.cellIndex, cellCount: k.cellCount, rect: frac(k.rect, origin, W, H), hash: k.hash, hue: k.hue }))
        }))
      }
      return { sig, lineImages, lineRows, data, elapsed: performance.now() - t0 }
    }
  }

  // The Uncharted Waters panel.
  const found = findRumourPanels(img, H)
  if (!found.length) return mapTooltip(img, opts, t0)
  const g = found[0]
  const sig = `r:${Math.round(g.header.x / 6)},${Math.round(g.header.y / 6)}/` + g.lines.map(l => Math.round(l.y / 6)).join('.')
  if (!read(sig)) return { sig, elapsed: performance.now() - t0 }
  const panel = readRumourLines(img, g, readLine)
  // Not Island Rumours after all: read once, so it isn't OCR'd every frame
  // while it stays (no data: the overlay shows nothing for it).
  if (!panel) return { sig, lines: [], elapsed: performance.now() - t0 }
  const origin = { x: ox, y: oy }
  const data: RuneshapeRumours = {
    kind: 'rumours',
    body: frac(panel.body, origin, W, H),
    lines: panel.lines.map(l => ({ text: l.text, rect: frac(l.rect, origin, W, H) }))
  }
  return { sig, lines: ['rumours'], data, elapsed: performance.now() - t0 }
}

// A charted island's tooltip by the cursor.
function mapTooltip (img: ImageData, opts: ScanOptions, t0: number): ScanResult {
  const W = img.width
  const H = opts.refHeight ?? img.height
  const { x, y } = opts.cursor
  if (x < 0 || y < 0 || x >= W || y >= img.height) return { sig: null, elapsed: performance.now() - t0 }
  // By the cursor, and from the middle of the window: an island's panel
  // opened by a click stays up while the mouse is elsewhere, and something
  // blue by the cursor may look like a tooltip. The first that reads wins.
  const blue = blueMask(img)
  const near = findMapTooltip(img, opts.cursor, H, blue)
  const mid = findMapTooltip(img, { x: Math.round(W / 2), y: Math.round(img.height / 2) }, H, blue)
  const found = [near, mid].filter((g, i, all): g is NonNullable<typeof g> => g != null && (i === 0 || all[0]?.title.y !== g.title.y))
  if (!found.length) return { sig: null, elapsed: performance.now() - t0 }
  const sig = 'm:' + found.map(g => `${Math.round(g.title.x / 6)},${Math.round(g.title.y / 6)},${Math.round(g.title.width / 6)}`).join('/')
  if ((!opts.instant && sig !== opts.stableSig) || sig === opts.lastReadSig) return { sig, elapsed: performance.now() - t0 }
  let read: ReturnType<typeof readMapTooltip> = null
  for (const g of found) if (!read) read = readMapTooltip(img, g, readLine)
  // Some other tooltip: read once, then left alone while it stays.
  if (!read) return { sig, lines: [], elapsed: performance.now() - t0 }
  const at = { x: opts.originX ?? 0, y: opts.originY ?? 0 }
  const data: RuneshapeMapTip = { kind: 'map', title: read.title, rect: frac(read.rect, at, W, H), mods: frac(read.mods, at, W, H) }
  return { sig, lines: ['map'], data, elapsed: performance.now() - t0 }
}

// The text lines of a tooltip by the cursor (a socketed rune's, in the
// remnant), read once on the carry key. RuneTracker's box: half the window
// wide, from 40% of its height above the cursor to 5% below. Light text on
// a dark tooltip; anything else in the box reads as junk the matcher skips.
const TIP_MAX_LINES = 14

export function readTooltipText (img: ImageData, cursor: { x: number, y: number }, refH = img.height): string[] {
  const W = img.width
  const H = img.height
  const half = Math.round(W / 4)
  const x0 = Math.max(0, cursor.x - half)
  const x1 = Math.min(W, cursor.x + half)
  const y0 = Math.max(0, Math.round(cursor.y - refH * 0.4))
  const y1 = Math.min(H, Math.round(cursor.y + refH * 0.05))
  if (x1 - x0 < 10 || y1 - y0 < 10) return []
  const bright = (x: number, y: number) => {
    const i = (y * W + x) * 4
    return Math.max(img.data[i], img.data[i + 1], img.data[i + 2]) >= 140
  }
  const minH = Math.max(4, Math.round(refH * 0.009))
  const maxH = Math.round(refH * 0.05)
  const minInk = Math.max(3, Math.round(refH * 0.004))
  const rows: Array<[number, number]> = []
  for (let y = y0; y < y1; y++) {
    let n = 0
    for (let x = x0; x < x1 && n < minInk; x++) if (bright(x, y)) n++
    if (n < minInk) continue
    const last = rows[rows.length - 1]
    if (last && y - last[1] <= 2) last[1] = y
    else rows.push([y, y])
  }
  const out: string[] = []
  // Nearest the cursor first: the tooltip sits just above it.
  for (const [a, b] of rows.reverse()) {
    if (out.length >= TIP_MAX_LINES) break
    const h = b - a + 1
    if (h < minH || h > maxH) continue
    let lx = x1
    let rx = x0 - 1
    for (let y = a; y <= b; y++) for (let x = x0; x < x1; x++) if (bright(x, y)) { if (x < lx) lx = x; if (x > rx) rx = x }
    if (rx - lx < h) continue
    const text = readLine(lineImage(img, { x: lx, y: a, width: rx - lx + 1, height: h }, true)).trim()
    if (text) out.push(text)
  }
  return out.reverse()
}

// The scan area set by hand (fractions of the window) in pixels, inside the image.
function areaRect (a: { x: number, y: number, width: number, height: number }, W: number, H: number) {
  const x = Math.max(0, Math.min(W - 1, Math.round(a.x * W)))
  const y = Math.max(0, Math.min(H - 1, Math.round(a.y * H)))
  return { x, y, width: Math.max(1, Math.min(W - x, Math.round(a.width * W))), height: Math.max(1, Math.min(H - y, Math.round(a.height * H))) }
}
