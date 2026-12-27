// Which pixels of a screenshot could be tooltip text, by colour, and scaling
// for line images. The sums are OpenCV's own (COLOR_BGR2HSV_FULL, inRange and
// INTER_LINEAR's resize, to the last bit), which the scans' colour ranges and
// the text model were tuned on.
import type { ImageData } from './utils'
import { hsvToU8 } from './utils'

// Magic-blue modifier text (#8888FF), with room for anti-aliasing.
const BLUE_MIN = hsvToU8(222, 25, 55)
const BLUE_MAX = hsvToU8(258, 72, 100)
// Light blue (#B8DAF1) implicit lines such as "Area contains a Blight
// Encounter"; read like mods.
const PALE_MIN = hsvToU8(195, 14, 60)
const PALE_MAX = hsvToU8(220, 40, 100)
// Red "Corrupted" (#D20000).
const RED_MIN = hsvToU8(0, 70, 45)
const RED_MAX = hsvToU8(10, 100, 100)
// Grey/white property text ("Item Quantity: ", "Map Tier: "), any hue.
const GREY_MIN = hsvToU8(0, 0, 42)
const GREY_MAX = hsvToU8(360, 14, 100)

export interface TextMasks {
  cols: number
  rows: number
  // One byte per pixel, 1 where the pixel could be text of that colour.
  blue: Uint8Array
  // How many of them are blue.
  blues: number
  grey: Uint8Array
  red: Uint8Array
  // How bright each pixel is.
  value: Uint8Array
}

function nearestEven (v: number): number {
  const f = Math.floor(v)
  const d = v - f
  return d > 0.5 || (d === 0.5 && f % 2 === 1) ? f + 1 : f
}

// Division tables, 12 bits after the point.
const SAT = new Int32Array(256)
const HUE = new Int32Array(256)
for (let i = 1; i < 256; i++) {
  SAT[i] = nearestEven((255 << 12) / i)
  HUE[i] = nearestEven((256 << 12) / (6 * i))
}

// The masks of the image's columns x0 up to x1. `pale`: light blue counts as
// blue too.
export function textMasks (img: ImageData, x0 = 0, x1 = img.width, pale = true): TextMasks {
  const cols = x1 - x0
  const rows = img.height
  const n = cols * rows
  const d = img.data
  const blue = new Uint8Array(n)
  const grey = new Uint8Array(n)
  const red = new Uint8Array(n)
  const value = new Uint8Array(n)
  let blues = 0
  for (let y = 0, p = 0; y < rows; y++) {
    for (let i = (y * img.width + x0) * 4, end = i + cols * 4; i < end; i += 4, p++) {
      const b = d[i]
      const g = d[i + 1]
      const r = d[i + 2]
      const v = b > g ? (b > r ? b : r) : (g > r ? g : r)
      value[p] = v
      // No text is darker than grey text's darkest.
      if (v < GREY_MIN[2]) continue
      const diff = v - (b < g ? (b < r ? b : r) : (g < r ? g : r))
      const s = (diff * SAT[v] + 2048) >> 12
      if (s <= GREY_MAX[1]) grey[p] = 1
      if (s < PALE_MIN[1] || v < RED_MIN[2]) continue
      let h = v === r ? g - b : v === g ? b - r + 2 * diff : r - g + 4 * diff
      h = (h * HUE[diff] + 2048) >> 12
      if (h < 0) h += 256
      if (h >= BLUE_MIN[0] && h <= BLUE_MAX[0]) {
        if (s >= BLUE_MIN[1] && s <= BLUE_MAX[1] && v >= BLUE_MIN[2]) { blue[p] = 1; blues++ }
      } else if (h >= PALE_MIN[0] && h <= PALE_MAX[0]) {
        if (pale && s <= PALE_MAX[1] && v >= PALE_MIN[2]) { blue[p] = 1; blues++ }
      } else if (h <= RED_MAX[0] && s >= RED_MIN[1]) red[p] = 1
    }
  }
  return { cols, rows, blue, blues, grey, red, value }
}

// Which two pixels each new one lies between, and their weights out of 2048.
function between (from: number, to: number) {
  const scale = 1 / (to / from)
  const first = new Int32Array(to)
  const a = new Int32Array(to)
  const b = new Int32Array(to)
  for (let i = 0; i < to; i++) {
    const at = Math.fround((i + 0.5) * scale - 0.5)
    first[i] = Math.floor(at)
    const f = Math.fround(at - first[i])
    a[i] = nearestEven(Math.fround(1 - f) * 2048)
    b[i] = nearestEven(f * 2048)
  }
  return { first, a, b }
}

// Scales a one-byte-per-pixel image.
export function resizeGrey (src: Uint8Array, w: number, h: number, W: number, H: number): Uint8Array {
  if (w === W && h === H) return src.slice()
  const x = between(w, W)
  const y = between(h, H)
  const wide = new Int32Array(W * h)
  for (let X = 0; X < W; X++) {
    // Past an edge: the edge pixel alone.
    const edge = x.first[X] < 0 || x.first[X] >= w - 1
    const from = Math.max(0, Math.min(w - 1, x.first[X]))
    const to = edge ? from : from + 1
    const a = edge ? 2048 : x.a[X]
    const b = edge ? 0 : x.b[X]
    for (let row = 0; row < h; row++) wide[row * W + X] = src[row * w + from] * a + src[row * w + to] * b
  }
  const out = new Uint8Array(W * H)
  for (let Y = 0; Y < H; Y++) {
    const top = Math.max(0, Math.min(h - 1, y.first[Y])) * W
    const bottom = Math.max(0, Math.min(h - 1, y.first[Y] + 1)) * W
    const a = y.a[Y]
    const b = y.b[Y]
    for (let X = 0; X < W; X++) out[Y * W + X] = (((a * (wide[top + X] >> 4)) >> 16) + ((b * (wide[bottom + X] >> 4)) >> 16) + 2) >> 2
  }
  return out
}
