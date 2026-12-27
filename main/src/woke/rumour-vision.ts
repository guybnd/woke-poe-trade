// Uncharted Waters (PoE 2), worker side: finds the Island Rumours list on a
// game screenshot and cuts each rumour into a line image for OCR.
//
// The panel is drawn wherever the charted node is (centred above it, or
// pushed into a corner near the screen edge), so it's found by its look, not
// its place: a grey "Island Rumours" button with parchment rows under
// it, each holding one handwritten rumour in dark ink. The button's white
// letters are what's looked for, and read to be sure (RuneTracker checks the same header), since the
// Combinations panel is parchment too.
// Pure pixels plus a line reader passed in, so tests can run it in-process.
import type { ImageData } from '../vision/utils'
import type { LineImage } from './map-scan-vision'

export interface Rect { x: number, y: number, width: number, height: number }

export interface RumourPanelGeometry {
  header: Rect
  body: Rect
  lines: Rect[]
}

// The header's letters: near-white, unsaturated.
const LETTER_MIN_V = 0.78
const LETTER_MAX_S = 0.1
const LETTER_MIN_CHANNEL = Math.floor(255 * LETTER_MIN_V * (1 - LETTER_MAX_S))
// Parchment rows: unsaturated, mid-bright.
const PARCH_MIN_V = 0.42
const PARCH_MAX_V = 0.86
const PARCH_MAX_S = 0.2
// Rumour ink: dark.
const INK_MAX_V = 0.36
// Sizes as fractions of the window height (the fixtures are 900 high).
const HEADER_MIN_W = 0.08
const HEADER_MAX_W = 0.4
const HEADER_MIN_H = 0.008
const HEADER_MAX_H = 0.05
const LINE_MIN_H = 0.012
const MAX_RUMOURS = 5
const LINE_TARGET_H = 34

function isParch (img: ImageData, x: number, y: number) {
  const i = (y * img.width + x) * 4
  const max = Math.max(img.data[i], img.data[i + 1], img.data[i + 2])
  const v = max / 255
  return v >= PARCH_MIN_V && v <= PARCH_MAX_V && (max - Math.min(img.data[i], img.data[i + 1], img.data[i + 2])) / max <= PARCH_MAX_S
}

function isInk (img: ImageData, x: number, y: number) {
  const i = (y * img.width + x) * 4
  return Math.max(img.data[i], img.data[i + 1], img.data[i + 2]) / 255 <= INK_MAX_V
}

// Longest run of letter pixels on row y, allowing gaps of `gap` (between the
// button's letters).
function longestLetterRun (img: ImageData, y: number, gap: number) {
  const d = img.data
  let best = { start: 0, end: -1 }
  let start = -1
  let last = -1
  for (let x = 0, i = y * img.width * 4; x < img.width; x++, i += 4) {
    // Bright and near-grey: no channel can be darker than this. Most of the
    // screen stops here.
    if (d[i] < LETTER_MIN_CHANNEL) continue
    const max = Math.max(d[i], d[i + 1], d[i + 2])
    const min = Math.min(d[i], d[i + 1], d[i + 2])
    if (max / 255 < LETTER_MIN_V || (max - min) / max > LETTER_MAX_S) continue
    if (start < 0 || x - last > gap + 1) start = x
    last = x
    if (last - start > best.end - best.start) best = { start, end: last }
  }
  return best
}

// Candidate headers: bands of rows holding a header-wide line of near-white
// letters (the button's "ISLAND RUMOURS"; its ground is the same grey as the
// parchment, so the letters are what stands out).
function findHeaders (img: ImageData, refH: number): Rect[] {
  const minW = refH * HEADER_MIN_W
  const maxW = refH * HEADER_MAX_W
  const gap = Math.max(2, Math.round(refH * 0.03))
  const out: Rect[] = []
  let band: { y0: number, y1: number, x0: number, x1: number, lastY: number } | null = null
  const close = () => {
    if (!band) return
    const h = band.y1 - band.y0 + 1
    if (h >= refH * HEADER_MIN_H && h <= refH * HEADER_MAX_H) {
      out.push({ x: band.x0, y: band.y0, width: band.x1 - band.x0 + 1, height: h })
    }
    band = null
  }
  for (let y = 0; y < img.height; y++) {
    const run = longestLetterRun(img, y, gap)
    const w = run.end - run.start + 1
    const ok = w >= minW && w <= maxW
    if (ok && band && y - band.lastY <= 2 && run.start < band.x1 && run.end > band.x0) {
      band.y1 = y
      band.lastY = y
      band.x0 = Math.min(band.x0, run.start)
      band.x1 = Math.max(band.x1, run.end)
    } else if (ok) {
      close()
      band = { y0: y, y1: y, x0: run.start, x1: run.end, lastY: y }
    } else if (band && y - band.lastY > 2) {
      close()
    }
  }
  close()
  return out
}

// The parchment block under a header, and the ink lines in it.
function bodyUnder (img: ImageData, header: Rect, refH: number): RumourPanelGeometry | null {
  const cx = header.x + header.width / 2
  // The rows are about twice as wide as the header text; look a little wider.
  const half = header.width * 1.3
  const x0 = Math.max(0, Math.round(cx - half))
  const x1 = Math.min(img.width, Math.round(cx + half))
  // Past the button the header sits on.
  const top = Math.min(img.height - 1, header.y + header.height + Math.round(header.height * 0.8))
  // Rows of parchment under the button, until the dark footer.
  let y = top
  let bottom = top
  let misses = 0
  const maxMisses = Math.max(3, Math.round(refH * 0.012))
  for (; y < img.height; y++) {
    let parch = 0
    for (let x = x0; x < x1; x++) if (isParch(img, x, y)) parch++
    // Ink isn't counted: the dark sea around the panel would pass for it.
    const frac = parch / (x1 - x0)
    if (frac >= 0.45) {
      bottom = y
      misses = 0
    } else if (++misses > maxMisses) {
      break
    }
  }
  if (bottom - top < refH * 0.04) return null
  // Its sides: columns that are parchment for most of its height.
  const cols: boolean[] = []
  for (let x = x0; x < x1; x++) {
    let n = 0
    for (let yy = top; yy <= bottom; yy++) if (isParch(img, x, yy)) n++
    cols.push(n / (bottom - top + 1) >= 0.5)
  }
  let left = cols.indexOf(true)
  let right = cols.lastIndexOf(true)
  if (left < 0 || right - left < header.width) return null
  left += x0
  right += x0
  const body: Rect = { x: left, y: top, width: right - left + 1, height: bottom - top + 1 }
  // Ink lines: rows with dark pixels across the middle of the body (the
  // frame's edges are dark too, so they're left out).
  const inset = Math.round(body.width * 0.06)
  const ix0 = body.x + inset
  const ix1 = body.x + body.width - inset
  const minInk = Math.max(3, Math.round((ix1 - ix0) * 0.008))
  const inkRows: boolean[] = []
  for (let yy = body.y; yy < body.y + body.height; yy++) {
    let n = 0
    for (let x = ix0; x < ix1; x++) if (isInk(img, x, yy)) n++
    inkRows.push(n >= minInk)
  }
  const mergeGap = Math.max(1, Math.round(refH * 0.004))
  const spans: Array<[number, number]> = []
  for (let i = 0; i < inkRows.length; i++) {
    if (!inkRows[i]) continue
    const last = spans[spans.length - 1]
    if (last && i - last[1] <= mergeGap + 1) last[1] = i
    else spans.push([i, i])
  }
  const lines: Rect[] = []
  for (const [a, b] of spans) {
    if (b - a + 1 < refH * LINE_MIN_H) continue
    const y0 = body.y + a
    const y1 = body.y + b
    let lx = ix1
    let rx = ix0
    for (let yy = y0; yy <= y1; yy++) {
      for (let x = ix0; x < ix1; x++) {
        if (isInk(img, x, yy)) { if (x < lx) lx = x; if (x > rx) rx = x }
      }
    }
    if (rx <= lx) continue
    lines.push({ x: lx, y: y0, width: rx - lx + 1, height: y1 - y0 + 1 })
  }
  if (!lines.length || lines.length > MAX_RUMOURS) return null
  return { header, body, lines }
}

// Every place on the image that looks like an Island Rumours list, by pixels
// only. The caller reads the button's text to be sure.
export function findRumourPanels (img: ImageData, refH = img.height): RumourPanelGeometry[] {
  const out: RumourPanelGeometry[] = []
  for (const h of findHeaders(img, refH)) {
    const g = bodyUnder(img, h, refH)
    if (g) out.push(g)
  }
  return out
}

// A rectangle of the image as a line image: dark text on white, scaled to the
// height tesseract reads best, brightness kept for smooth edges.
export function lineImage (img: ImageData, r: Rect, invert: boolean): LineImage {
  const pad = Math.max(2, Math.round(r.height / 4))
  const ox = Math.max(0, r.x - pad)
  const oy = Math.max(0, r.y - 2)
  const w = Math.min(img.width, r.x + r.width + pad) - ox
  const h = Math.min(img.height, r.y + r.height + 2) - oy
  const scale = Math.min(4, Math.max(1, LINE_TARGET_H / Math.max(r.height, 1)))
  const W = Math.max(1, Math.round(w * scale))
  const H = Math.max(1, Math.round(h * scale))
  const data = new Uint8Array(W * H)
  // Value of each source pixel, stretched so the ink is black and the ground white.
  const val = new Float32Array(w * h)
  let lo = 255
  let hi = 0
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = ((oy + y) * img.width + ox + x) * 4
      let v = Math.max(img.data[i], img.data[i + 1], img.data[i + 2])
      if (invert) v = 255 - v
      val[y * w + x] = v
      if (v < lo) lo = v
      if (v > hi) hi = v
    }
  }
  const span = Math.max(1, hi - lo)
  for (let Y = 0; Y < H; Y++) {
    const sy = Math.min(h - 1, (Y + 0.5) / scale - 0.5)
    const y0 = Math.max(0, Math.floor(sy))
    const y1 = Math.min(h - 1, y0 + 1)
    const fy = Math.max(0, sy - y0)
    for (let X = 0; X < W; X++) {
      const sx = Math.min(w - 1, (X + 0.5) / scale - 0.5)
      const x0 = Math.max(0, Math.floor(sx))
      const x1 = Math.min(w - 1, x0 + 1)
      const fx = Math.max(0, sx - x0)
      const v = (val[y0 * w + x0] * (1 - fx) + val[y0 * w + x1] * fx) * (1 - fy) +
        (val[y1 * w + x0] * (1 - fx) + val[y1 * w + x1] * fx) * fy
      data[Y * W + X] = Math.max(0, Math.min(255, Math.round((v - lo) / span * 255)))
    }
  }
  return { width: W, height: H, data }
}

export interface RumourPanelReading {
  header: Rect
  body: Rect
  lines: Array<{ rect: Rect, text: string }>
}

function isRumoursHeader (text: string): boolean {
  const c = text.toLowerCase().replace(/[^a-z]/g, '')
  return c.startsWith('island') || c.startsWith('isla') || c.includes('rumour') || c.includes('rumor')
}

// A found panel with its button's text checked, and each rumour line read.
// Null when the button doesn't say Island Rumours.
export function readRumourLines (img: ImageData, g: RumourPanelGeometry, readLine: (l: LineImage) => string): RumourPanelReading | null {
  // White letters on grey: inverted to dark on light.
  if (!isRumoursHeader(readLine(lineImage(img, g.header, true)))) return null
  return {
    header: g.header,
    body: g.body,
    lines: g.lines.map(rect => ({ rect, text: readLine(lineImage(img, rect, false)) }))
  }
}

// A charted island's tooltip (hovering a node on the Uncharted Waters map):
// the map's name, then "Biome: …", then its blue mods. Once charted, the
// rumour's wording is gone, but the map's name says which rumour it was
// (RuneTracker's RumourMapTooltipReader). Found by its blue mod lines, with
// the two text lines just above them.
// mods: the widest blue mod line, for the tooltip's width.
export interface MapTooltipGeometry { title: Rect, biome: Rect, mods: Rect }

export interface BlueMask {
  // A byte per pixel, 1 where it's blue.
  at: Uint8Array
  // How many blue ones each row has: most rows of a screen have next to none.
  inRow: Int32Array
}

export function blueMask (img: ImageData): BlueMask {
  const d = img.data
  const at = new Uint8Array(img.width * img.height)
  const inRow = new Int32Array(img.height)
  for (let y = 0, p = 0, i = 0; y < img.height; y++) {
    let n = 0
    for (let x = 0; x < img.width; x++, p++, i += 4) {
      const b = d[i]
      if (b < 128) continue
      const g = d[i + 1]
      const r = d[i + 2]
      // Hue between cyan-blue and violet.
      if (r < b && b - g > 25 && (b - Math.min(g, r)) / b >= 0.25) { at[p] = 1; n++ }
    }
    inRow[y] = n
  }
  return { at, inRow }
}

function isBright (img: ImageData, blue: BlueMask, x: number, y: number) {
  const i = (y * img.width + x) * 4
  return Math.max(img.data[i], img.data[i + 1], img.data[i + 2]) >= 105 && blue.at[y * img.width + x] === 0
}

// Bands of rows where `enough` says there's text, gaps of `gap` rows merged.
// Top to bottom.
function bands (y0: number, y1: number, gap: number, enough: (y: number) => boolean): Array<[number, number]> {
  const out: Array<[number, number]> = []
  for (let y = y0; y < y1; y++) {
    if (!enough(y)) continue
    const last = out[out.length - 1]
    if (last && y - last[1] <= gap + 1) last[1] = y
    else out.push([y, y])
  }
  return out
}

// The widest stretch of columns holding `test` ink, gaps up to `gap` bridged.
function widestRun (x0: number, x1: number, y0: number, y1: number, gap: number, test: (x: number, y: number) => boolean): Rect | null {
  let best: Rect | null = null
  let start = -1
  let last = -1
  const close = () => {
    if (start >= 0 && (!best || last - start + 1 > best.width)) best = { x: start, y: y0, width: last - start + 1, height: y1 - y0 + 1 }
  }
  for (let x = x0; x < x1; x++) {
    let ink = false
    for (let y = y0; y <= y1 && !ink; y++) ink = test(x, y)
    if (!ink) continue
    if (start < 0 || x - last > gap) { close(); start = x }
    last = x
  }
  close()
  return best
}

// `blueAt`: the image's blueMask, when more than one place is looked at.
export function findMapTooltip (img: ImageData, cursor: { x: number, y: number }, refH = img.height, blueAt = blueMask(img)): MapTooltipGeometry | null {
  const W = img.width
  const H = img.height
  const x0 = Math.max(0, Math.round(cursor.x - refH * 0.75))
  const x1 = Math.min(W, Math.round(cursor.x + refH * 0.75))
  const y0 = Math.max(0, Math.round(cursor.y - refH * 0.8))
  const y1 = Math.min(H, Math.round(cursor.y + refH * 0.8))
  if (x1 - x0 < 10 || y1 - y0 < 10) return null
  const blueOf = (x: number, y: number) => blueAt.at[y * W + x] === 1
  const minBlue = Math.max(4, Math.round(refH * 0.015))
  const blueRow = (y: number) => {
    if (blueAt.inRow[y] < minBlue) return false
    let n = 0
    for (let i = y * W + x0; i < y * W + x1; i++) n += blueAt.at[i]
    return n >= minBlue
  }
  const minH = Math.max(3, Math.round(refH * 0.008))
  const blue = bands(y0, y1, Math.round(refH * 0.004), blueRow).filter(([a, b]) => b - a + 1 >= minH)
  // The first blue line of a block: nothing blue just above it.
  const tops = blue.filter((b, i) => i === 0 || b[0] - blue[i - 1][1] > refH * 0.03)
  tops.sort((a, b) => Math.abs(a[0] - cursor.y) - Math.abs(b[0] - cursor.y))
  for (const [top, bottom] of tops) {
    // The widest run of blue: glowing island icons level with the mods on
    // the map would stretch a plain extent off the tooltip's centre.
    const mods = widestRun(x0, x1, top, bottom, Math.round(refH * 0.03), blueOf)
    if (!mods || mods.width < refH * 0.08) continue
    const cx = mods.x + mods.width / 2
    const half = mods.width / 2 + refH * 0.05
    const wx0 = Math.max(0, Math.round(cx - half))
    const wx1 = Math.min(W, Math.round(cx + half))
    const brightOf = (x: number, y: number) => isBright(img, blueAt, x, y)
    const brightRow = (y: number) => {
      let n = 0
      for (let x = wx0; x < wx1 && n < 2; x++) if (brightOf(x, y)) n++
      return n === 2
    }
    const above = bands(Math.max(0, Math.round(top - refH * 0.16)), top, Math.round(refH * 0.003), brightRow)
      .filter(([a, b]) => b - a + 1 >= minH)
    if (above.length < 2) continue
    const biomeBand = above[above.length - 1]
    const titleBand = above[above.length - 2]
    if (top - biomeBand[1] > refH * 0.06 || biomeBand[0] - titleBand[1] > refH * 0.07) continue
    // Widest runs: an opened island's panel has a close button by its title.
    const biome = widestRun(wx0, wx1, biomeBand[0], biomeBand[1], Math.round(refH * 0.03), brightOf)
    const title = widestRun(wx0, wx1, titleBand[0], titleBand[1], Math.round(refH * 0.03), brightOf)
    if (!biome || !title) continue
    // Both centred over the mods, as the game lays it out.
    const mid = (r: Rect) => r.x + r.width / 2
    if (Math.abs(mid(title) - cx) > refH * 0.05 || Math.abs(mid(biome) - cx) > refH * 0.05) continue
    return { title, biome, mods }
  }
  return null
}

// The map's name from a charted island's tooltip, once "Biome:" is read under
// it. Null for any other tooltip.
export function readMapTooltip (img: ImageData, g: MapTooltipGeometry, readLine: (l: LineImage) => string): { title: string, rect: Rect, mods: Rect } | null {
  // Light text on dark: inverted to dark on light.
  const biome = readLine(lineImage(img, g.biome, true)).toLowerCase().replace(/[^a-z]/g, '')
  if (!/^b[il1]om/.test(biome) && !biome.startsWith('biome')) return null
  const title = readLine(lineImage(img, g.title, true)).trim()
  return title ? { title, rect: g.title, mods: g.mods } : null
}
