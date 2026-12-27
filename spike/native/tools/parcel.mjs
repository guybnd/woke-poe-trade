// The check's pictures on their way from the devbox: 31 of the price check are 38 MB as files, which took 100 s over Guy's home
// connection, twice as long as the check itself. As plain pixels, packed together, they are 4: most show the same again.
//
//   node tools/parcel.mjs <folder>    packs all in it, on stdout (devbox.sh)
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'
import { fileURLToPath } from 'node:url'
import { Picture } from './test/png.mjs'

const { BROTLI_PARAM_QUALITY: QUALITY, BROTLI_PARAM_LARGE_WINDOW: LARGE, BROTLI_PARAM_LGWIN: WINDOW, BROTLI_DECODER_PARAM_LARGE_WINDOW: ALSO_LARGE } = zlib.constants
const number = n => { const b = Buffer.alloc(4); b.writeUInt32BE(n); return b }
const files = (dir, at = '') => fs.readdirSync(path.join(dir, at), { withFileTypes: true }).flatMap(f => f.isDirectory() ? files(dir, path.posix.join(at, f.name)) : [path.posix.join(at, f.name)])

/** Each folder is packed by itself: all at once could be more than fits. */
export function pack (dir) {
  const folders = Map.groupBy(files(dir), f => path.posix.dirname(f)), out = []
  for (const names of folders.values()) {
    const parts = names.sort().map(name => {
      // A picture of another kind goes as the file it is.
      try { const p = Picture.read(path.join(dir, name)); return { name, w: p.w, h: p.h, each: p.each, data: p.data } } catch { return { name, data: fs.readFileSync(path.join(dir, name)) } }
    })
    const list = Buffer.from(JSON.stringify(parts.map(({ data, ...p }) => ({ ...p, size: data.length }))))
    const packed = zlib.brotliCompressSync(Buffer.concat([number(list.length), list, ...parts.map(p => p.data)]), { params: { [QUALITY]: 5, [LARGE]: 1, [WINDOW]: 28 } })
    out.push(number(packed.length), packed)
  }
  return Buffer.concat(out)
}
export function unpack (parcel, dir) {
  for (let at = 0; at < parcel.length;) {
    const size = parcel.readUInt32BE(at), all = zlib.brotliDecompressSync(parcel.subarray(at + 4, at + 4 + size), { params: { [ALSO_LARGE]: 1 } }), n = all.readUInt32BE(0)
    let from = 4 + n
    for (const { name, w, h, each, size } of JSON.parse(all.toString('utf8', 4, 4 + n))) {
      const file = path.join(dir, name), data = all.subarray(from, from += size); fs.mkdirSync(path.dirname(file), { recursive: true })
      if (each) Object.assign(new Picture(w, h, data), { each }).write(file); else fs.writeFileSync(file, data)
    }
    at += 4 + size
  }
}

if (process.argv[1] && fs.realpathSync(process.argv[1]) === fs.realpathSync(fileURLToPath(import.meta.url))) fs.writeFileSync(1, pack(process.argv[2]))
