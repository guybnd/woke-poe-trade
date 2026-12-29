// Reads the pictures `press`, `guard` and the check take: 8 bits a colour, with or without alpha.
import fs from 'node:fs'
import zlib from 'node:zlib'

export class Picture {
  constructor (w, h, data) { this.w = w; this.h = h; this.data = data }
  static read (file) {
    const b = fs.readFileSync(file)
    if (b.toString('latin1', 1, 4) !== 'PNG') throw new Error(`${file} is no PNG`)
    let w = 0, h = 0, each = 0
    const parts = []
    for (let at = 8; at < b.length;) {
      const n = b.readUInt32BE(at), kind = b.toString('latin1', at + 4, at + 8), body = b.subarray(at + 8, at + 8 + n)
      if (kind === 'IHDR') {
        [w, h] = [body.readUInt32BE(0), body.readUInt32BE(4)]
        each = { 2: 3, 6: 4 }[body[9]]
        if (body[8] !== 8 || !each || body[12]) throw new Error(`${file}: a kind of PNG this doesn't read`)
      } else if (kind === 'IDAT') parts.push(body)
      at += 12 + n
    }
    const raw = zlib.inflateSync(Buffer.concat(parts)), wide = w * each, out = Buffer.alloc(wide * h)
    for (let y = 0; y < h; y++) {
      const how = raw[y * (wide + 1)], from = y * (wide + 1) + 1, to = y * wide
      for (let i = 0; i < wide; i++) {
        const a = i >= each ? out[to + i - each] : 0, up = y ? out[to + i - wide] : 0, c = y && i >= each ? out[to + i - wide - each] : 0
        let add = 0
        if (how === 1) add = a; else if (how === 2) add = up; else if (how === 3) add = (a + up) >> 1
        else if (how === 4) { const p = a + up - c, [pa, pb, pc] = [Math.abs(p - a), Math.abs(p - up), Math.abs(p - c)]; add = pa <= pb && pa <= pc ? a : pb <= pc ? up : c }
        out[to + i] = raw[from + i] + add
      }
    }
    const p = new Picture(w, h, out)
    p.each = each
    return p
  }
  /** The same picture smaller: each new pixel is the mean of what lies under it. */
  shrunk (w, h) {
    const { each } = this, out = Buffer.alloc(w * h * each), kx = this.w / w, ky = this.h / h
    // For each new pixel, the old ones under it and how much of each.
    const under = (n, k, most) => Array.from({ length: n }, (_, i) => { const l = []; for (let j = Math.floor(i * k); j < Math.min(most, Math.ceil((i + 1) * k - 1e-9)); j++) l.push([j, Math.min(j + 1, (i + 1) * k) - Math.max(j, i * k)]); return l })
    const xs = under(w, kx, this.w), ys = under(h, ky, this.h)
    for (let y = 0; y < h; y++) {
      for (let x = 0; x < w; x++) {
        for (let c = 0; c < each; c++) {
          let sum = 0
          for (const [j, much] of ys[y]) for (const [i, more] of xs[x]) sum += this.data[(j * this.w + i) * each + c] * much * more
          out[(y * w + x) * each + c] = Math.round(sum / (kx * ky))
        }
      }
    }
    const p = new Picture(w, h, out)
    p.each = each
    return p
  }
  write (file) {
    const wide = this.w * this.each, raw = Buffer.alloc((wide + 1) * this.h), head = Buffer.alloc(13)
    for (let y = 0; y < this.h; y++) this.data.copy(raw, y * (wide + 1) + 1, y * wide, (y + 1) * wide)
    head.writeUInt32BE(this.w, 0); head.writeUInt32BE(this.h, 4); head[8] = 8; head[9] = this.each === 4 ? 6 : 2
    const part = (kind, body) => { const b = Buffer.alloc(12 + body.length); b.writeUInt32BE(body.length, 0); b.write(kind, 4, 'latin1'); body.copy(b, 8); b.writeUInt32BE(zlib.crc32(b.subarray(4, 8 + body.length)), 8 + body.length); return b }
    fs.writeFileSync(file, Buffer.concat([Buffer.from('89504e470d0a1a0a', 'hex'), part('IHDR', head), part('IDAT', zlib.deflateSync(raw, { level: 1 })), part('IEND', Buffer.alloc(0))]))
  }
  /** How many of `rect`'s pixels ([x, y, w, h]) `is` says yes to, as a share, leaving out `but`. */
  share (rect, is, but = []) {
    const [l, t, r, b] = [Math.max(0, rect[0]), Math.max(0, rect[1]), Math.min(this.w, rect[0] + rect[2]), Math.min(this.h, rect[1] + rect[3])]
    let all = 0, yes = 0
    for (let y = t; y < b; y++) {
      for (let x = l; x < r; x++) {
        if (but.some(q => x >= q[0] && x < q[0] + q[2] && y >= q[1] && y < q[1] + q[3])) continue
        const i = (y * this.w + x) * this.each
        all++
        if (is(this.data[i], this.data[i + 1], this.data[i + 2], x, y)) yes++
      }
    }
    return { all, yes, share: all ? yes / all : 0 }
  }
  /** The share of `rect` that isn't as in another picture. */
  changed (other, rect, but = []) {
    return this.share(rect, (r, g, b, x, y) => { const i = (y * other.w + x) * other.each, d = other.data; return Math.max(Math.abs(d[i] - r), Math.abs(d[i + 1] - g), Math.abs(d[i + 2] - b)) > 16 }, but)
  }
}
/** Two picture files that look the same: the graphics card draws a pixel a shade lighter now and then. */
export function alike (one, two) {
  try {
    if (fs.readFileSync(one).equals(fs.readFileSync(two))) return true
    const [a, b] = [Picture.read(one), Picture.read(two)]
    return a.w === b.w && a.h === b.h && a.each === b.each && a.data.every((v, i) => Math.abs(v - b.data[i]) < 4)
  } catch { return false }
}
export const cross = (a, b) => { const x = Math.max(a[0], b[0]), y = Math.max(a[1], b[1]); return [x, y, Math.max(0, Math.min(a[0] + a[2], b[0] + b[2]) - x), Math.max(0, Math.min(a[1] + a[3], b[1] + b[3]) - y)] }
export const grown = ([x, y, w, h], by) => [x - by, y - by, w + 2 * by, h + 2 * by]
