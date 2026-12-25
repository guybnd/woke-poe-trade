// Runeshape scan, Island Rumours (PoE 2): the vision worker's code finds the
// Uncharted Waters panel on real captures from RuneTracker's tests and reads
// each rumour; the overlay's matcher names them. Truth is RuneTracker's own
// (RumourPanelFixtureTests.cs). PoE 2 only: PoE 1 has no such panel.
//
// Needs the OCR files: `npm run get:ocr` (CI caches them).
import { describe, it, expect, beforeAll } from 'vitest'
import fs from 'fs'
import path from 'path'
import { createRequire } from 'module'
import { matchRumourMap, rateRumourLines } from '../../renderer/src/web/woke/runeshape/rumours'

const require = createRequire(import.meta.url)
const FIX = path.resolve(__dirname, '../fixtures/runeshape')
const OCR_DIR = process.env.WOKE_OCR_DIR ?? path.resolve(__dirname, '../.cache/cv-ocr')
const haveOcr = fs.existsSync(path.join(OCR_DIR, 'tesseract-core-simd.js'))
const SCAN_MODEL = path.resolve(__dirname, '../../renderer/public/data/ocr/poe.traineddata')

// eslint-disable-next-line @typescript-eslint/no-explicit-any
let V: any

function load (file: string) {
  const img = V.decodePng(fs.readFileSync(path.join(FIX, file)))
  const data = new Uint8Array(img.data.length)
  for (let i = 0; i < data.length; i += 4) {
    data[i] = img.data[i + 2]; data[i + 1] = img.data[i + 1]; data[i + 2] = img.data[i]; data[i + 3] = 255
  }
  return { width: img.width, height: img.height, data }
}

// The panel on the image with each rumour line read, as the scan does it.
function readRumourPanel (img: ReturnType<typeof load>) {
  for (const g of V.findRumourPanels(img, img.height)) {
    const read = V.readRumourLines(img, g, V.ocrLine)
    if (read) return read
  }
  return null
}

const CAPTURES: Array<[string, string[]]> = [
  ['rumours-2-consumes-left.png', ['Sulphite!', 'Something Fishy']],
  ['rumours-2-consumes-topleft.png', ["It's Warm", 'Nothing to drink']],
  ['rumours-3-consumes-centre.png', ['Cold as ice', 'Nothing to drink', 'Stardrinker']],
  ['rumours-3-requires-2292x1392.png', ["It's Warm", 'Something Fishy', "It's Dry At Least"]]
]

describe.skipIf(!haveOcr)('Runeshape scan: Island Rumours', () => {
  beforeAll(async () => {
    V = require('../fake-host/dist/vision-lib.cjs')
    await V.Bindings.init(OCR_DIR)
    await V.Bindings.changeLanguage('en', OCR_DIR)
    V.Bindings.loadModelData(new Uint8Array(fs.readFileSync(SCAN_MODEL)), 'poe')
  })

  for (const [file, expected] of CAPTURES) {
    it(`names every rumour on ${file}`, () => {
      const img = load(file)
      const panel = readRumourPanel(img)
      expect(panel, 'panel found').not.toBeNull()
      const rated = rateRumourLines(panel.lines.map((l: { text: string }) => l.text))
      const read = panel.lines.map((l: { text: string }) => l.text).join(' | ')
      expect(rated.map(r => r.rumour?.name ?? null), read).toEqual(expected)
      // In drawn order, inside the panel.
      let prev = -1
      for (const l of panel.lines) {
        expect(l.rect.y).toBeGreaterThan(prev)
        prev = l.rect.y
        expect(l.rect.y).toBeGreaterThanOrEqual(panel.body.y)
        expect(l.rect.y + l.rect.height).toBeLessThanOrEqual(panel.body.y + panel.body.height)
      }
    })
  }

  it('stars Cold as ice (A+) over Nothing to drink and Stardrinker (A)', () => {
    const panel = readRumourPanel(load('rumours-3-consumes-centre.png'))
    const rated = rateRumourLines(panel.lines.map((l: { text: string }) => l.text))
    expect(rated.find(r => r.best)?.rumour?.name).toBe('Cold as ice')
  })

  it('names the rumour a charted island came from, by its tooltip\'s map name', () => {
    const img = load('map-tooltip-sloughed-gully.png')
    // The scan, two frames as the scanner runs it, cursor on the island's node.
    const opts = { cursor: { x: 1010, y: 250 }, stableSig: null, lastReadSig: null }
    const first = V.scanRuneshape({ ...img, data: img.data.slice() }, opts)
    expect(first.sig).toMatch(/^m:/)
    const second = V.scanRuneshape(img, { ...opts, stableSig: first.sig })
    expect(second.data?.kind).toBe('map')
    expect(matchRumourMap(second.data.title)?.rumour.name, second.data.title).toBe("It's Dry At Least")
    // Read once: the next frame leaves it alone.
    const third = V.scanRuneshape(img, { ...opts, stableSig: first.sig, lastReadSig: first.sig })
    expect(third.data).toBeUndefined()
  })

  it('reads an island\'s opened panel (the mouse elsewhere, blue icons all over the map)', () => {
    // Guy's screen at 1440p: Bleached Shoals clicked open, inventory up.
    const img = load('../screens/runeshape-island-panel-1440p.png')
    for (const cursor of [{ x: 2455, y: 135 }, { x: 684, y: 961 }, { x: 1130, y: 900 }]) {
      const opts = { cursor, stableSig: null, lastReadSig: null }
      const first = V.scanRuneshape({ ...img, data: img.data.slice() }, opts)
      const second = V.scanRuneshape({ ...img, data: img.data.slice() }, { ...opts, stableSig: first.sig })
      expect(second.data?.title, JSON.stringify(cursor)).toBe('Bleached Shoals')
    }
  })

  it('reads a tooltip\'s lines above the cursor (the carry key over a socketed rune)', () => {
    const lines: string[] = V.readTooltipText(load('map-tooltip-sloughed-gully.png'), { x: 820, y: 670 })
    expect(lines[0]).toBe('Sloughed Gully')
    expect(lines.join(' | ')).toContain('Verisium Remnants')
  })

  it('the whole-window scan takes the Uncharted Waters screen for rumours, not Combinations', () => {
    // A lone row of two boxes on this screen once passed for the Combinations
    // panel, so the rumours were never read (fake-game screen).
    const img = load('../screens/runeshape-rumours.png')
    const opts = { cursor: { x: 0, y: 0 }, stableSig: null, lastReadSig: null }
    const first = V.scanRuneshape({ ...img, data: img.data.slice() }, opts)
    expect(first.sig).toMatch(/^r:/)
    const second = V.scanRuneshape(img, { ...opts, stableSig: first.sig })
    expect(second.data?.kind).toBe('rumours')
  })

  it('reads no map name from a tooltip without a Biome line', () => {
    const img = load('rumours-3-consumes-centre.png')
    const g = V.findMapTooltip(img, { x: 700, y: 450 })
    if (g) expect(V.readMapTooltip(img, g, V.ocrLine)).toBeNull()
  })

  it('finds no rumour panel on the Combinations panel or a map tooltip', () => {
    for (const file of ['combos-1440p-1.png', 'combos-1080p-1.png', 'map-tooltip-sloughed-gully.png']) {
      expect(readRumourPanel(load(file)), file).toBeNull()
    }
  })
})
