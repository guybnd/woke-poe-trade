// A small baseline JPEG encoder (no colour subsampling), for the PoE 2 tree's
// middle pictures: paintings, which PNG keeps about ten times bigger. Written
// from the JPEG standard (ITU T.81): its Annex K quantisation and Huffman
// tables, a separable float DCT, zigzag order, run-length + Huffman coding.
//
//   encodeJpeg({ width, height, data: RGBA }, quality 1-100) -> Buffer
// Alpha is dropped: pixels are laid on `background` (black by default).

const ZIGZAG = [
  0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21,
  28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61,
  54, 47, 55, 62, 63
]
const LUMA_Q = [
  16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55, 14, 13, 16, 24, 40, 57, 69, 56, 14, 17, 22, 29, 51, 87, 80, 62,
  18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113, 92, 49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112, 100, 103, 99
]
const CHROMA_Q = [
  17, 18, 24, 47, 99, 99, 99, 99, 18, 21, 26, 66, 99, 99, 99, 99, 24, 26, 56, 99, 99, 99, 99, 99, 47, 66, 99, 99, 99, 99, 99, 99,
  99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99
]
// Annex K.3 Huffman tables: code counts by length 1-16, then the symbols.
const DC_LUMA = [[0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]]
const DC_CHROMA = [[0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0], [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]]
const AC_LUMA = [[0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 0x7d], [
  0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21, 0x31, 0x41, 0x06, 0x13, 0x51, 0x61, 0x07, 0x22, 0x71, 0x14, 0x32, 0x81, 0x91, 0xa1, 0x08,
  0x23, 0x42, 0xb1, 0xc1, 0x15, 0x52, 0xd1, 0xf0, 0x24, 0x33, 0x62, 0x72, 0x82, 0x09, 0x0a, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x25, 0x26, 0x27, 0x28,
  0x29, 0x2a, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59,
  0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89,
  0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6,
  0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe1, 0xe2,
  0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa
]]
const AC_CHROMA = [[0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 0x77], [
  0x00, 0x01, 0x02, 0x03, 0x11, 0x04, 0x05, 0x21, 0x31, 0x06, 0x12, 0x41, 0x51, 0x07, 0x61, 0x71, 0x13, 0x22, 0x32, 0x81, 0x08, 0x14, 0x42, 0x91,
  0xa1, 0xb1, 0xc1, 0x09, 0x23, 0x33, 0x52, 0xf0, 0x15, 0x62, 0x72, 0xd1, 0x0a, 0x16, 0x24, 0x34, 0xe1, 0x25, 0xf1, 0x17, 0x18, 0x19, 0x1a, 0x26,
  0x27, 0x28, 0x29, 0x2a, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58,
  0x59, 0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87,
  0x88, 0x89, 0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4,
  0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda,
  0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa
]]

// Symbol -> [code, length], from a table's counts and symbols (Annex C).
function codes ([counts, symbols]) {
  const out = []
  let code = 0
  let k = 0
  for (let len = 1; len <= 16; len++) {
    for (let i = 0; i < counts[len - 1]; i++) out[symbols[k++]] = [code++, len]
    code <<= 1
  }
  return out
}

// A quality's quantisation table, in zigzag order (the IJG scaling).
function scaled (table, quality) {
  const q = Math.max(1, Math.min(100, quality))
  const f = q < 50 ? 5000 / q : 200 - q * 2
  const out = new Array(64)
  for (let i = 0; i < 64; i++) out[i] = Math.max(1, Math.min(255, Math.floor((table[ZIGZAG[i]] * f + 50) / 100)))
  return out
}

// cos((2x+1) u pi / 16) * c(u) / 2, for the 8x8 DCT.
const COS = Array.from({ length: 64 }, (_, i) => {
  const u = i >> 3; const x = i & 7
  return Math.cos((2 * x + 1) * u * Math.PI / 16) * (u === 0 ? Math.SQRT1_2 : 1) / 2
})

function dct (block, out) {
  const tmp = new Float64Array(64)
  for (let y = 0; y < 8; y++) {
    for (let u = 0; u < 8; u++) {
      let s = 0
      for (let x = 0; x < 8; x++) s += block[y * 8 + x] * COS[u * 8 + x]
      tmp[y * 8 + u] = s
    }
  }
  for (let u = 0; u < 8; u++) {
    for (let v = 0; v < 8; v++) {
      let s = 0
      for (let y = 0; y < 8; y++) s += tmp[y * 8 + u] * COS[v * 8 + y]
      out[v * 8 + u] = s
    }
  }
}

class Bits {
  constructor () { this.bytes = []; this.acc = 0; this.n = 0 }
  put (code, len) {
    for (let i = len - 1; i >= 0; i--) {
      this.acc = (this.acc << 1) | ((code >> i) & 1)
      if (++this.n === 8) {
        this.bytes.push(this.acc)
        // A 0xff in the data is followed by 0x00 (byte stuffing).
        if (this.acc === 0xff) this.bytes.push(0)
        this.acc = 0; this.n = 0
      }
    }
  }

  flush () { while (this.n) this.put(1, 1) }
}

// The value's size category and its bits (Annex F.1.2.1).
function category (v) {
  const a = Math.abs(v)
  let size = 0
  while ((1 << size) <= a) size++
  return [size, v < 0 ? v + (1 << size) - 1 : v]
}

function encodeBlock (bits, coeffs, q, prevDc, dcCodes, acCodes) {
  const z = new Int32Array(64)
  for (let i = 0; i < 64; i++) z[i] = Math.round(coeffs[ZIGZAG[i]] / q[i])
  const [ds, dv] = category(z[0] - prevDc)
  bits.put(...dcCodes[ds])
  if (ds) bits.put(dv, ds)
  let run = 0
  for (let i = 1; i < 64; i++) {
    if (z[i] === 0) { run++; continue }
    while (run > 15) { bits.put(...acCodes[0xf0]); run -= 16 }
    const [s, v] = category(z[i])
    bits.put(...acCodes[(run << 4) | s])
    bits.put(v, s)
    run = 0
  }
  if (run) bits.put(...acCodes[0x00])
  return z[0]
}

export function encodeJpeg ({ width, height, data }, quality = 80, background = [0, 0, 0]) {
  const qy = scaled(LUMA_Q, quality)
  const qc = scaled(CHROMA_Q, quality)
  const dcY = codes(DC_LUMA); const acY = codes(AC_LUMA)
  const dcC = codes(DC_CHROMA); const acC = codes(AC_CHROMA)
  const bits = new Bits()
  const blocks = [new Float64Array(64), new Float64Array(64), new Float64Array(64)]
  const coeffs = new Float64Array(64)
  const prev = [0, 0, 0]
  for (let by = 0; by < height; by += 8) {
    for (let bx = 0; bx < width; bx += 8) {
      for (let y = 0; y < 8; y++) {
        for (let x = 0; x < 8; x++) {
          const sx = Math.min(width - 1, bx + x); const sy = Math.min(height - 1, by + y)
          const i = (sy * width + sx) * 4
          const a = data[i + 3] / 255
          const r = data[i] * a + background[0] * (1 - a)
          const g = data[i + 1] * a + background[1] * (1 - a)
          const b = data[i + 2] * a + background[2] * (1 - a)
          const k = y * 8 + x
          blocks[0][k] = 0.299 * r + 0.587 * g + 0.114 * b - 128
          blocks[1][k] = -0.168736 * r - 0.331264 * g + 0.5 * b
          blocks[2][k] = 0.5 * r - 0.418688 * g - 0.081312 * b
        }
      }
      for (let c = 0; c < 3; c++) {
        dct(blocks[c], coeffs)
        prev[c] = encodeBlock(bits, coeffs, c ? qc : qy, prev[c], c ? dcC : dcY, c ? acC : acY)
      }
    }
  }
  bits.flush()

  const out = []
  const u16 = v => { out.push((v >> 8) & 0xff, v & 0xff) }
  out.push(0xff, 0xd8)
  // JFIF header.
  out.push(0xff, 0xe0); u16(16); out.push(0x4a, 0x46, 0x49, 0x46, 0, 1, 1, 0); u16(1); u16(1); out.push(0, 0)
  // Quantisation tables (zigzag order).
  out.push(0xff, 0xdb); u16(2 + 2 * 65); out.push(0, ...qy, 1, ...qc)
  // Frame: 8 bits, three components, no subsampling.
  out.push(0xff, 0xc0); u16(17); out.push(8); u16(height); u16(width); out.push(3, 1, 0x11, 0, 2, 0x11, 1, 3, 0x11, 1)
  // Huffman tables.
  const dht = (cls, id, [counts, symbols]) => { out.push(0xff, 0xc4); u16(2 + 1 + 16 + symbols.length); out.push((cls << 4) | id, ...counts, ...symbols) }
  dht(0, 0, DC_LUMA); dht(1, 0, AC_LUMA); dht(0, 1, DC_CHROMA); dht(1, 1, AC_CHROMA)
  // Scan.
  out.push(0xff, 0xda); u16(12); out.push(3, 1, 0x00, 2, 0x11, 3, 0x11, 0, 63, 0)
  const head = Buffer.from(out)
  return Buffer.concat([head, Buffer.from(bits.bytes), Buffer.from([0xff, 0xd9])])
}
