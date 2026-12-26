// Runeshape Combinations panel (PoE 2), read from pixels alone: where each
// row's reward text sits, the rune icon cells beside or above it, which of
// them are gilded (thick gold frame, three tabs), and for each gilded one a
// 64-bit dHash of its glyph plus a hue bucket, to name the rune when the
// combination table can't.
//
// A faithful port of RuneTracker's RuneIconFingerprinter and the text-row
// chain in front of it (KeepBlackAndNeighbors, PreprocessForOcr,
// FindContentBounds, DetectRowPositions). Same constants, same rounding (C#
// Math.Round is round-half-to-even, see `round`), same bit order in the hash,
// so hashes match the shipped rune-seed.json (hashVersion 3).
//
// Pure: no opencv, no tesseract, no Node APIs. Images are BGRA, as Woke's
// screenshots are.

export interface Rect { x: number, y: number, width: number, height: number }

export interface BgraImage { width: number, height: number, data: Uint8Array }

export interface IconCell {
  // The cell as drawn; for a gilded cell that includes its gold frame.
  rect: Rect
  // The cell's slot on the row's evenly pitched lattice.
  glyph: Rect
  // Share of the cell's border ring that is gold.
  ring: number
  gilded: boolean
  ambiguous: boolean
}

export interface RuneKey {
  cellIndex: number
  cellCount: number
  rect: Rect
  // 16 hex chars of the unsigned 64-bit dHash.
  hash: string
  // 30-degree hue bucket of the glyph's colour, -1 for plain brown ink.
  hue: number
}

export interface CombinationRow {
  // The row's name text box, right of the icons (or the line under them).
  text: Rect
  cells: IconCell[]
  keys: RuneKey[]
}

// ---- Capture box ----

// RuneTracker's OcrResolutionProfiles. The panel scales with the window's
// height and is anchored left, so other sizes use the same fractions.
const PROFILES: Record<number, Rect> = {
  900: { x: 43, y: 128, width: 414, height: 447 },
  1080: { x: 52, y: 154, width: 497, height: 536 },
  1440: { x: 69, y: 205, width: 663, height: 715 },
  2160: { x: 104, y: 308, width: 994, height: 1072 }
}

export function combinationsRegion (winW: number, winH: number): Rect {
  const p = PROFILES[winH] ?? {
    x: Math.round(winH * 52 / 1080),
    y: Math.round(winH * 154 / 1080),
    width: Math.round(winH * 497 / 1080),
    height: Math.round(winH * 536 / 1080)
  }
  const x = Math.max(0, Math.min(p.x, winW - 1))
  const y = Math.max(0, Math.min(p.y, winH - 1))
  return {
    x,
    y,
    width: Math.max(1, Math.min(p.width, winW - x)),
    height: Math.max(1, Math.min(p.height, winH - y))
  }
}

// ---- C# numeric helpers ----

// C# Math.Round: halves go to the even neighbour.
function round (v: number): number {
  const f = Math.floor(v)
  const d = v - f
  if (d > 0.5) return f + 1
  if (d < 0.5) return f
  return f % 2 === 0 ? f : f + 1
}

const trunc = Math.trunc

function idiv (a: number, b: number): number {
  return Math.trunc(a / b)
}

function median (values: number[]): number {
  const s = [...values].sort((a, b) => a - b)
  return s[s.length >> 1]
}

// Every error in a plain cell's width is an over-estimate (decorated frames,
// two slots paired as one), so with an even count take the smaller middle.
function lowerMedian (values: number[]): number {
  const s = [...values].sort((a, b) => a - b)
  return s[(s.length - 1) >> 1]
}

function hsv (r: number, g: number, b: number): [number, number, number] {
  const rd = r / 255
  const gd = g / 255
  const bd = b / 255
  const max = Math.max(rd, Math.max(gd, bd))
  const min = Math.min(rd, Math.min(gd, bd))
  const delta = max - min
  let hue: number
  if (delta < 1e-9) hue = 0
  else if (max === rd) hue = 60 * (((gd - bd) / delta) % 6)
  else if (max === gd) hue = 60 * (((bd - rd) / delta) + 2)
  else hue = 60 * (((rd - gd) / delta) + 4)
  if (hue < 0) hue += 360
  const sat = max < 1e-9 ? 0 : delta / max
  return [hue, sat, max]
}

// ---- Constants (RuneIconFingerprinter) ----

const MIN_CELL_PX = 24
// Gilded rings measured 0.26-0.30, plain 0.00-0.07 on the real captures.
const GOLD_RING_THRESHOLD = 0.15
const AMBIGUOUS_GOLD_RING_LOW = 0.09
// Gold against its surroundings: a hovered row is washed gold all over.
const MIN_GOLD_CONTRAST = 0.15
const AMBIENT_GAP_RATIO = 0.09
const AMBIENT_BAND_RATIO = 0.13
// Icon height as a multiple of the row's text height (same UI scale).
const ICON_TO_TEXT_HEIGHT_RATIO = 1.9
const ZONE_ABOVE_TEXT_RATIO = 3.0
const ZONE_BELOW_TEXT_RATIO = 2.0
// Eight-icon rows reach ~65% of the panel; the strip-end gap, not this, keeps text out.
const MAX_ICON_STRIP_FRACTION = 0.80
const BORDER_RUN_MIN_RATIO = 0.6
const BORDER_RUN_MAX_RATIO = 1.35
const MIN_BORDER_COLUMNS = 4
const BORDER_COLUMN_COVERAGE = 0.85
const DARK_LINE_MAX_VALUE = 0.25
const DARK_LINE_COVERAGE = 0.5
const GOLD_REFINE_RATIO = 0.2
const GOLD_LINE_COVERAGE = 0.4
const GOLD_GAP_TOLERANCE = 2
const BORDER_MERGE_GAP_PX = 2
const CELL_WIDTH_MIN_RATIO = 0.85
const CELL_WIDTH_MAX_RATIO = 1.35
const STRIP_END_GAP_RATIO = 1.5
// Pulls the band towards its own text line; under one cell's worth of score.
const ROW_DISTANCE_PENALTY = 400
// The cells' dark bottom bevel pins the band vertically (RUNE-22).
const BEVEL_LINE_WEIGHT = 40_000
const SQUARE_SNAP_RATIO = 0.25
const BEVEL_SAMPLE_BAND_RATIO = 0.7
const LATTICE_CENTRE_TOLERANCE = 5
const LATTICE_SNAP_TOLERANCE = 4
const GILDED_WIDTH_ALLOWANCE = 10
const COLOUR_SATURATION_MIN = 0.35
const COLOUR_VALUE_MIN = 0.45
const MIN_COLOURED_PIXEL_RATIO = 0.01
const NO_COLOUR_BUCKET = -1
const GLYPH_INSET_RATIO = 0.2
const PLATE_FRAME_REACH_RATIO = 0.35
const PLATE_OUTER_REACH_RATIO = 0.12
const PLATE_GOLD_COVERAGE = 0.5
const PLATE_SAMPLE_BAND_RATIO = 0.5
const PLATE_MIN_SIZE_RATIO = 0.35
const PLATE_MAX_SIZE_RATIO = 0.98
const PLATE_MAX_ASPECT_SKEW = 1.3
const PLATE_INSET_RATIO = 0.06
const SPRITE_SIZE = 64

// ---- Per-image pixel classes ----

// Ink, gold and dark are fixed per pixel, so they're worked out once per
// image (the placement search re-reads the same pixels thousands of times),
// with running counts, so how many are in a line or a box is a few look-ups.
interface Px {
  w: number
  h: number
  data: Uint8Array
  ink: Uint8Array
  dark: Uint8Array
  // Ink above row y in column x, at y * w + x.
  inkAbove: Int32Array
  // Gold above and left of (x, y), at y * (w + 1) + x.
  goldSum: Int32Array
}

const pxCache = new WeakMap<Uint8Array, Px>()

function pixels (img: BgraImage): Px {
  const cached = pxCache.get(img.data)
  if (cached && cached.w === img.width && cached.h === img.height) return cached
  const w = img.width
  const h = img.height
  const d = img.data
  const n = w * h
  const ink = new Uint8Array(n)
  const dark = new Uint8Array(n)
  const inkAbove = new Int32Array(n + w)
  const goldSum = new Int32Array((w + 1) * (h + 1))
  for (let y = 0, i = 0; y < h; y++) {
    let goldInRow = 0
    for (let x = 0; x < w; x++, i++) {
      const b = d[i * 4]
      const g = d[i * 4 + 1]
      const r = d[i * 4 + 2]
      // hsv() without the hue, which only a possible gold needs.
      const v = Math.max(r, g, b) / 255
      const s = v < 1e-9 ? 0 : (v - Math.min(r, g, b) / 255) / v
      if (s > 0.28 || v < 0.35) ink[i] = 1
      if (v < DARK_LINE_MAX_VALUE) dark[i] = 1
      // Gold's hue has red highest and blue lowest.
      if (s > 0.35 && v > 0.35 && r >= g && g >= b) {
        const hue = hsv(r, g, b)[0]
        if (hue >= 35 && hue <= 58) goldInRow++
      }
      inkAbove[i + w] = inkAbove[i] + ink[i]
      goldSum[(y + 1) * (w + 1) + x + 1] = goldSum[y * (w + 1) + x + 1] + goldInRow
    }
  }
  const px = { w, h, data: d, ink, dark, inkAbove, goldSum }
  pxCache.set(img.data, px)
  return px
}

function isInk (px: Px, x: number, y: number) {
  return x >= 0 && x < px.w && y >= 0 && y < px.h && px.ink[y * px.w + x] === 1
}

function isDark (px: Px, x: number, y: number) {
  return x >= 0 && x < px.w && y >= 0 && y < px.h && px.dark[y * px.w + x] === 1
}

function inkColumnCount (px: Px, x: number, y0: number, y1: number) {
  const a = Math.max(0, y0)
  const b = Math.min(px.h - 1, y1)
  if (b < a) return 0
  return px.inkAbove[(b + 1) * px.w + x] - px.inkAbove[a * px.w + x]
}

// Gold pixels in a box, both ends included, inside the image.
function goldIn (px: Px, x0: number, y0: number, x1: number, y1: number) {
  const n = px.w + 1
  return px.goldSum[(y1 + 1) * n + x1 + 1] - px.goldSum[y0 * n + x1 + 1] - px.goldSum[(y1 + 1) * n + x0] + px.goldSum[y0 * n + x0]
}

// Gold pixels in row y over columns x0..x1 (clamped to the image).
function goldCount (px: Px, x0: number, x1: number, y: number) {
  const a = Math.max(0, x0)
  const b = Math.min(px.w - 1, x1)
  if (b < a || y < 0 || y >= px.h) return 0
  return goldIn(px, a, y, b, y)
}

// Gold pixels in column x over rows y0..y1 (clamped to the image).
function goldColumnCount (px: Px, x: number, y0: number, y1: number) {
  const a = Math.max(0, y0)
  const b = Math.min(px.h - 1, y1)
  if (b < a || x < 0 || x >= px.w) return 0
  return goldIn(px, x, a, x, b)
}

// Share of gold in the frame `edge` pixels wide around the inside of a box,
// over what of it is inside the image.
function goldInFrame (px: Px, box: Rect, edge: number) {
  let total = 0
  let gold = 0
  const count = (inset: number, sign: number) => {
    const x0 = Math.max(0, box.x + inset)
    const y0 = Math.max(0, box.y + inset)
    const x1 = Math.min(px.w, box.x + box.width - inset) - 1
    const y1 = Math.min(px.h, box.y + box.height - inset) - 1
    if (x1 < x0 || y1 < y0) return
    total += sign * (x1 - x0 + 1) * (y1 - y0 + 1)
    gold += sign * goldIn(px, x0, y0, x1, y1)
  }
  count(0, 1)
  count(edge, -1)
  return total === 0 ? 0 : gold / total
}

// ---- Cells ----

interface Band { top: number, bottom: number }

export function detectCells (img: BgraImage, searchTop: number, searchBottom: number, rowY: number, rowH: number): IconCell[] {
  return cellsOf(pixels(img), searchTop, searchBottom, rowY, rowH)
}

function cellsOf (px: Px, searchTop: number, searchBottom: number, rowY: number, rowH: number): IconCell[] {
  if (rowH <= 0) return []
  const expectedIconHeight = round(rowH * ICON_TO_TEXT_HEIGHT_RATIO)
  const zoneTop = Math.max(Math.max(0, searchTop), rowY - round(rowH * ZONE_ABOVE_TEXT_RATIO))
  const zoneBottom = Math.min(Math.min(px.h, searchBottom), rowY + round(rowH * ZONE_BELOW_TEXT_RATIO))
  if (zoneBottom - zoneTop < MIN_CELL_PX) return []
  const band = locateIconRow(px, zoneTop, zoneBottom, expectedIconHeight, rowY + idiv(rowH, 2))
  if (!band) return []
  return segmentIconCells(px, band.top, band.bottom)
}

// Tries every placement in the zone and keeps the one that segments into the
// most consistent cells. Voting on ink-run lengths was swamped in two-icon
// rows by glyph strokes and shadow (RUNE-12).
function locateIconRow (px: Px, zoneTop: number, zoneBottom: number, expectedIconHeight: number, textCentreY: number): Band | null {
  if (zoneBottom - zoneTop < MIN_CELL_PX || expectedIconHeight <= 0) return null
  let bestScore = -Infinity
  let bestTop = 0
  let bestBottom = 0
  for (const rowHeight of candidateRowHeights(expectedIconHeight)) {
    for (let top = zoneTop; top + rowHeight <= zoneBottom; top++) {
      const bottom = top + rowHeight - 1
      let score = scorePlacement(px, top, bottom)
      if (score === null) continue
      // A neighbour row's icons segment just as well; prefer this row's own.
      if (textCentreY >= 0) score -= Math.abs(idiv(top + bottom, 2) - textCentreY) * ROW_DISTANCE_PENALTY
      if (score > bestScore) {
        bestScore = score
        bestTop = top
        bestBottom = bottom
      }
    }
  }
  if (bestScore <= 0) return locateIconRowByInkRuns(px, zoneTop, zoneBottom, expectedIconHeight)
  return snapToSquareCells(px, bestTop, bestBottom)
}

// Cells are square: re-derive the band's height from its plain cells' width,
// keeping the bottom (on the bevel line). Needs two plain cells to agree.
function snapToSquareCells (px: Px, top: number, bottom: number): Band {
  const cells = segmentIconCells(px, top, bottom)
  const plainWidths = cells.filter(c => !c.gilded).map(c => c.rect.width)
  if (plainWidths.length < 2) return { top, bottom }
  const cellWidth = lowerMedian(plainWidths)
  const rowHeight = bottom - top + 1
  const tolerance = round(rowHeight * SQUARE_SNAP_RATIO)
  if (cellWidth < MIN_CELL_PX || Math.abs(cellWidth - rowHeight) > tolerance) return { top, bottom }
  return { top: Math.max(0, bottom - cellWidth + 1), bottom }
}

// How much row y looks like the cells' own bottom bevel: dark inside the
// cells, discounted by dark in the gaps (the row bar's edge runs through them).
function bevelLineScore (px: Px, cells: IconCell[], y: number) {
  let insideTotal = 0
  let insideDark = 0
  let gapTotal = 0
  let gapDark = 0
  for (let i = 0; i < cells.length; i++) {
    const c = cells[i].rect
    const right = c.x + c.width
    const margin = round(c.width * (1 - BEVEL_SAMPLE_BAND_RATIO) / 2)
    for (let x = Math.max(0, c.x + margin); x < Math.min(px.w, right - margin); x++) {
      insideTotal++
      if (isDark(px, x, y)) insideDark++
    }
    if (i + 1 >= cells.length) continue
    for (let x = Math.max(0, right); x < Math.min(px.w, cells[i + 1].rect.x); x++) {
      gapTotal++
      if (isDark(px, x, y)) gapDark++
    }
  }
  if (insideTotal === 0) return 0
  const inside = insideDark / insideTotal
  const gap = gapTotal === 0 ? 0 : gapDark / gapTotal
  return inside * (1 - gap)
}

// The text-height ratio is a calibration, so try heights around it.
function candidateRowHeights (expectedIconHeight: number): number[] {
  const out: number[] = []
  for (const scale of [1.0, 0.92, 1.08, 0.85, 1.15]) {
    const h = round(expectedIconHeight * scale)
    if (h >= MIN_CELL_PX) out.push(h)
  }
  return out
}

// Cell count dominates, then the bevel line under the band, then how far the
// gilded rings stand apart from the plain ones, then even square widths.
function scorePlacement (px: Px, top: number, bottom: number): number | null {
  const cells = segmentIconCells(px, top, bottom)
  if (cells.length < 2) return null
  let widths = cells.filter(c => !c.gilded).map(c => c.rect.width)
  if (widths.length === 0) widths = cells.map(c => c.rect.width)
  const spread = Math.max(...widths) - Math.min(...widths)
  const rowHeight = bottom - top + 1
  let squareness = 0
  for (const w of widths) squareness += Math.abs(w - rowHeight)
  const bevel = bevelLineScore(px, cells, bottom)
  // Largest gap in the sorted rings, so a row with two gilded runes isn't
  // beaten by a misplaced band that lost one of them (RUNE-22).
  const rings = cells.map(c => c.ring).sort((a, b) => b - a)
  let separation = 0
  for (let i = 1; i < rings.length; i++) separation = Math.max(separation, rings[i - 1] - rings[i])
  return (cells.length * 100_000) +
    trunc(bevel * BEVEL_LINE_WEIGHT) +
    trunc(separation * 20_000) -
    (spread * 200) -
    (squareness * 20)
}

// The old median-of-ink-runs placement: a rough band for a zone the search
// can't score at all.
function locateIconRowByInkRuns (px: Px, zoneTop: number, zoneBottom: number, expectedIconHeight: number): Band | null {
  if (zoneBottom - zoneTop < MIN_CELL_PX || expectedIconHeight <= 0) return null
  const minRun = Math.max(idiv(MIN_CELL_PX, 2), trunc(expectedIconHeight * BORDER_RUN_MIN_RATIO))
  const maxRun = Math.ceil(expectedIconHeight * BORDER_RUN_MAX_RATIO)
  const scanWidth = Math.max(1, Math.min(px.w, trunc(px.w * MAX_ICON_STRIP_FRACTION)))

  const candidates: Array<{ x: number, top: number, bottom: number }> = []
  for (let x = 0; x < scanWidth; x++) {
    let runStart = -1
    for (let y = zoneTop; y <= zoneBottom; y++) {
      if (y < zoneBottom && isInk(px, x, y)) {
        if (runStart < 0) runStart = y
        continue
      }
      if (runStart >= 0) {
        const len = y - runStart
        if (len >= minRun && len <= maxRun) candidates.push({ x, top: runStart, bottom: y - 1 })
        runStart = -1
      }
    }
  }
  if (candidates.length < MIN_BORDER_COLUMNS) return null

  let top = median(candidates.map(c => c.top))
  let bottom = median(candidates.map(c => c.bottom))
  const rowHeight = bottom - top + 1
  if (rowHeight < MIN_CELL_PX) return null
  const kept = candidates.filter(c => Math.min(c.bottom, bottom) - Math.max(c.top, top) + 1 >= 0.8 * rowHeight)
  if (kept.length < MIN_BORDER_COLUMNS) return null
  top = median(kept.map(c => c.top))
  bottom = median(kept.map(c => c.bottom))

  // Shadow under wide rows reads as ink; walk up to the dark bevel line.
  const columns = [...new Set(kept.map(c => c.x))]
  const requiredDark = Math.ceil(columns.length * DARK_LINE_COVERAGE)
  for (let y = bottom; y >= top + minRun - 1; y--) {
    let dark = 0
    for (const x of columns) if (isDark(px, x, y)) dark++
    if (dark >= requiredDark) {
      bottom = y
      break
    }
  }
  return bottom - top + 1 < MIN_CELL_PX ? null : { top, bottom }
}

// Splits the band into cells from its vertical border lines (columns inked
// over nearly the whole height; glyph strokes never are), pairs them left to
// right into square-ish cells, and stops at the gap where the name text starts.
function segmentIconCells (px: Px, rowTop: number, rowBottom: number): IconCell[] {
  const rowHeight = rowBottom - rowTop + 1
  if (rowHeight < MIN_CELL_PX || rowTop < 0 || rowBottom >= px.h) return []

  const scanWidth = Math.max(1, Math.min(px.w, trunc(px.w * MAX_ICON_STRIP_FRACTION)))
  const requiredInk = Math.ceil(rowHeight * BORDER_COLUMN_COVERAGE)
  const isBorder: boolean[] = new Array(scanWidth)
  for (let x = 0; x < scanWidth; x++) isBorder[x] = inkColumnCount(px, x, rowTop, rowBottom) >= requiredInk

  const runs = findRuns(isBorder, BORDER_MERGE_GAP_PX)
  if (runs.length < 2) return []

  const minWidth = Math.ceil(rowHeight * CELL_WIDTH_MIN_RATIO)
  const maxWidth = Math.floor(rowHeight * CELL_WIDTH_MAX_RATIO)
  const stripEndGap = rowHeight * STRIP_END_GAP_RATIO

  let cells: IconCell[] = []
  let k = 0
  while (k < runs.length) {
    const leftStart = runs[k].start
    let found = -1
    for (let j = k + 1; j < runs.length; j++) {
      const cellWidth = runs[j].end - leftStart + 1
      if (cellWidth < minWidth) continue // a glyph stroke, not the right border
      if (cellWidth <= maxWidth) found = j
      break
    }
    if (found < 0) {
      k++
      continue
    }
    if (cells.length > 0) {
      const last = cells[cells.length - 1].rect
      if (leftStart - (last.x + last.width - 1) > stripEndGap) break // the name text starts here
    }
    const cell = buildCell(px, leftStart, runs[found].end, rowTop, rowBottom)
    cells.push(cell)
    // A gold frame's anti-aliased outer edge can show as a hairline run just
    // past the right border: it belongs to this cell.
    k = found + 1
    while (k < runs.length && runs[k].start <= cell.rect.x + cell.rect.width - 1 + GOLD_GAP_TOLERANCE) k++
  }

  cells = regulariseToLattice(px, cells, rowTop, rowBottom)
  return assignLatticeGlyphBounds(cells, rowTop, rowHeight)
}

function buildCell (px: Px, leftStart: number, rightEnd: number, rowTop: number, rowBottom: number): IconCell {
  const [x0, x1] = widenToGoldColumns(px, leftStart, rightEnd, rowTop, rowBottom)
  const [y0, y1] = refineToGoldBorder(px, x0, x1, rowTop, rowBottom)
  const rect = { x: x0, y: y0, width: x1 - x0 + 1, height: y1 - y0 + 1 }
  const ring = goldHueRingProportion(px, rect)
  const ambient = ambientGoldProportion(px, rect)
  const gilded = ring >= GOLD_RING_THRESHOLD && ring - ambient >= MIN_GOLD_CONTRAST
  const ambiguous = !gilded && ring >= AMBIGUOUS_GOLD_RING_LOW
  return { rect, glyph: rect, ring, gilded, ambiguous }
}

// A row's cells are identical and evenly pitched, so it has three numbers:
// start, cell width, pitch. Taking each as a median makes one misread border
// one bad vote; cells that disagree with the lattice are re-measured on it and
// skipped slots filled.
function regulariseToLattice (px: Px, cells: IconCell[], rowTop: number, rowBottom: number): IconCell[] {
  if (cells.length < 3) return cells
  const lefts = cells.map(c => c.rect.x)
  const gaps: number[] = []
  for (let i = 1; i < lefts.length; i++) if (lefts[i] > lefts[i - 1]) gaps.push(lefts[i] - lefts[i - 1])
  if (gaps.length === 0) return cells
  const pitch = median(gaps)
  if (pitch < MIN_CELL_PX) return cells

  const slots = lefts.map(x => round((x - lefts[0]) / pitch))
  const origin = median(lefts.map((x, i) => x - slots[i] * pitch))
  // Gilded cells are wider by their frame; they don't set the width.
  const plainWidths = cells.filter(c => !c.gilded).map(c => c.rect.width)
  const cellWidth = plainWidths.length > 0 ? median(plainWidths) : median(cells.map(c => c.rect.width))
  if (cellWidth < MIN_CELL_PX) return cells

  const rebuilt: IconCell[] = []
  for (let slot = slots[0]; slot <= slots[slots.length - 1]; slot++) {
    const latticeX = origin + slot * pitch
    const original = cells.filter((_, i) => slots[i] === slot)
    if (original.length === 1 && fitsLattice(original[0], latticeX, cellWidth)) {
      rebuilt.push(original[0])
      continue
    }
    const x1 = latticeX + cellWidth - 1
    if (latticeX < 0 || x1 >= px.w) continue
    rebuilt.push(buildCell(px, latticeX, x1, rowTop, rowBottom))
  }
  return rebuilt.length >= cells.length ? rebuilt : cells
}

// Judged by centre: a decorated cell overflows its slot on both sides.
// The tolerances are pixels at 1440p (a 45 px cell); larger screens scale
// them, or at 4K a gilded cell's frame overflowed the allowance and the cell
// was rebuilt as a plain one. Smaller screens keep them as they are.
const TUNED_CELL_PX = 45
function fitsLattice (cell: IconCell, latticeX: number, cellWidth: number) {
  const k = Math.max(1, cellWidth / TUNED_CELL_PX)
  const cellCentre = cell.rect.x + idiv(cell.rect.width, 2)
  const slotCentre = latticeX + idiv(cellWidth, 2)
  if (Math.abs(cellCentre - slotCentre) > LATTICE_CENTRE_TOLERANCE * k) return false
  const extra = cell.rect.width - cellWidth
  return extra >= -LATTICE_SNAP_TOLERANCE * k && extra <= GILDED_WIDTH_ALLOWANCE * k
}

// Gives each gilded or ambiguous cell its lattice slot: one pitch from its
// nearest plain neighbour, or centred on its own frame without one.
function assignLatticeGlyphBounds (cells: IconCell[], rowTop: number, rowHeight: number): IconCell[] {
  if (cells.length === 0) return cells
  const plain = cells.map((cell, index) => ({ cell, index })).filter(t => !t.cell.gilded && !t.cell.ambiguous)
  const pitches: number[] = []
  for (let i = 1; i < plain.length; i++) {
    const slots = plain[i].index - plain[i - 1].index
    const right = (plain[i].cell.rect.x + plain[i].cell.rect.width) - (plain[i - 1].cell.rect.x + plain[i - 1].cell.rect.width)
    if (slots > 0 && right > 0) pitches.push(idiv(right, slots))
  }
  const pitch = pitches.length > 0 ? median(pitches) : 0

  for (let i = 0; i < cells.length; i++) {
    const cell = cells[i]
    if (!cell.gilded && !cell.ambiguous) continue
    const prev = [...plain].reverse().find(t => t.index < i)
    const next = plain.find(t => t.index > i)
    let right: number
    if (pitch > 0 && prev && prev.cell.rect.width > 0) {
      right = prev.cell.rect.x + prev.cell.rect.width + pitch * (i - prev.index)
    } else if (pitch > 0 && next && next.cell.rect.width > 0) {
      right = next.cell.rect.x + next.cell.rect.width - pitch * (next.index - i)
    } else {
      right = cell.rect.x + idiv(cell.rect.width + rowHeight, 2)
    }
    cells[i] = { ...cell, glyph: { x: right - rowHeight, y: rowTop, width: rowHeight, height: rowHeight } }
  }
  return cells
}

// Widens a cell to its own gold border rows, which sit a few px outside the
// plain cells' shared extent.
function refineToGoldBorder (px: Px, x0: number, x1: number, rowTop: number, rowBottom: number): [number, number] {
  const rowHeight = rowBottom - rowTop + 1
  const reach = Math.max(1, Math.ceil(rowHeight * GOLD_REFINE_RATIO))
  const required = Math.ceil((x1 - x0 + 1) * GOLD_LINE_COVERAGE)
  const isGoldRow = (y: number) => y >= 0 && y < px.h && goldCount(px, x0, x1, y) >= required
  return [extendWhileGold(rowTop, -1, reach, isGoldRow), extendWhileGold(rowBottom, +1, reach, isGoldRow)]
}

// The same sideways: a thick gold frame's outer edge can split off its border run.
function widenToGoldColumns (px: Px, x0: number, x1: number, rowTop: number, rowBottom: number): [number, number] {
  const rowHeight = rowBottom - rowTop + 1
  const reach = Math.max(1, Math.ceil(rowHeight * GOLD_REFINE_RATIO))
  const required = Math.ceil(rowHeight * GOLD_LINE_COVERAGE)
  const isGoldColumn = (x: number) => x >= 0 && x < px.w && goldColumnCount(px, x, rowTop, rowBottom) >= required
  return [extendWhileGold(x0, -1, reach, isGoldColumn), extendWhileGold(x1, +1, reach, isGoldColumn)]
}

function extendWhileGold (start: number, step: number, reach: number, isGoldLine: (p: number) => boolean) {
  let last = start
  let misses = 0
  for (let i = 1; i <= reach; i++) {
    const pos = start + step * i
    if (isGoldLine(pos)) {
      last = pos
      misses = 0
    } else if (++misses >= GOLD_GAP_TOLERANCE) {
      break
    }
  }
  return last
}

// Runs of true, merging runs no more than mergeGap apart.
function findRuns (flags: boolean[], mergeGap: number): Array<{ start: number, end: number }> {
  const runs: Array<{ start: number, end: number }> = []
  let start = -1
  for (let i = 0; i <= flags.length; i++) {
    const on = i < flags.length && flags[i]
    if (on) {
      if (start < 0) start = i
      continue
    }
    if (start < 0) continue
    if (runs.length > 0 && start - runs[runs.length - 1].end <= mergeGap) runs[runs.length - 1].end = i - 1
    else runs.push({ start, end: i - 1 })
    start = -1
  }
  return runs
}

// Share of gold in the cell's outer border ring.
function goldHueRingProportion (px: Px, cell: Rect) {
  return goldInFrame(px, cell, Math.max(1, trunc(Math.min(cell.width, cell.height) * 0.12)))
}

// Share of gold in a band just outside the cell: the parchment around a real
// frame, but gold too when the game tints the hovered row.
function ambientGoldProportion (px: Px, cell: Rect) {
  const side = Math.min(cell.width, cell.height)
  const gap = Math.max(2, round(side * AMBIENT_GAP_RATIO))
  const band = Math.max(2, round(side * AMBIENT_BAND_RATIO))
  const o = gap + band
  return goldInFrame(px, { x: cell.x - o, y: cell.y - o, width: cell.width + 2 * o, height: cell.height + 2 * o }, band)
}

// ---- Keys ----

export function extractRowKeys (img: BgraImage, searchTop: number, searchBottom: number, rowY: number, rowH: number): RuneKey[] {
  const px = pixels(img)
  return keysOf(px, cellsOf(px, searchTop, searchBottom, rowY, rowH))
}

function keysOf (px: Px, cells: IconCell[]): RuneKey[] {
  const keys: RuneKey[] = []
  for (let index = 0; index < cells.length; index++) {
    const cell = cells[index]
    if (cell.rect.width < MIN_CELL_PX || cell.rect.height < MIN_CELL_PX) continue
    if (cell.ambiguous || !cell.gilded) continue
    // Anchored on the cell's own plate: a lattice box drifts a pixel between
    // rows, which moved the hash past the match threshold.
    const box = findPlateBounds(px, cell.rect) ?? inset(cell.glyph, GLYPH_INSET_RATIO)
    const hash = computeDHash(normalizeTo(px, box, 32))
    const hue = dominantGlyphHueBucket(normalizeTo(px, box, SPRITE_SIZE), SPRITE_SIZE)
    keys.push({ cellIndex: index, cellCount: cells.length, rect: cell.rect, hash: hash.toString(16).padStart(16, '0'), hue })
  }
  return keys
}

// The dark plate inside a gilded cell's gold frame, scanned from the outside
// in (a yellow glyph would stop a centre-out scan), or null.
function findPlateBounds (px: Px, cell: Rect): Rect | null {
  if (cell.width < MIN_CELL_PX || cell.height < MIN_CELL_PX) return null
  const bandW = Math.max(1, round(cell.width * PLATE_SAMPLE_BAND_RATIO))
  const bandH = Math.max(1, round(cell.height * PLATE_SAMPLE_BAND_RATIO))
  const bandX0 = cell.x + idiv(cell.width - bandW, 2)
  const bandY0 = cell.y + idiv(cell.height - bandH, 2)
  const needV = Math.max(1, round(bandH * PLATE_GOLD_COVERAGE))
  const needH = Math.max(1, round(bandW * PLATE_GOLD_COVERAGE))
  const goldColumn = (x: number) => x >= 0 && x < px.w &&
    goldColumnCount(px, x, Math.max(0, bandY0), Math.min(px.h - 1, bandY0 + bandH - 1)) >= needV
  const goldRow = (y: number) => y >= 0 && y < px.h && goldCount(px, bandX0, bandX0 + bandW - 1, y) >= needH

  const reachX = Math.max(2, round(cell.width * PLATE_FRAME_REACH_RATIO))
  const reachY = Math.max(2, round(cell.height * PLATE_FRAME_REACH_RATIO))
  const outX = Math.max(1, round(cell.width * PLATE_OUTER_REACH_RATIO))
  const outY = Math.max(1, round(cell.height * PLATE_OUTER_REACH_RATIO))

  const left = plateEdge(cell.x, +1, reachX, outX, goldColumn)
  const right = plateEdge(cell.x + cell.width - 1, -1, reachX, outX, goldColumn)
  if (left === null || right === null) return null
  const plateW = right - left + 1
  if (plateW < 2) return null
  const wRatio = plateW / cell.width
  if (wRatio < PLATE_MIN_SIZE_RATIO || wRatio > PLATE_MAX_SIZE_RATIO) return null

  // The band clips the top frame on some rows; the plate is square, so a
  // missing edge comes from the width.
  const top = plateEdge(cell.y, +1, reachY, outY, goldRow)
  const bottom = plateEdge(cell.y + cell.height - 1, -1, reachY, outY, goldRow)
  if (top === null && bottom === null) return null

  let plateTop: number
  let plateH: number
  if (top !== null && bottom !== null) {
    plateH = bottom - top + 1
    plateTop = top
    const hRatio = plateH / cell.height
    const aspect = plateW / plateH
    if (hRatio < PLATE_MIN_SIZE_RATIO || hRatio > PLATE_MAX_SIZE_RATIO ||
      aspect > PLATE_MAX_ASPECT_SKEW || aspect < 1 / PLATE_MAX_ASPECT_SKEW) {
      plateH = plateW
      plateTop = bottom - plateW + 1
    }
  } else if (bottom !== null) {
    plateH = plateW
    plateTop = bottom - plateW + 1
  } else {
    plateH = plateW
    plateTop = top!
  }

  // Square on the plate's centre; the downscale stretches whatever it gets.
  const side = Math.min(plateW, plateH)
  const cx = left + idiv(plateW, 2)
  const cy = plateTop + idiv(plateH, 2)
  const plate = { x: cx - idiv(side, 2), y: cy - idiv(side, 2), width: side, height: side }
  const r = inset(plate, PLATE_INSET_RATIO)
  return r.width < 2 || r.height < 2 ? null : r
}

// Finds the frame on one side (inward first, then just outside), crosses it,
// and returns the first line past it.
function plateEdge (start: number, step: number, reach: number, outReach: number, isGoldLine: (p: number) => boolean): number | null {
  const frame = seekGold(start, step, reach, isGoldLine) ?? seekGold(start - step, -step, outReach, isGoldLine)
  if (frame === null) return null
  let pos = frame
  let lastGold = pos
  let misses = 0
  for (let i = 0; i < reach + outReach; i++) {
    pos += step
    if (isGoldLine(pos)) {
      lastGold = pos
      misses = 0
    } else if (++misses >= GOLD_GAP_TOLERANCE) {
      return lastGold + step
    }
  }
  return null // gold all the way: not a frame
}

function seekGold (start: number, step: number, reach: number, isGoldLine: (p: number) => boolean): number | null {
  for (let i = 0; i <= reach; i++) {
    const pos = start + step * i
    if (isGoldLine(pos)) return pos
  }
  return null
}

function inset (r: Rect, ratio: number): Rect {
  const dx = round(r.width * ratio)
  const dy = round(r.height * ratio)
  return { x: r.x + dx, y: r.y + dy, width: Math.max(1, r.width - 2 * dx), height: Math.max(1, r.height - 2 * dy) }
}

// Box-filter downscale of a region to a dst x dst RGB sprite (r, g, b order).
function normalizeTo (px: Px, cell: Rect, dst: number): Uint8Array {
  const srcX = Math.max(0, cell.x)
  const srcY = Math.max(0, cell.y)
  const srcW = Math.min(px.w - srcX, cell.width)
  const srcH = cell.height
  const d = px.data
  const out = new Uint8Array(dst * dst * 3)
  for (let dy = 0; dy < dst; dy++) {
    const sy0 = srcY + idiv(dy * srcH, dst)
    const sy1 = Math.max(sy0 + 1, srcY + idiv((dy + 1) * srcH, dst))
    for (let dx = 0; dx < dst; dx++) {
      const sx0 = srcX + idiv(dx * srcW, dst)
      const sx1 = Math.max(sx0 + 1, srcX + idiv((dx + 1) * srcW, dst))
      let r = 0
      let g = 0
      let b = 0
      let n = 0
      for (let sy = sy0; sy < sy1; sy++) {
        if (sy < 0 || sy >= px.h) continue
        for (let sx = sx0; sx < sx1; sx++) {
          if (sx < 0 || sx >= px.w) continue
          const i = (sy * px.w + sx) * 4
          b += d[i]
          g += d[i + 1]
          r += d[i + 2]
          n++
        }
      }
      const o = (dy * dst + dx) * 3
      if (n > 0) {
        out[o] = trunc(r / n)
        out[o + 1] = trunc(g / n)
        out[o + 2] = trunc(b / n)
      }
    }
  }
  return out
}

// 8x8 difference hash of a 32x32 RGB sprite: bit (y * 8 + x) set when the
// grey pixel is darker than its right neighbour, as RuneTracker's ulong.
function computeDHash (sprite: Uint8Array): bigint {
  const src = 32
  const dw = 9
  const dh = 8
  const gray = new Uint8Array(dw * dh)
  for (let dy = 0; dy < dh; dy++) {
    const sy0 = idiv(dy * src, dh)
    const sy1 = Math.max(sy0 + 1, idiv((dy + 1) * src, dh))
    for (let dx = 0; dx < dw; dx++) {
      const sx0 = idiv(dx * src, dw)
      const sx1 = Math.max(sx0 + 1, idiv((dx + 1) * src, dw))
      let sum = 0
      let n = 0
      for (let sy = sy0; sy < sy1; sy++) {
        for (let sx = sx0; sx < sx1; sx++) {
          const i = (sy * src + sx) * 3
          sum += (77 * sprite[i] + 150 * sprite[i + 1] + 29 * sprite[i + 2]) >> 8
          n++
        }
      }
      gray[dy * dw + dx] = n > 0 ? trunc(sum / n) : 0
    }
  }
  let hash = 0n
  let bit = 0n
  for (let y = 0; y < dh; y++) {
    for (let x = 0; x < dw - 1; x++) {
      if (gray[y * dw + x] < gray[y * dw + x + 1]) hash |= 1n << bit
      bit++
    }
  }
  return hash
}

// Tier colour of the glyph: the dominant 30-degree bucket among bright,
// saturated pixels (brown ink is excluded, or every rune reads gold).
function dominantGlyphHueBucket (sprite: Uint8Array, dim: number) {
  const counts = new Array<number>(12).fill(0)
  const margin = trunc(dim * 0.05)
  for (let y = margin; y < dim - margin; y++) {
    for (let x = margin; x < dim - margin; x++) {
      const i = (y * dim + x) * 3
      const [h, s, v] = hsv(sprite[i], sprite[i + 1], sprite[i + 2])
      if (s < COLOUR_SATURATION_MIN || v < COLOUR_VALUE_MIN) continue
      counts[trunc(h / 30) % 12]++
    }
  }
  let best = -1
  let bestCount = 0
  for (let i = 0; i < 12; i++) {
    if (counts[i] > bestCount) {
      bestCount = counts[i]
      best = i
    }
  }
  return bestCount >= round(dim * dim * MIN_COLOURED_PIXEL_RATIO) ? best : NO_COLOUR_BUCKET
}

// ---- Text rows ----

// OcrOptions defaults the chain reads.
const BINARIZATION_THRESHOLD = 145
const TEXT_TARGET = [50, 42, 34]
const TEXT_TOLERANCE = 47
const TEXT_MAX_LUMINANCE = 145
const TEXT_MAX_CHANNEL_SPREAD = 29
const PANEL_LEFT_FRACTION = 0.30

interface TextScan {
  rows: Array<{ y: number, height: number }>
  // Binarized panel (0 = text), and the column range the rows were found in.
  bin: Uint8Array
  scanX: number
  scanRight: number
}

export function detectTextRows (img: BgraImage): Array<{ y: number, height: number }> {
  return scanText(img).rows
}

function scanText (img: BgraImage): TextScan {
  const w = img.width
  const h = img.height
  const bin = preprocessForOcr(img, keepBlackAndNeighbors(img))
  let crop = findContentBounds(bin, w, h)
  const textColX = trunc(w * PANEL_LEFT_FRACTION)
  if (crop) {
    const newX = Math.max(crop.x, textColX)
    crop = { x: newX, y: crop.y, width: Math.max(1, crop.x + crop.width - newX), height: crop.height }
  }
  const region = crop ?? { x: 0, y: 0, width: w, height: h }
  return { rows: detectRowPositions(bin, w, region), bin, scanX: region.x, scanRight: region.x + region.width }
}

// The 13x13 neighbourhood around every near-black pixel (the text), a byte
// per pixel: 1 kept. The rest counts as white.
function keepBlackAndNeighbors (img: BgraImage): Uint8Array {
  const w = img.width
  const h = img.height
  const d = img.data
  // Rows still kept for each column, counting down from the last black there.
  const left = new Uint8Array(w)
  const near = new Uint8Array(w * h)
  // 1440p+ renders more detail: stricter, so rune art doesn't pass as text.
  const t = w >= 600 ? 13 : 15
  // Along each row first: 6 pixels either side of a black one.
  for (let y = 0; y < h; y++) {
    let until = 0
    for (let x = 0; x < w; x++) {
      const i = (y * w + x) * 4
      if (d[i] > t || d[i + 1] > t || d[i + 2] > t) continue
      const to = Math.min(w, x + 7)
      near.fill(1, y * w + Math.max(until, x - 6), y * w + to)
      until = to
    }
  }
  // Then 6 rows up and down.
  const keep = new Uint8Array(w * h)
  for (let y = -6; y < h; y++) {
    const ahead = (y + 6) * w
    for (let x = 0; x < w; x++) {
      if (y + 6 < h && near[ahead + x] === 1) left[x] = 13
      if (left[x] === 0) continue
      left[x]--
      if (y >= 0) keep[y * w + x] = 1
    }
  }
  // RuneTracker's own overlay bracket (bright yellow); kept for parity.
  for (let p = 0; p < w * h; p++) if (d[p * 4 + 2] > 200 && d[p * 4 + 1] > 200 && d[p * 4] < 100) keep[p] = 0
  return keep
}

// Adaptive-mean binarization keeping only text-coloured dark pixels. One byte
// per pixel out: 0 text, 255 not (or grey levels when nearly all went black).
function preprocessForOcr (img: BgraImage, keep: Uint8Array): Uint8Array {
  const w = img.width
  const h = img.height
  const d = img.data
  const gray = new Uint8Array(w * h)
  for (let p = 0; p < w * h; p++) gray[p] = keep[p] === 0 ? 255 : (77 * d[p * 4 + 2] + 150 * d[p * 4 + 1] + 29 * d[p * 4]) >> 8

  const radius = Math.min(10, Math.max(4, idiv(Math.min(w, h), 40)))
  const bias = Math.min(20, Math.max(6, idiv(BINARIZATION_THRESHOLD - 100, 6)))
  const iw = w + 1
  const integral = new Int32Array(iw * (h + 1))
  for (let y = 1; y <= h; y++) {
    let rowSum = 0
    for (let x = 1; x <= w; x++) {
      rowSum += gray[(y - 1) * w + x - 1]
      integral[y * iw + x] = integral[(y - 1) * iw + x] + rowSum
    }
  }

  const bin = new Uint8Array(w * h).fill(255)
  for (let y = 0; y < h; y++) {
    const y0 = Math.max(0, y - radius)
    const y1 = Math.min(h - 1, y + radius)
    for (let x = 0; x < w; x++) {
      const p = y * w + x
      // White is never darker than what's around it.
      if (keep[p] === 0) continue
      const x0 = Math.max(0, x - radius)
      const x1 = Math.min(w - 1, x + radius)
      const area = (x1 - x0 + 1) * (y1 - y0 + 1)
      const sum = integral[(y1 + 1) * iw + x1 + 1] - integral[(y1 + 1) * iw + x0] - integral[y0 * iw + x1 + 1] + integral[y0 * iw + x0]
      if (gray[p] + bias < idiv(sum, area) && isLikelyTextColor(d[p * 4 + 2], d[p * 4 + 1], d[p * 4])) bin[p] = 0
    }
  }

  // A lone black pixel is noise.
  const src = bin.slice()
  for (let y = 1; y < h - 1; y++) {
    for (let x = 1; x < w - 1; x++) {
      const p = y * w + x
      if (src[p] !== 0) continue
      let black = 0
      for (let dy = -1; dy <= 1; dy++) {
        for (let dx = -1; dx <= 1; dx++) if (src[p + dy * w + dx] === 0) black++
      }
      if (black === 1) bin[p] = 255
    }
  }

  let blacks = 0
  for (let p = 0; p < bin.length; p++) if (bin[p] === 0) blacks++
  const ratio = w * h === 0 ? 1 : blacks / (w * h)
  return ratio > 0.97 ? gray : bin
}

function isLikelyTextColor (r: number, g: number, b: number) {
  const max = Math.max(r, g, b)
  const min = Math.min(r, g, b)
  const lum = idiv(299 * r + 587 * g + 114 * b, 1000)
  if (lum > TEXT_MAX_LUMINANCE) return false
  const dr = r - TEXT_TARGET[0]
  const dg = g - TEXT_TARGET[1]
  const db = b - TEXT_TARGET[2]
  if (dr * dr + dg * dg + db * db <= TEXT_TOLERANCE * TEXT_TOLERANCE) return true
  return max - min <= TEXT_MAX_CHANNEL_SPREAD
}

function findContentBounds (bin: Uint8Array, w: number, h: number): Rect | null {
  let minX = w
  let minY = h
  let maxX = 0
  let maxY = 0
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      if (bin[y * w + x] >= 128) continue
      if (x < minX) minX = x
      if (y < minY) minY = y
      if (x > maxX) maxX = x
      if (y > maxY) maxY = y
    }
  }
  if (minX > maxX) return null
  minX = Math.max(0, minX - 4)
  minY = Math.max(0, minY - 4)
  maxX = Math.min(w - 1, maxX + 4)
  maxY = Math.min(h - 1, maxY + 4)
  const cw = maxX - minX + 1
  const ch = maxY - minY + 1
  // Only worth it when it saves a fifth of the area.
  if (cw * ch >= w * h * 0.8) return null
  return { x: minX, y: minY, width: cw, height: ch }
}

// Horizontal bands of dark pixels, merged when under 10px apart and padded
// 4px for ascenders and descenders.
function detectRowPositions (bin: Uint8Array, w: number, region: Rect): Array<{ y: number, height: number }> {
  const { x: scanX, y: scanY, width: scanW, height: scanH } = region
  const widthThreshold = Math.max(2, trunc(scanW * 0.03))
  const counts = new Int32Array(scanH)
  for (let y = 0; y < scanH; y++) {
    let c = 0
    const row = (scanY + y) * w + scanX
    for (let x = 0; x < scanW; x++) if (bin[row + x] < 128) c++
    counts[y] = c >= widthThreshold ? c : 0
  }

  const regions: Array<[number, number]> = []
  let inRow = false
  let start = 0
  for (let y = 0; y < scanH; y++) {
    if (counts[y] >= 2) {
      if (!inRow) {
        start = y
        inRow = true
      }
    } else {
      if (inRow && y - start >= 4) regions.push([start, y - 1])
      inRow = false
    }
  }
  if (inRow && scanH - start >= 4) regions.push([start, scanH - 1])
  if (regions.length === 0) return []

  const merged: Array<[number, number]> = [regions[0]]
  for (let r = 1; r < regions.length; r++) {
    const last = merged[merged.length - 1]
    if (regions[r][0] - last[1] <= 10) last[1] = regions[r][1]
    else merged.push([regions[r][0], regions[r][1]])
  }

  return merged.map(([s, e]) => {
    const a = Math.max(0, s - 4)
    const b = Math.min(scanH - 1, e + 4)
    return { y: scanY + a, height: b - a + 1 }
  })
}

// ---- Whole panel ----

export function readCombinationRows (img: BgraImage): CombinationRow[] {
  const px = pixels(img)
  const scan = scanText(img)
  const rows = scan.rows
  return rows.map((row, i) => {
    const searchTop = i === 0 ? 0 : rows[i - 1].y + rows[i - 1].height
    const searchBottom = i === rows.length - 1 ? img.height : rows[i + 1].y
    const cells = cellsOf(px, searchTop, searchBottom, row.y, row.height)
    return { text: textBox(scan, img.width, row, cells), cells, keys: keysOf(px, cells) }
  })
}

// The text line's ink extent. Narrow rows have the icons on the same line, so
// the box starts right of the last cell; wide rows have the text below them.
function textBox (scan: TextScan, w: number, row: { y: number, height: number }, cells: IconCell[]): Rect {
  let from = scan.scanX
  const last = cells[cells.length - 1]
  if (last && last.rect.y < row.y + row.height && last.rect.y + last.rect.height > row.y) {
    from = Math.max(from, last.rect.x + last.rect.width)
  }
  const to = scan.scanRight
  let minX = -1
  let maxX = -1
  for (let x = from; x < to; x++) {
    for (let y = row.y; y < row.y + row.height; y++) {
      if (scan.bin[y * w + x] < 128) {
        if (minX < 0) minX = x
        maxX = x
        break
      }
    }
  }
  if (minX < 0) return { x: from, y: row.y, width: Math.max(1, to - from), height: row.height }
  const x0 = Math.max(from, minX - 4)
  const x1 = Math.min(to - 1, maxX + 4)
  return { x: x0, y: row.y, width: x1 - x0 + 1, height: row.height }
}
