// Draws the map search's own signs into renderer/public/images/maps/sign-*.png:
// `node tools/assets/signs.mjs`, or with a file name one sheet of all, to look at.
// Drawn on a grid of 16, saved at 32, so a screen at 100% or 200% shows each line whole.
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'
import { fileURLToPath } from 'node:url'

const GEM = 'M5 2.5H11L14.5 6.5 8 14 1.5 6.5Z'
const STONE = 'M5 1.5H11L14 5V11L11 14.5H5L2 11V5Z'
const HEART = 'M8 14C2.5 10.2 1.4 7.6 1.4 5.6 1.4 1.8 6.4 1.2 8 4.6 9.6 1.2 14.6 1.8 14.6 5.6 14.6 7.6 13.5 10.2 8 14Z'
const SKULL = 'M4 7.4C4 4.8 5.6 3.8 8 3.8 10.4 3.8 12 4.8 12 7.4V10L10.4 11.4V14.2H5.6V11.4L4 10Z'
const BACK = 'M3.8 14C3.8 8.4 12.2 8.4 12.2 14Z'
const FOLDED = 'M1.6 4L6 2.2 10 4 14.4 2.2V12L10 13.8 6 12 1.6 13.8Z'
const CARD = 'M6.4 4.6H13.6V14.4H6.4Z'
const MARK = 'M4 1.8H12V14.2L8 10.8 4 14.2Z'
const TOP = 'M8 1.8L14.4 5.2 8 8.6 1.6 5.2Z'
/** `tint`: filled faintly, `full`: filled, `line`: drawn. A circle is [x, y, radius]. */
const SIGNS = {
  rarity: { tint: [GEM], line: [GEM, 'M1.5 6.5H14.5', 'M5.4 6.5L8 14 10.6 6.5'] },
  pack: { tint: [BACK, [8, 5, 2.3]], line: [BACK, [8, 5, 2.3], 'M1 12.4C1 10.8 1.6 9.9 2.8 9.6', 'M15 12.4C15 10.8 14.4 9.9 13.2 9.6'], full: [[2.9, 6.9, 1.4], [13.1, 6.9, 1.4]] },
  waystones: { tint: [STONE], line: [STONE, 'M8 4.4V11.6', 'M5.6 6.8L8 4.4 10.4 6.8', 'M6 9.6H10'] },
  monsters: { tint: [SKULL], line: [SKULL, 'M4.3 6C1.8 5.6 1 3.8 1.4 1.4 2.4 3 3.8 3.8 5.6 4', 'M11.7 6C14.2 5.6 15 3.8 14.6 1.4 13.6 3 12.2 3.8 10.4 4', 'M8 12.2V14'], full: [[6.3, 8.1, 1.05], [9.7, 8.1, 1.05]] },
  effect: { line: ['M2.8 8.2L8 3 13.2 8.2', 'M2.8 13.2L8 8 13.2 13.2'], thick: 1.8 },
  revives: { tint: [HEART], line: [HEART, 'M8 6.6V10.6', 'M6 8.6H10'] },
  drops: { line: ['M8 1.4V9.2', 'M4.6 6.2L8 9.6 11.4 6.2', 'M1.8 9.6V14H14.2V9.6'], thick: 1.6 },
  quant: { tint: [TOP], line: [TOP, 'M1.6 8.4L8 11.8 14.4 8.4', 'M1.6 11.4L8 14.8 14.4 11.4'] },
  currency: { tint: [[6.2, 6.2, 4.6]], line: [[6.2, 6.2, 4.6], 'M12.2 6C15 7.4 15.4 11 13.4 13 11.4 15 8 14.8 6.6 12.4'], full: ['M6.2 3.8L8.2 6.2 6.2 8.6 4.2 6.2Z'] },
  maps: { tint: [FOLDED], line: [FOLDED, 'M6 2.2V12', 'M10 4V13.8'] },
  cards: { tint: [CARD], line: [CARD, 'M4.6 12.4L1.8 3.4 8.8 1.4 9.4 3'], full: ['M10 7.2L11.8 9.5 10 11.8 8.2 9.5Z'] },
  threads: { line: ['M3 2.2H13', 'M3 13.8H13', 'M5 2.2V13.8', 'M11 2.2V13.8', 'M5 6.4L11 4.8', 'M5 9.1L11 7.5', 'M5 11.8L11 10.2'], thick: 1.2 },
  saved: { tint: [MARK], line: [MARK] },
}

/** A path's lines, as lists of points. Capitals only: M L H V C Z. */
function lines (d) {
  if (Array.isArray(d)) { const [x, y, r] = d; return [Array.from({ length: 49 }, (_, i) => [x + r * Math.cos(i * Math.PI / 24), y + r * Math.sin(i * Math.PI / 24)])] }
  const out = []
  let now = [0, 0]
  for (const [, letter, rest] of d.matchAll(/([MLHVCZ])([^MLHVCZ]*)/g)) {
    const n = rest.match(/-?[\d.]+/g)?.map(Number) ?? [], to = p => { out.at(-1).push(p); now = p }
    if (letter === 'Z') to(out.at(-1)[0])
    if (letter === 'H') n.forEach(x => to([x, now[1]]))
    if (letter === 'V') n.forEach(y => to([now[0], y]))
    if (letter === 'M') { now = n.slice(0, 2); out.push([now]); n.splice(0, 2) }
    if ('ML'.includes(letter)) for (let i = 0; i < n.length; i += 2) to([n[i], n[i + 1]])
    if (letter === 'C') {
      for (let i = 0; i < n.length; i += 6) {
        const p = [now, [n[i], n[i + 1]], [n[i + 2], n[i + 3]], [n[i + 4], n[i + 5]]]
        for (let k = 1; k <= 24; k++) { const t = k / 24, u = 1 - t, w = [u * u * u, 3 * u * u * t, 3 * u * t * t, t * t * t]; to([0, 1].map(a => p.reduce((s, q, j) => s + q[a] * w[j], 0))) }
      }
    }
  }
  return out
}
const away = ([x, y], [a, b], [c, d]) => { const t = Math.max(0, Math.min(1, ((x - a) * (c - a) + (y - b) * (d - b)) / ((c - a) ** 2 + (d - b) ** 2 || 1))); return Math.hypot(x - a - t * (c - a), y - b - t * (d - b)) }
const inside = ([x, y], all) => all.reduce((on, p) => { for (let i = 1; i < p.length; i++) { const [a, b] = p[i - 1], [c, d] = p[i]; if (b > y !== d > y && x < (c - a) * (y - b) / (d - b) + a) on = !on } return on }, false)

/** size * size RGBA of a sign: gold, lighter at the top. */
function draw ({ tint = [], full = [], line = [], thick = 1.4 }, size) {
  const part = all => all.map(lines), t = part(tint), f = part(full), l = part(line).flat(), out = Buffer.alloc(size * size * 4), N = 6
  for (let py = 0; py < size; py++) {
    for (let px = 0; px < size; px++) {
      let sum = 0
      for (let i = 0; i < N * N; i++) {
        const at = [(px + (i % N + 0.5) / N) * 16 / size, (py + (Math.floor(i / N) + 0.5) / N) * 16 / size]
        if (f.some(s => inside(at, s)) || l.some(p => p.some((q, k) => k > 0 && away(at, p[k - 1], q) <= thick / 2))) sum += 1
        else if (t.some(s => inside(at, s))) sum += 0.2
      }
      const k = py / size
      out.set([[0xf6, 0xc4], [0xdc, 0x96], [0x96, 0x48]].map(([a, b]) => Math.round(a + (b - a) * k)).concat(Math.round(255 * sum / N / N)), (py * size + px) * 4)
    }
  }
  return out
}
function png (w, h, rgba) {
  const table = Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n >>> 0 })
  const crc = b => { let c = ~0; for (const x of b) c = table[(c ^ x) & 255] ^ (c >>> 8); return ~c >>> 0 }
  const chunk = (name, data) => { const b = Buffer.concat([Buffer.from(name), data]), len = Buffer.alloc(4), sum = Buffer.alloc(4); len.writeUInt32BE(data.length); sum.writeUInt32BE(crc(b)); return Buffer.concat([len, b, sum]) }
  const head = Buffer.alloc(13); head.writeUInt32BE(w); head.writeUInt32BE(h, 4); head.set([8, 6], 8)
  const rows = Buffer.concat(Array.from({ length: h }, (_, y) => Buffer.concat([Buffer.from([0]), rgba.subarray(y * w * 4, (y + 1) * w * 4)])))
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', zlib.deflateSync(rows, { level: 9 })), chunk('IEND', Buffer.alloc(0))])
}

const all = Object.entries(SIGNS)
if (process.argv[2]) {
  // Every sign at 16, 24 and 96 on the box's own dark ground.
  const w = all.length * 104, h = 160, sheet = Buffer.alloc(w * h * 4)
  for (let i = 0; i < w * h; i++) sheet.set([0x1a, 0x17, 0x13, 255], i * 4)
  all.forEach(([, s], n) => { for (const [size, x, y] of [[96, 4, 4], [24, 4, 112], [16, 44, 116]]) { const d = draw(s, size); for (let i = 0; i < size * size; i++) { const at = ((y + Math.floor(i / size)) * w + n * 104 + x + i % size) * 4, a = d[i * 4 + 3] / 255; for (let c = 0; c < 3; c++) sheet[at + c] = Math.round(d[i * 4 + c] * a + sheet[at + c] * (1 - a)) } } })
  fs.writeFileSync(process.argv[2], png(w, h, sheet))
} else {
  const to = path.join(path.dirname(fileURLToPath(import.meta.url)), '../../../../renderer/public/images/maps')
  for (const [name, s] of all) fs.writeFileSync(path.join(to, `sign-${name}.png`), png(32, 32, draw(s, 32)))
  console.log(`${all.length} signs`)
}
