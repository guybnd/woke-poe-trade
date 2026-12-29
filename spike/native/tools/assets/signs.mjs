// Draws the map search's two own signs (its numbers' other pictures, num-*.png, are game items) into renderer/public/images/maps/sign-*.png:
// `node tools/assets/signs.mjs`, or with a file name one sheet of all, to look at.
// Drawn on a grid of 16, saved at 32, so a screen at 100% or 200% shows each line whole.
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'
import { fileURLToPath } from 'node:url'

const MARK = 'M4 1.8H12V14.2L8 10.8 4 14.2Z'
/** `tint`: filled faintly, `full`: filled, `line`: drawn. A circle is [x, y, radius]. */
const SIGNS = {
  effect: { line: ['M2.8 8.2L8 3 13.2 8.2', 'M2.8 13.2L8 8 13.2 13.2'], thick: 1.8 },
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
