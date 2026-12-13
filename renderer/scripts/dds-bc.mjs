// Decodes the block-compressed DDS textures the game ships (BC1 and BC7) to
// RGBA, for build scripts that read art from the game files (the PoE 2
// passive tree's icons and frames: build-poe2-tree-art.mjs).
//
// BC7 follows bcdec by Sergii Kudlai (https://github.com/iOrange/bcdec), used
// under its MIT licence: Copyright (c) 2022 Sergii Kudlai. Permission is
// hereby granted, free of charge, to any person obtaining a copy of this
// software, to deal in it without restriction, provided this notice is kept.
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND.

// One string per partition: each pixel's subset, plus 3 on a subset's anchor
// (the pixel whose index has one bit fewer).
const P2 = ['3011001100110014', '3001000100010004', '3111011101110114', '3001001100110114', '3000000100010014', '3011011101111114', '3001001101111114', '3000000100110114', '3000000000010014', '3011011111111114', '3000000101111114', '3000000000010114', '3001011111111114', '3000000011111114', '3000111111111114', '3000000000001114', '3000100011101114', '3141000100000000', '3000000040001110', '3141001100010000', '3041000100000000', '3000100041001110', '3000000040001100', '3111001100110004', '3041000100010000', '3000100040001100', '3140011001100110', '3041011001101100', '3001011141101000', '3000111141110000', '3141000110001110', '3041100110011100', '3101010101010104', '3000111100001114', '3101104001011010', '3011001141001100', '3041110000111100', '3101010140101010', '3110100101101004', '3101101010100104', '3141001111001110', '3001001141001000', '3041001001001100', '3041101111011100', '3140100110010110', '3011110011000014', '3110011010011004', '3000014001100000', '3100114001000000', '3040011100100000', '3000004001110010', '3000010041100100', '3110110010010014', '3011011011001004', '3140001110011100', '3041100111000110', '3110110011001004', '3110001100111004', '3111111010000004', '3001100011100114', '3000111100110014', '3041001111110000', '3040001011101110', '3100010001110114']
const P3 = ['3014001102212225', '3004001152112221', '3000200152112214', '3225002200110114', '3000000041221125', '3014001100220025', '3025002211111114', '3011001152112214', '3000000041112225', '3000111141112225', '3000114122222225', '3012004200120015', '3112014201120115', '3122042201220125', '3014011211221225', '3014200152002220', '3004001101121125', '3114001150012200', '3000112241221125', '3025002200221114', '3114011102220225', '3004000152212221', '3000004101220125', '3000110052402210', '3125042200110000', '3012001241222225', '3110125142210110', '3000014012511221', '3022110241020025', '3110041020022225', '3011012201520014', '3000200052112224', '3000000241221225', '3225002200120014', '3014001200220225', '3120042001500120', '3000114122520000', '3120120150420120', '3120201245010120', '3011220011520014', '3011115222000014', '3104010122222225', '3000000051212124', '3022142200221125', '3025001100220014', '3220125102201224', '3101225222220104', '3000212151212124', '3104010101012225', '3225011102220114', '3002141200021115', '3000241221122115', '3222041101110225', '3002111241120005', '3110041001102225', '3000000021422115', '3110041022222225', '3022001100410025', '3022112241220025', '3000000000002415', '3005000100020004', '3222122202224225', '3104222222222225', '3114201152012220']
const WEIGHTS = { 2: [0, 21, 43, 64], 3: [0, 9, 18, 27, 37, 46, 55, 64], 4: [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64] }
const COLOUR_BITS = [4, 6, 5, 7, 5, 7, 7, 5]
const ALPHA_BITS = [0, 0, 0, 0, 6, 8, 7, 5]
const HAS_PBITS = 0b11001011

const DXGI = { BC1: [71, 72], BC7: [98, 99] }

/** The format of a DDS file: 'bc1', 'bc7', or null for one this module doesn't decode. */
export function bcFormat (buf) {
  if (buf.toString('latin1', 0, 4) !== 'DDS ') return null
  const fourcc = buf.toString('latin1', 84, 88)
  if (fourcc === 'DXT1') return 'bc1'
  if (fourcc !== 'DX10') return null
  const dxgi = buf.readUInt32LE(128)
  if (DXGI.BC1.includes(dxgi)) return 'bc1'
  if (DXGI.BC7.includes(dxgi)) return 'bc7'
  return null
}

/** The first mip of a BC1 or BC7 DDS as { width, height, data: RGBA }. Throws on other formats. */
export function decodeBcDds (buf) {
  const format = bcFormat(buf)
  if (!format) throw new Error('not a BC1 or BC7 DDS file')
  const height = buf.readUInt32LE(12)
  const width = buf.readUInt32LE(16)
  const offset = buf.toString('latin1', 84, 88) === 'DX10' ? 148 : 128
  const bw = Math.ceil(width / 4)
  const bh = Math.ceil(height / 4)
  const size = format === 'bc1' ? 8 : 16
  if (buf.length < offset + bw * bh * size) throw new Error('DDS shorter than its picture')
  const data = new Uint8Array(width * height * 4)
  const block = new Uint8Array(64)
  for (let by = 0; by < bh; by++) {
    for (let bx = 0; bx < bw; bx++) {
      const at = offset + (by * bw + bx) * size
      if (format === 'bc1') bc1Block(buf, at, block)
      else bc7Block(buf, at, block)
      for (let y = 0; y < 4; y++) {
        const py = by * 4 + y
        if (py >= height) break
        for (let x = 0; x < 4; x++) {
          const px = bx * 4 + x
          if (px >= width) break
          const o = (py * width + px) * 4
          const s = (y * 4 + x) * 4
          data[o] = block[s]; data[o + 1] = block[s + 1]; data[o + 2] = block[s + 2]; data[o + 3] = block[s + 3]
        }
      }
    }
  }
  return { width, height, data }
}

function bc1Block (buf, at, out) {
  const c0 = buf.readUInt16LE(at)
  const c1 = buf.readUInt16LE(at + 2)
  const r0 = (c0 >> 11) & 31; const g0 = (c0 >> 5) & 63; const b0 = c0 & 31
  const r1 = (c1 >> 11) & 31; const g1 = (c1 >> 5) & 63; const b1 = c1 & 31
  const ref = [
    [(r0 * 527 + 23) >> 6, (g0 * 259 + 33) >> 6, (b0 * 527 + 23) >> 6, 255],
    [(r1 * 527 + 23) >> 6, (g1 * 259 + 33) >> 6, (b1 * 527 + 23) >> 6, 255]
  ]
  if (c0 > c1) {
    ref.push([((2 * r0 + r1) * 351 + 61) >> 7, ((2 * g0 + g1) * 2763 + 1039) >> 11, ((2 * b0 + b1) * 351 + 61) >> 7, 255])
    ref.push([((r0 + 2 * r1) * 351 + 61) >> 7, ((g0 + 2 * g1) * 2763 + 1039) >> 11, ((b0 + 2 * b1) * 351 + 61) >> 7, 255])
  } else {
    ref.push([((r0 + r1) * 1053 + 125) >> 8, ((g0 + g1) * 4145 + 1019) >> 11, ((b0 + b1) * 1053 + 125) >> 8, 255])
    ref.push([0, 0, 0, 0])
  }
  let idx = buf.readUInt32LE(at + 4)
  for (let i = 0; i < 16; i++) {
    const c = ref[idx & 3]
    idx >>>= 2
    out[i * 4] = c[0]; out[i * 4 + 1] = c[1]; out[i * 4 + 2] = c[2]; out[i * 4 + 3] = c[3]
  }
}

function bc7Block (buf, at, out) {
  let pos = 0
  const bits = (n) => {
    let v = 0
    for (let i = 0; i < n; i++, pos++) v |= ((buf[at + (pos >> 3)] >> (pos & 7)) & 1) << i
    return v
  }
  let mode = 0
  while (mode < 8 && bits(1) === 0) mode++
  if (mode >= 8) { out.fill(0); return }
  let subsets = 1
  let partition = 0
  if (mode === 0 || mode === 1 || mode === 2 || mode === 3 || mode === 7) {
    subsets = mode === 0 || mode === 2 ? 3 : 2
    partition = bits(mode === 0 ? 4 : 6)
  }
  let rotation = 0
  let selection = 0
  if (mode === 4 || mode === 5) {
    rotation = bits(2)
    if (mode === 4) selection = bits(1)
  }
  const ends = subsets * 2
  const ep = Array.from({ length: ends }, () => [0, 0, 0, 0])
  for (let c = 0; c < 3; c++) for (let e = 0; e < ends; e++) ep[e][c] = bits(COLOUR_BITS[mode])
  if (ALPHA_BITS[mode]) for (let e = 0; e < ends; e++) ep[e][3] = bits(ALPHA_BITS[mode])
  const pbit = (HAS_PBITS >> mode) & 1
  if (pbit) {
    for (const e of ep) for (let c = 0; c < 4; c++) e[c] <<= 1
    if (mode === 1) {
      const p0 = bits(1); const p1 = bits(1)
      for (let c = 0; c < 3; c++) { ep[0][c] |= p0; ep[1][c] |= p0; ep[2][c] |= p1; ep[3][c] |= p1 }
    } else {
      for (const e of ep) { const p = bits(1); for (let c = 0; c < 4; c++) e[c] |= p }
    }
  }
  for (const e of ep) {
    const cb = COLOUR_BITS[mode] + pbit
    for (let c = 0; c < 3; c++) { e[c] <<= 8 - cb; e[c] |= e[c] >> cb }
    if (ALPHA_BITS[mode]) {
      const ab = ALPHA_BITS[mode] + pbit
      e[3] <<= 8 - ab; e[3] |= e[3] >> ab
    } else {
      e[3] = 255
    }
  }
  const table = subsets === 1 ? null : (subsets === 2 ? P2 : P3)[partition]
  const subsetOf = (i) => table ? Number(table[i]) % 3 : 0
  const anchor = (i) => i === 0 || (table != null && Number(table[i]) >= 3)
  const ib = mode === 0 || mode === 1 ? 3 : mode === 6 ? 4 : 2
  const ib2 = mode === 4 ? 3 : mode === 5 ? 2 : 0
  const index = new Array(16)
  for (let i = 0; i < 16; i++) index[i] = bits(anchor(i) ? ib - 1 : ib)
  const w1 = WEIGHTS[ib]
  const w2 = ib2 ? WEIGHTS[ib2] : null
  const mix = (a, b, w) => (a * (64 - w) + b * w + 32) >> 6
  for (let i = 0; i < 16; i++) {
    const s = subsetOf(i)
    const e0 = ep[s * 2]; const e1 = ep[s * 2 + 1]
    let r, g, b, a
    if (!w2) {
      const w = w1[index[i]]
      r = mix(e0[0], e1[0], w); g = mix(e0[1], e1[1], w); b = mix(e0[2], e1[2], w); a = mix(e0[3], e1[3], w)
    } else {
      const i2 = bits(i === 0 ? ib2 - 1 : ib2)
      const wc = selection ? w2[i2] : w1[index[i]]
      const wa = selection ? w1[index[i]] : w2[i2]
      r = mix(e0[0], e1[0], wc); g = mix(e0[1], e1[1], wc); b = mix(e0[2], e1[2], wc); a = mix(e0[3], e1[3], wa)
    }
    if (rotation === 1) [a, r] = [r, a]
    else if (rotation === 2) [a, g] = [g, a]
    else if (rotation === 3) [a, b] = [b, a]
    out[i * 4] = r; out[i * 4 + 1] = g; out[i * 4 + 2] = b; out[i * 4 + 3] = a
  }
}
