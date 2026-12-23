// Path of Exile's bundle files (Bundles2/*.bundle.bin), both games.
//
// A bundle is one long run of bytes cut into equal chunks, each packed on its
// own, so a file in the middle is read by unpacking only the chunks it touches:
//
//   0   u32  unpacked size           (low half of the u64 at 20)
//   4   u32  packed size             (low half of the u64 at 28)
//   8   u32  bytes from 12 to the first chunk (48 + 4 per chunk)
//   12  u32  codec of the first chunk
//   16  u32  1
//   20  u64  unpacked size
//   28  u64  packed size
//   36  u32  number of chunks
//   40  u32  unpacked chunk size (256 KB; the last chunk is what is left)
//   44  u32  x4, unused
//   60  u32  packed size of each chunk, then the chunks end to end
//
// _.index.bin is itself a bundle. Unpacked it lists every bundle, every file
// (by the hash of its path) and every folder:
//
//   u32 n, n x { u32 length, name, u32 unpacked size }
//   u32 n, n x { u64 path hash, u32 bundle, u32 offset, u32 size }
//   u32 n, n x { u64 path hash, u32 offset, u32 size, u32 size with subfolders }
//   a bundle with the path names, which the folder records point into
//
// No packages here: the decoder is handed in, so tests can use their own.

const HEAD = 60
const FILE_RECORD = 20
const FOLDER_RECORD = 20
export const INDEX = '_.index.bin'

/** Thrown for a path the game doesn't have. Build scripts test for the name. */
export class NoFileInfoError extends Error {
  constructor (path) {
    super(`the game has no file ${path}`)
    this.name = 'NoFileInfoError'
    this.path = path
  }
}

const viewOf = (bytes) => new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)

function chunksOf (bundle) {
  if (bundle.length < HEAD) throw new Error('not a bundle: too short')
  const view = viewOf(bundle)
  const size = Number(view.getBigUint64(20, true))
  const count = view.getUint32(36, true)
  const chunk = view.getUint32(40, true)
  if (view.getUint32(8, true) !== HEAD - 12 + 4 * count || !chunk || count !== Math.ceil(size / chunk)) throw new Error('not a bundle: its header doesn\'t add up')
  const starts = [HEAD + 4 * count]
  for (let i = 0; i < count; i++) starts.push(starts[i] + view.getUint32(HEAD + 4 * i, true))
  if (starts[count] > bundle.length) throw new Error(`bundle cut short: ${bundle.length} of ${starts[count]} bytes`)
  return { size, chunk, starts }
}

/** Unpacks `size` bytes at `offset` of a bundle (all of it by default), as a copy. */
export function unpack (bundle, decompress, offset = 0, size) {
  const b = chunksOf(bundle)
  size ??= b.size - offset
  if (offset + size > b.size) throw new Error(`bundle holds ${b.size} bytes, asked for ${offset} + ${size}`)
  const out = new Uint8Array(size)
  for (let i = Math.floor(offset / b.chunk); i * b.chunk < offset + size; i++) {
    const at = i * b.chunk
    const whole = decompress(bundle.subarray(b.starts[i], b.starts[i + 1]), Math.min(b.chunk, b.size - at))
    out.set(whole.subarray(Math.max(0, offset - at), offset + size - at), Math.max(0, at - offset))
  }
  return out
}

const MASK = (1n << 64n) - 1n

/** MurmurHash64A of the lower-cased path: the index's path hash since 3.21.2 and in every PoE 2. */
export function murmurPath (path, seed = 0x1337b33fn) {
  const M = 0xc6a4a7935bd1e995n
  const mul = (a) => (a * M) & MASK
  const mix = (a) => a ^ (a >> 47n)
  const key = Buffer.from(path.toLowerCase(), 'utf8')
  const whole = key.length & ~7
  let hash = seed ^ mul(BigInt(key.length))
  for (let i = 0; i < whole; i += 8) hash = mul(hash ^ mul(mix(mul(key.readBigUInt64LE(i)))))
  if (key.length > whole) {
    let tail = 0n
    for (let i = key.length - 1; i >= whole; i--) tail = (tail << 8n) | BigInt(key[i])
    hash = mul(hash ^ tail)
  }
  return mix(mul(mix(hash)))
}

/** FNV-1a of the lower-cased path and "++": the path hash of older PoE 1 patches. */
export function fnvPath (path) {
  let hash = 0xcbf29ce484222325n
  for (const byte of Buffer.from(path.toLowerCase() + '++', 'utf8')) hash = ((hash ^ BigInt(byte)) * 0x100000001b3n) & MASK
  return hash
}

/** The names in a slice of the path data: words that extend words given before them. */
export function readPaths (bytes) {
  const buf = Buffer.from(bytes.buffer, bytes.byteOffset, bytes.byteLength)
  const paths = []
  let stems = []
  let givingStems = false
  for (let at = 0; at + 4 <= buf.length;) {
    const n = buf.readUInt32LE(at)
    at += 4
    if (n === 0) {
      // A zero opens a fresh list of stems, the next one closes it.
      givingStems = !givingStems
      if (givingStems) stems = []
      continue
    }
    const end = buf.indexOf(0, at)
    if (end < 0) throw new Error('path data cut short')
    // n past the list means the word stands alone.
    const word = (stems[n - 1] ?? '') + buf.toString('utf8', at, end)
    at = end + 1
    ;(givingStems ? stems : paths).push(word)
  }
  return paths
}

/** Reads the unpacked index: finds files by path, lists folders. */
export function readIndex (bytes, decompress) {
  const view = viewOf(bytes)
  let at = 0
  const u32 = () => { const n = view.getUint32(at, true); at += 4; return n }
  const bundles = Array.from({ length: u32() }, () => {
    const length = u32()
    const name = Buffer.from(bytes.buffer, bytes.byteOffset + at, length).toString('utf8')
    at += length
    return { name: `${name}.bundle.bin`, size: u32() }
  })
  const records = (size) => { const count = u32(); const from = at; at += count * size; return { count, from } }
  const files = records(FILE_RECORD)
  const folders = records(FOLDER_RECORD)
  const names = bytes.subarray(at)

  // Folder records start with the root's, the hash of an empty path: it tells which hash this index uses.
  const first = folders.count ? view.getBigUint64(folders.from, true) : murmurPath('')
  const hash = first === fnvPath('') ? fnvPath : murmurPath
  if (hash('') !== first) throw new Error('the index hashes its paths in a way we don\'t know: the game changed its format')

  // 900,000 files: a table of 32-bit slots, not a Map of BigInts.
  const slots = 1 << Math.ceil(Math.log2(files.count * 2 + 1))
  const table = new Uint32Array(slots)
  const lowAt = (i) => view.getUint32(files.from + i * FILE_RECORD, true)
  for (let i = 0; i < files.count; i++) {
    let s = lowAt(i) & (slots - 1)
    while (table[s]) s = (s + 1) & (slots - 1)
    table[s] = i + 1
  }

  let allNames
  const folderAt = (path) => {
    const want = hash(path.replace(/\/+$/, ''))
    for (let i = 0; i < folders.count; i++) {
      const p = folders.from + i * FOLDER_RECORD
      if (view.getBigUint64(p, true) === want) return p
    }
  }

  return {
    bundles,
    fileCount: files.count,
    /** Where a file sits: { bundle, offset, size }, or null. */
    find (path) {
      const want = hash(path)
      for (let s = Number(want & BigInt(slots - 1)); table[s]; s = (s + 1) & (slots - 1)) {
        const p = files.from + (table[s] - 1) * FILE_RECORD
        if (view.getBigUint64(p, true) === want) return { bundle: bundles[view.getUint32(p + 8, true)].name, offset: view.getUint32(p + 12, true), size: view.getUint32(p + 16, true) }
      }
      return null
    },
    /** Full paths of the files in a folder ('' is the root); `deep`: in its subfolders too. */
    list (folder, { deep = false } = {}) {
      const p = folderAt(folder)
      if (p === undefined) return []
      allNames ??= unpack(names, decompress)
      const from = view.getUint32(p + 8, true)
      return readPaths(allNames.subarray(from, from + view.getUint32(p + (deep ? 16 : 12), true)))
    }
  }
}

/**
 * The game's files by path, over anything that can fetch a bundle by name.
 * @param {(name: string) => Promise<Uint8Array>} fetchBundle
 * @param {(packed: Uint8Array, size: number) => Uint8Array} decompress
 */
export async function openFiles (fetchBundle, decompress) {
  const index = readIndex(unpack(await fetchBundle(INDEX), decompress), decompress)
  const tryRead = async (path) => {
    const at = index.find(path)
    return at && unpack(await fetchBundle(at.bundle), decompress, at.offset, at.size)
  }
  return {
    index,
    fetchBundle,
    tryRead,
    async read (path) {
      const bytes = await tryRead(path)
      if (!bytes) throw new NoFileInfoError(path)
      return bytes
    }
  }
}
