// Art from the game's own files for PoE 2 items the trade site and poe.ninja
// have none for yet ("%NOT_FOUND%" in items.ndjson: bases, gems and uniques
// new in a patch that nobody has listed). GGG's CDN urls hold a hash only GGG
// makes, so those items can't point at web.poecdn.com: their picture is read
// from the game's bundles (ItemVisualIdentity's .dds), scaled to the trade
// site's 47 px a cell and shipped with the app in public/images/poe2-art.
//
// The line keeps icon "%NOT_FOUND%" and gets localArt ("/images/poe2-art/...png"):
// the app shows localArt when there's no icon (assets/data withArt), and an
// older app that downloads this data sees the same "%NOT_FOUND%" it handles
// today, never a picture it doesn't have. When a listing later gives an item
// its CDN url (build-poe2-item-art.mjs), its local picture is dropped here.
//
//   node scripts/build-poe2-game-art.mjs [--check] [--cdn]
//
// Reads the Steam install by default (GAME_DATA_SOURCE=steam semantics);
// --cdn reads GGG's patch servers instead. --check: report, write nothing.
// Uniques the game has no art of their own for (trade site placeholders)
// get none: the app shows their base's.
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'
import { fileURLToPath } from 'node:url'
// The game reader (scripts/game-data, own packages) loads only when the build runs, so tests can use the helpers.

const HERE = path.dirname(fileURLToPath(import.meta.url))
const ITEMS = path.join(HERE, '../public/data/poe2/en/items.ndjson')
const FILTER_NAMES = path.join(HERE, '../public/data/poe2/filter-names.json')
const ART_DIR = path.join(HERE, '../public/images/poe2-art')
export const ART_URL = '/images/poe2-art/'
export const CELL_PX = 47
const NOT_FOUND = '%NOT_FOUND%'

// ---- DDS ----

const DXGI_RGBA = new Set([28, 29]) // R8G8B8A8_UNORM(_SRGB)
const DXGI_BGRA = new Set([87, 91]) // B8G8R8A8_UNORM(_SRGB)

/** The first mip of an uncompressed 32-bit DDS, as RGBA. Throws on any other format. */
export function decodeDds (buf) {
  if (buf.toString('latin1', 0, 4) !== 'DDS ') throw new Error('not a DDS file')
  const height = buf.readUInt32LE(12)
  const width = buf.readUInt32LE(16)
  const pfFlags = buf.readUInt32LE(80)
  const fourcc = buf.toString('latin1', 84, 88)
  let offset = 128
  let order
  let opaque = false
  if (fourcc === 'DX10') {
    const dxgi = buf.readUInt32LE(128)
    offset = 148
    if (DXGI_RGBA.has(dxgi)) order = 'rgba'
    else if (DXGI_BGRA.has(dxgi)) order = 'bgra'
    else throw new Error(`DXGI format ${dxgi} not handled`)
  } else if ((pfFlags & 0x40) && buf.readUInt32LE(88) === 32) {
    // Legacy RGB(A) masks.
    const r = buf.readUInt32LE(92)
    order = r === 0xff ? 'rgba' : r === 0xff0000 ? 'bgra' : null
    if (!order) throw new Error(`pixel masks ${r.toString(16)} not handled`)
    // No alpha mask: the fourth byte is padding, not transparency.
    opaque = !(pfFlags & 0x1)
  } else {
    throw new Error(`format ${fourcc || pfFlags} not handled`)
  }
  const n = width * height * 4
  if (buf.length < offset + n) throw new Error('DDS shorter than its picture')
  const data = new Uint8Array(buf.subarray(offset, offset + n))
  if (order === 'bgra') for (let i = 0; i < n; i += 4) { const b = data[i]; data[i] = data[i + 2]; data[i + 2] = b }
  if (opaque) for (let i = 3; i < n; i += 4) data[i] = 255
  return { width, height, data }
}

/** Area-average scale (premultiplied alpha, so edges don't darken). */
export function resize (img, width, height) {
  const { width: sw, height: sh, data: src } = img
  const out = new Uint8Array(width * height * 4)
  const fx = sw / width
  const fy = sh / height
  for (let y = 0; y < height; y++) {
    const y0 = y * fy; const y1 = y0 + fy
    for (let x = 0; x < width; x++) {
      const x0 = x * fx; const x1 = x0 + fx
      let r = 0; let g = 0; let b = 0; let a = 0; let area = 0
      for (let sy = Math.floor(y0); sy < Math.min(sh, Math.ceil(y1)); sy++) {
        const wy = Math.min(y1, sy + 1) - Math.max(y0, sy)
        for (let sx = Math.floor(x0); sx < Math.min(sw, Math.ceil(x1)); sx++) {
          const w = wy * (Math.min(x1, sx + 1) - Math.max(x0, sx))
          const i = (sy * sw + sx) * 4
          const al = src[i + 3] * w
          r += src[i] * al; g += src[i + 1] * al; b += src[i + 2] * al; a += al; area += w
        }
      }
      const o = (y * width + x) * 4
      if (a > 0) { out[o] = Math.round(r / a); out[o + 1] = Math.round(g / a); out[o + 2] = Math.round(b / a) }
      out[o + 3] = Math.round(a / area)
    }
  }
  return { width, height, data: out }
}

/**
 * Scaled to fit inside width x height keeping its shape, centred on a clear
 * canvas: one picture can serve items of two sizes (Twisted Wand 1x3, Runic
 * Fork 2x3), and the game draws it unstretched in both.
 */
export function fit (img, width, height) {
  const k = Math.min(width / img.width, height / img.height)
  const w = Math.max(1, Math.min(width, Math.round(img.width * k)))
  const h = Math.max(1, Math.min(height, Math.round(img.height * k)))
  const small = resize(img, w, h)
  if (w === width && h === height) return small
  const out = new Uint8Array(width * height * 4)
  const x0 = (width - w) >> 1
  const y0 = (height - h) >> 1
  for (let y = 0; y < h; y++) out.set(small.data.subarray(y * w * 4, (y + 1) * w * 4), ((y0 + y) * width + x0) * 4)
  return { width, height, data: out }
}

// ---- PNG ----

const CRC = new Int32Array(256).map((_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c })
function crc32 (buf) { let c = -1; for (const b of buf) c = CRC[(c ^ b) & 0xff] ^ (c >>> 8); return (c ^ -1) >>> 0 }
function chunk (type, body) {
  const head = Buffer.alloc(8); head.writeUInt32BE(body.length, 0); head.write(type, 4, 'latin1')
  const crc = Buffer.alloc(4); crc.writeUInt32BE(crc32(Buffer.concat([head.subarray(4), body])), 0)
  return Buffer.concat([head, body, crc])
}
const paeth = (a, b, c) => { const p = a + b - c; const pa = Math.abs(p - a); const pb = Math.abs(p - b); const pc = Math.abs(p - c); return pa <= pb && pa <= pc ? a : pb <= pc ? b : c }

/** RGBA to PNG, each row with the filter that leaves the smallest sum. */
export function encodePng ({ width, height, data }) {
  const stride = width * 4
  const raw = Buffer.alloc((stride + 1) * height)
  const cand = Array.from({ length: 5 }, () => Buffer.alloc(stride))
  for (let y = 0; y < height; y++) {
    const row = data.subarray(y * stride, (y + 1) * stride)
    const up = y ? data.subarray((y - 1) * stride, y * stride) : new Uint8Array(stride)
    let best = 0; let bestSum = Infinity
    for (let f = 0; f < 5; f++) {
      const c = cand[f]; let sum = 0
      for (let i = 0; i < stride; i++) {
        const a = i >= 4 ? row[i - 4] : 0; const b = up[i]; const d = i >= 4 ? up[i - 4] : 0
        const v = (row[i] - (f === 0 ? 0 : f === 1 ? a : f === 2 ? b : f === 3 ? (a + b) >> 1 : paeth(a, b, d))) & 0xff
        c[i] = v; sum += v < 128 ? v : 256 - v
      }
      if (sum < bestSum) { bestSum = sum; best = f }
    }
    raw[y * (stride + 1)] = best
    cand[best].copy(raw, y * (stride + 1) + 1)
  }
  const ihdr = Buffer.alloc(13)
  ihdr.writeUInt32BE(width, 0); ihdr.writeUInt32BE(height, 4); ihdr[8] = 8; ihdr[9] = 6
  return Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chunk('IHDR', ihdr), chunk('IDAT', zlib.deflateSync(raw, { level: 9 })), chunk('IEND', Buffer.alloc(0))])
}

/** Whether two of our PNGs hold the same picture: another zlib packs the same one to other bytes. */
export function samePng (a, b) {
  const parts = (png) => {
    const idat = []
    let head = ''
    for (let i = 8; i < png.length;) {
      const n = png.readUInt32BE(i)
      const type = png.toString('latin1', i + 4, i + 8)
      if (type === 'IHDR') head = png.toString('hex', i + 8, i + 8 + n)
      if (type === 'IDAT') idat.push(png.subarray(i + 8, i + 8 + n))
      i += n + 12
    }
    return { head, raw: zlib.inflateSync(Buffer.concat(idat)) }
  }
  const x = parts(a); const y = parts(b)
  return x.head === y.head && x.raw.equals(y.raw)
}

// ---- the build ----

/**
 * Art/2DItems/Gems/Foo.dds -> /images/poe2-art/Gems/Foo.png; with a size
 * (a second item size for the same picture), Foo.1x3.png. Only [\w/-] in the
 * name, so the url reads the same however it's encoded (main's LOCAL_ART).
 */
export const artUrlOf = (dds, size) => ART_URL + dds.replace(/^Art\/2DItems\//i, '').replace(/\.dds$/i, '').replace(/[^\w/-]/g, '_') + (size ? `.${size}` : '') + '.png'
/** The list of shipped pictures the app checks localArt against (live data can be newer than the app). */
export const MANIFEST = 'files.json'

/**
 * The .dds of each line that needs one: bases and gems by BaseItemTypes name,
 * uniques by their UniqueStashLayout name (not alternate art when there's a
 * choice), an old base name by its new one (filter-names.json's renamed).
 * Returns Map<line index, dds path>.
 */
export function ddsFor (lines, { bases, visuals, stashLayout, words, renamed = {} }) {
  const byName = new Map()
  for (const b of bases) {
    const dds = visuals[b.ItemVisualIdentity]?.DDSFile
    if (b.Name && dds && !byName.has(b.Name)) byName.set(b.Name, dds)
  }
  const uniques = new Map()
  for (const u of [...stashLayout].sort((a, b) => Number(a.IsAlternateArt) - Number(b.IsAlternateArt))) {
    const w = words[u.WordsKey]
    const name = w?.Text2 || w?.Text
    const dds = visuals[u.ItemVisualIdentityKey]?.DDSFile
    if (name && dds && !uniques.has(name)) uniques.set(name, dds)
  }
  const out = new Map()
  lines.forEach((l, i) => {
    if (l.icon !== NOT_FOUND) return
    // An old name the trade site still lists (Vampiric Blade) looks like the base it became.
    const dds = l.namespace === 'UNIQUE' ? uniques.get(l.refName) : byName.get(l.refName) ?? byName.get(renamed[l.refName])
    if (dds) out.set(i, dds)
  })
  return out
}

async function main () {
  const check = process.argv.includes('--check')
  const text = fs.readFileSync(ITEMS, 'utf8')
  const eol = text.includes('\r\n') ? '\r\n' : '\n'
  const lines = text.split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const game = await openGame('poe2', process.argv.includes('--cdn') ? {} : { steam: true })
  const [bases, visuals, stashLayout, words] = await Promise.all([
    game.table('BaseItemTypes', ['Name', 'ItemVisualIdentity']),
    game.table('ItemVisualIdentity', ['DDSFile']),
    game.table('UniqueStashLayout', ['WordsKey', 'ItemVisualIdentityKey', 'IsAlternateArt']),
    game.table('Words', ['Text', 'Text2'])
  ])
  const renamed = JSON.parse(fs.readFileSync(FILTER_NAMES, 'utf8')).renamed ?? {}
  const want = ddsFor(lines, { bases, visuals, stashLayout, words, renamed })

  // One file per picture and item size: the first size a picture is met at
  // gets the plain name, any other size its own file (Foo.1x3.png).
  const files = new Map() // url -> { dds, w, h }
  const firstSize = new Map()
  const urlOfLine = new Map()
  for (const [i, dds] of want) {
    const l = lines[i]
    const size = `${l.w ?? 1}x${l.h ?? 1}`
    if (!firstSize.has(dds)) firstSize.set(dds, size)
    const url = artUrlOf(dds, firstSize.get(dds) === size ? undefined : size)
    urlOfLine.set(i, url)
    if (!files.has(url)) files.set(url, { dds, w: l.w ?? 1, h: l.h ?? 1 })
  }
  const written = new Set()
  const failed = []
  for (const [url, f] of files) {
    const out = path.join(ART_DIR, url.slice(ART_URL.length))
    try {
      const img = decodeDds(Buffer.from(await game.file(f.dds)))
      const png = encodePng(fit(img, f.w * CELL_PX, f.h * CELL_PX))
      const had = fs.existsSync(out) && samePng(fs.readFileSync(out), png)
      if (!check && !had) { fs.mkdirSync(path.dirname(out), { recursive: true }); fs.writeFileSync(out, png) }
      written.add(url)
    } catch (e) {
      failed.push(`${f.dds}: ${e.message}`)
    }
  }

  let set = 0; let dropped = 0; let keptOld = 0
  const missing = []
  const exists = (url) => fs.existsSync(path.join(ART_DIR, url.slice(ART_URL.length)))
  lines.forEach((l, i) => {
    const url = urlOfLine.get(i)
    if (url && written.has(url)) { if (l.localArt !== url) set++; l.localArt = url; return }
    // A picture that failed this run (a download timed out) keeps the one shipped before.
    if (url && l.localArt && exists(l.localArt)) { keptOld++; return }
    if (l.localArt) { delete l.localArt; dropped++ }
    if (l.icon === NOT_FOUND && l.namespace !== 'UNIQUE') missing.push(`${l.namespace}:${l.name}`)
  })
  const keep = new Set(lines.map(l => l.localArt).filter(Boolean))
  console.log(`game: ${game.version} (${game.source}); ${want.size} lines take game art, ${files.size} pictures`)
  console.log(`localArt set on ${set} lines, dropped from ${dropped}${keptOld ? `, ${keptOld} kept their old picture` : ''}`)
  if (failed.length) {
    console.log(`pictures that failed (${failed.length}): ${failed.join(' | ')}`)
    // In the data refresh a picture or two is no reason to hold back every
    // item and stat: the pull request names them, and its art test fails for
    // a base left with none.
    if (process.env.REFRESH_REPORT && failed.length < files.size / 2) {
      fs.appendFileSync(process.env.REFRESH_REPORT, failed.map(f => JSON.stringify(`picture ${f}`) + '\n').join(''))
    } else process.exitCode = 1
  }
  if (missing.length) console.log(`bases and gems still without art (${missing.length}): ${missing.join(' | ')}`)
  if (check) return

  // Pictures no line points at any more go; the list of those kept is the manifest.
  let removed = 0
  const manifest = path.join(ART_DIR, MANIFEST)
  const walk = (dir) => {
    for (const e of fs.existsSync(dir) ? fs.readdirSync(dir, { withFileTypes: true }) : []) {
      const p = path.join(dir, e.name)
      if (e.isDirectory()) { walk(p); if (!fs.readdirSync(p).length) fs.rmdirSync(p); continue }
      if (p === manifest) continue
      const url = ART_URL + path.relative(ART_DIR, p).split(path.sep).join('/')
      if (!keep.has(url)) { fs.unlinkSync(p); removed++ }
    }
  }
  walk(ART_DIR)
  fs.mkdirSync(ART_DIR, { recursive: true })
  fs.writeFileSync(manifest, JSON.stringify([...keep].map(u => u.slice(ART_URL.length)).sort()) + '\n')
  fs.writeFileSync(ITEMS, lines.map(l => JSON.stringify(l)).join(eol) + eol)
  console.log(`written: items.ndjson, ${written.size} pictures${removed ? `, ${removed} old ones removed` : ''}`)
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch(e => { console.error(e.message); process.exit(1) })
}
