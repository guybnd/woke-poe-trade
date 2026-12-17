// Runeshape scan (PoE 2), worker side: one frame of the whole game window.
// Looks for the Runeshape Combinations panel (fixed place, left side) and
// then the Uncharted Waters panel (anywhere), and once either has held still
// for a frame, OCRs what's needed: each Combinations row's reward name, or
// each Island Rumour. Positions go back as fractions of the window.
// Runs in the vision worker (OCR needs tesseract from ../vision).
import type { ImageData } from '../vision/utils'
import { ocrLine } from './map-scan-vision'
import type { ScanOptions, ScanResult } from './map-scan-vision'
import { combinationsRegion, readCombinationRows } from './runeshape-vision'
import { findRumourPanels, lineImage, readRumourLines } from './rumour-vision'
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

export type RuneshapePanel = RuneshapeCombos | RuneshapeRumours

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

export function scanRuneshape (img: ImageData, opts: ScanOptions): ScanResult {
  const t0 = performance.now()
  const W = img.width
  const H = opts.refHeight ?? img.height
  const ox = opts.originX ?? 0
  const oy = opts.originY ?? 0
  const read = (sig: string) => sig === opts.stableSig && sig !== opts.lastReadSig

  // The Combinations panel.
  const region = combinationsRegion(W, img.height)
  if (region.width > 0 && region.height > 0) {
    const panel = crop(img, region)
    const rows = readCombinationRows(panel).filter(r => r.cells.length >= MIN_ROW_CELLS)
    if (rows.length) {
      // Which cells are gilded, by row: rereading a row the cursor tints
      // gold changes nothing here, so the panel isn't read again for it.
      const sig = 'c:' + rows.map(r => `${Math.round(r.text.y / 6)}/${r.cells.length}/${r.keys.map(k => k.cellIndex).join('.')}`).join('|')
      if (!read(sig)) return { sig, elapsed: performance.now() - t0 }
      const origin = { x: region.x + ox, y: region.y + oy }
      const data: RuneshapeCombos = {
        kind: 'combos',
        rows: rows.map(r => ({
          text: r.text.width > 0 ? ocrLine(lineImage(panel, r.text, false)) : '',
          textRect: frac(r.text, origin, W, H),
          cellCount: r.cells.length,
          keys: r.keys.map(k => ({ cellIndex: k.cellIndex, cellCount: k.cellCount, rect: frac(k.rect, origin, W, H), hash: k.hash, hue: k.hue }))
        }))
      }
      return { sig, lines: ['combos'], data, elapsed: performance.now() - t0 }
    }
  }

  // The Uncharted Waters panel.
  const found = findRumourPanels(img, H)
  if (!found.length) return { sig: null, elapsed: performance.now() - t0 }
  const g = found[0]
  const sig = `r:${Math.round(g.header.x / 6)},${Math.round(g.header.y / 6)}/` + g.lines.map(l => Math.round(l.y / 6)).join('.')
  if (!read(sig)) return { sig, elapsed: performance.now() - t0 }
  const panel = readRumourLines(img, g, ocrLine)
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
