// The hash the data index files are built and searched by: 32-bit FNV-1a over a
// text's UTF-8 bytes. Plain JS: the build script reads it too.
const encoder = new TextEncoder()

/** @param {string} text @returns {number} */
export function fnv1a (text) {
  let hash = 0x811c9dc5
  for (const byte of encoder.encode(text)) hash = Math.imul(hash ^ byte, 0x01000193)
  return hash >>> 0
}
