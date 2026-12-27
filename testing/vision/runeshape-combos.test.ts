// Runeshape scan, Combinations panel (PoE 2): the worker's whole-window read
// (icons + OCR of each reward) on real captures, then the overlay's lookup
// and scorer name the gilded runes. Truth is RuneTracker's own
// (Rune1080pFixtureTests, RuneCombinationFixtureTests). PoE 2 only.
import { describe, it, expect, beforeAll } from 'vitest'
import fs from 'fs'
import path from 'path'
import { createRequire } from 'module'
import { scoreRows, setCombinations } from '../../renderer/src/web/woke/runeshape/runes'
import comboTable from '../../renderer/public/data/runeshape-combinations.json'
import type { ScannedRow } from '../../renderer/src/web/woke/runeshape/runes'

// The app fetches the table after startup; here it's set up front.
setCombinations(comboTable as unknown as Parameters<typeof setCombinations>[0])

const require = createRequire(import.meta.url)
const FIX = path.resolve(__dirname, '../fixtures/runeshape')
const OCR_DIR = process.env.WOKE_OCR_DIR ?? path.resolve(__dirname, '../.cache/cv-ocr')
const haveOcr = fs.existsSync(path.join(OCR_DIR, 'tesseract-core-simd.js'))
const SCAN_MODEL = path.resolve(__dirname, '../../renderer/public/data/ocr/poe.traineddata')

// eslint-disable-next-line @typescript-eslint/no-explicit-any
let V: any

// The capture is the panel's box already; it stands in for a whole window
// whose left part it is (the box is left-anchored).
function load (file: string) {
  const img = V.decodePng(fs.readFileSync(path.join(FIX, file)))
  const data = new Uint8Array(img.data.length)
  for (let i = 0; i < data.length; i += 4) {
    data[i] = img.data[i + 2]; data[i + 1] = img.data[i + 1]; data[i + 2] = img.data[i]; data[i + 3] = 255
  }
  return { width: img.width, height: img.height, data }
}

// Two frames, as the scanner does: the first finds the panel, the second
// (same signature) reads it.
function scan (img: { width: number, height: number, data: Uint8Array }) {
  const first = V.scanRuneshape({ ...img, data: img.data.slice() }, { stableSig: null, lastReadSig: null })
  expect(first.sig, 'panel found').toBeTruthy()
  const second = V.scanRuneshape(img, { stableSig: first.sig, lastReadSig: null })
  expect(second.data?.kind).toBe('combos')
  return second.data.rows as ScannedRow[]
}

describe.skipIf(!haveOcr)('Runeshape scan: Combinations panel', () => {
  beforeAll(async () => {
    V = require('../fake-host/dist/vision-lib.cjs')
    await V.Bindings.init(OCR_DIR)
    await V.Bindings.changeLanguage('en', OCR_DIR)
    V.Bindings.loadModelData(new Uint8Array(fs.readFileSync(SCAN_MODEL)), 'poe')
  })

  it('names Power in each Divine Orb row at 1080p, and never misnames the clipped row', () => {
    // Pad to a 1920x1080 window so the panel box lands on the capture.
    const cap = load('combos-1080p-1.png')
    const W = 1920
    const H = 1080
    const box = V.combinationsRegion(W, H)
    const data = new Uint8Array(W * H * 4)
    for (let y = 0; y < Math.min(cap.height, box.height); y++) {
      const from = y * cap.width * 4
      data.set(cap.data.subarray(from, from + Math.min(cap.width, box.width) * 4), ((box.y + y) * W + box.x) * 4)
    }
    const rows = scan({ width: W, height: H, data })
    const scored = scoreRows(rows, { weights: {}, carried: [] })
    const read = scored.map(r => `${r.text} [${r.keys.map(k => `${k.cellIndex}/${k.cellCount}=${k.runeId}`).join(' ')}]`).join('\n')
    const withKeys = scored.filter(r => r.keys.length)
    expect(withKeys.length, read).toBeGreaterThanOrEqual(3)
    // The three whole rows: cell 2 is Power.
    const whole = withKeys.filter(r => r.cellCount !== 8)
    expect(whole.length, read).toBe(3)
    for (const r of whole) expect(r.keys.map(k => k.runeId), read).toEqual(['power'])
    // The clipped row reads 8 cells instead of 9: no name beats a wrong one.
    for (const r of withKeys.filter(r => r.cellCount === 8)) {
      for (const k of r.keys) expect([null, 'power', 'toxic'], read).toContain(k.runeId)
    }
    // A star goes on Power (heaviest new rune on screen).
    expect(scored.flatMap(r => r.keys).filter(k => k.topPick).map(k => k.runeId), read).toEqual(['power'])
  })

  it('a scan area set by hand finds the panel where the built-in place misses it', () => {
    // The 1080p capture moved right and down: the built-in box sees empty
    // screen; the hand-set area (fractions of the window) reads the rows.
    const cap = load('combos-1080p-1.png')
    const W = 1920
    const H = 1080
    const at = { x: 900, y: 300 }
    const w = Math.min(cap.width, W - at.x)
    const h = Math.min(cap.height, H - at.y)
    const data = new Uint8Array(W * H * 4)
    for (let y = 0; y < h; y++) data.set(cap.data.subarray(y * cap.width * 4, (y * cap.width + w) * 4), ((at.y + y) * W + at.x) * 4)
    const img = { width: W, height: H, data }
    const cursor = { x: 5, y: 5 }
    const auto = V.scanRuneshape({ ...img, data: data.slice() }, { cursor, stableSig: null, lastReadSig: null })
    expect(auto.data?.kind).not.toBe('combos')
    const area = { x: at.x / W, y: at.y / H, width: w / W, height: h / H }
    const first = V.scanRuneshape({ ...img, data: data.slice() }, { cursor, stableSig: null, lastReadSig: null, area })
    expect(first.sig, 'panel found').toBeTruthy()
    const second = V.scanRuneshape(img, { cursor, stableSig: first.sig, lastReadSig: null, area })
    expect(second.data?.kind).toBe('combos')
    const scored = scoreRows(second.data.rows as ScannedRow[], { weights: {}, carried: [] })
    expect(scored.filter(r => r.keys.length && r.cellCount !== 8).flatMap(r => r.keys.map(k => k.runeId))).toEqual(['power', 'power', 'power'])
  })

  it('at 4K too: the 1080p screen at twice the size names Power in the three whole rows', () => {
    // The fake game's 1080p screen, each pixel doubled: a stand-in for a 4K
    // window (no 4K capture yet). The fixed 1440p pixel tolerances once lost
    // a gilded cell here.
    const cap = load('../screens/runeshape-combos-1080p.png')
    const W = cap.width * 2
    const H = cap.height * 2
    const data = new Uint8Array(W * H * 4)
    for (let y = 0; y < H; y++) {
      for (let x = 0; x < W; x++) {
        const from = ((y >> 1) * cap.width + (x >> 1)) * 4
        data.set(cap.data.subarray(from, from + 4), (y * W + x) * 4)
      }
    }
    const scored = scoreRows(scan({ width: W, height: H, data }), { weights: {}, carried: [] })
    const read = scored.map(r => `${r.text} [${r.keys.map(k => `${k.cellIndex}/${k.cellCount}=${k.runeId}`).join(' ')}]`).join('\n')
    const whole = scored.filter(r => r.keys.length && r.cellCount !== 8)
    expect(whole.length, read).toBe(3)
    for (const r of whole) expect(r.keys.map(k => k.runeId), read).toEqual(['power'])
  })

  it('names the two runes in each 1440p row (capture 6)', () => {
    const cap = load('combos-1440p-6.png')
    const W = 2560
    const H = 1440
    const box = V.combinationsRegion(W, H)
    const data = new Uint8Array(W * H * 4)
    for (let y = 0; y < Math.min(cap.height, box.height); y++) {
      const from = y * cap.width * 4
      data.set(cap.data.subarray(from, from + Math.min(cap.width, box.width) * 4), ((box.y + y) * W + box.x) * 4)
    }
    const scored = scoreRows(scan({ width: W, height: H, data }), { weights: {}, carried: [] })
    const read = scored.map(r => `${r.text} [${r.keys.map(k => `${k.cellIndex}/${k.cellCount}=${k.runeId}`).join(' ')}]`).join('\n')
    const named = scored.flatMap(r => r.keys).filter(k => k.runeId)
    expect(named.length, read).toBeGreaterThanOrEqual(10)
  })

  it('a panel of two rows with nothing gilded still gets read (Guy, 1440p, Medved\'s Saga)', () => {
    const cap = load('combos-1440p-2rows.png')
    const W = 2560
    const H = 1440
    const box = V.combinationsRegion(W, H)
    const data = new Uint8Array(W * H * 4)
    for (let y = 0; y < Math.min(cap.height, box.height); y++) {
      const from = y * cap.width * 4
      data.set(cap.data.subarray(from, from + Math.min(cap.width, box.width) * 4), ((box.y + y) * W + box.x) * 4)
    }
    const rows = scan({ width: W, height: H, data })
    expect(rows).toHaveLength(2)
    expect(rows[0].text).toMatch(/Medved/)
    expect(rows[1].text).toMatch(/Regal/)
  })

  it('carried runes stop counting, and the star moves', () => {
    const rows: ScannedRow[] = [
      { text: '10x Divine Orb', textRect: { x: 0, y: 0.1, width: 0.1, height: 0.02 }, cellCount: 9, keys: [{ cellIndex: 2, cellCount: 9, rect: { x: 0.05, y: 0.1, width: 0.02, height: 0.02 }, hash: '0', hue: 0 }] },
      { text: 'Whatever', textRect: { x: 0, y: 0.2, width: 0.1, height: 0.02 }, cellCount: 3, keys: [{ cellIndex: 0, cellCount: 3, rect: { x: 0.05, y: 0.2, width: 0.02, height: 0.02 }, hash: '0', hue: 7 }] }
    ]
    const first = scoreRows(rows, { weights: {}, carried: [] })
    expect(first[0].keys[0].runeId).toBe('power')
    expect(first[0].keys[0].mark).toBe('valuable')
    expect(first[0].keys[0].topPick).toBe(true)
    const after = scoreRows(rows, { weights: {}, carried: ['power'] })
    expect(after[0].keys[0].mark).toBe('carried')
    expect(after[0].keys[0].topPick).toBe(false)
    // Only one weight left on screen: no star is made up.
    expect(after.flatMap(r => r.keys).some(k => k.topPick)).toBe(false)
  })
})
