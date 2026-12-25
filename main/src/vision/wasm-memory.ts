// The text reader's wasm file asks for 256 MB as it loads and uses about a
// tenth of that. Windows counts all of it as the app's own memory for as long
// as the reader is loaded. The file can grow, so it starts small here.
const PAGE = 64 * 1024
const MEMORY_SECTION = 5

// The same file, starting with `bytes` of memory. A file laid out in another
// way than expected comes back as it is.
export function withStartMemory (wasm: Uint8Array, bytes: number): Uint8Array {
  let at = 8 // after the magic number and the version
  const number = () => {
    let value = 0
    for (let shift = 0; shift < 35 && at < wasm.length; shift += 7) {
      const byte = wasm[at++]
      value += (byte & 0x7f) * 2 ** shift
      if (byte < 0x80) return value
    }
    return NaN
  }
  while (at < wasm.length) {
    const section = wasm[at++]
    const size = number()
    if (!(size >= 0)) return wasm
    if (section !== MEMORY_SECTION) { at += size; continue }
    const memories = number()
    const flags = wasm[at++]
    const from = at
    const now = number()
    const most = flags & 1 ? number() : Infinity
    let pages = Math.ceil(bytes / PAGE)
    // Written over the old number, so in as many bytes.
    if (memories !== 1 || !(pages < now) || !(most > now)) return wasm
    const out = new Uint8Array(wasm) // a copy, of a Buffer too
    let i = from
    for (; wasm[i] >= 0x80; i++, pages = pages >>> 7) out[i] = (pages & 0x7f) | 0x80
    out[i] = pages & 0x7f
    return out
  }
  return wasm
}
