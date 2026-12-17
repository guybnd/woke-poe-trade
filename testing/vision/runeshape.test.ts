// Runeshape Combinations panel (PoE 2): finding each row's text line and rune
// icon cells, which cells are gilded, and hashing the gilded glyphs. Plain
// pixel maths, so it needs no OCR files.
//
// The fixtures are RuneTracker's own captures of the panel's capture box
// (tests/fixtures/runeicons), and every expectation here is ported from its
// fixture tests: Rune1080pFixtureTests, RuneIconFingerprinterFixtureTests,
// RuneNarrowRowFixtureTests, RuneTwoGildedRowFixtureTests and the key counts
// in RuneMarkerFixtureTests. Checks that went through RuneTracker's
// combination table (naming a rune) are kept as their structural half: the
// key sits at the cell index the table names.
import { describe, it, expect } from 'vitest'
import fs from 'fs'
import path from 'path'
import { decodePng } from '../fake-host/png'
import {
  detectTextRows, detectCells, extractRowKeys, readCombinationRows, combinationsRegion,
  seedHashToHex, hamming
} from '../../main/src/woke/runeshape-vision'
import type { BgraImage, IconCell, RuneKey, Rect } from '../../main/src/woke/runeshape-vision'

const DIR = path.resolve(__dirname, '../fixtures/runeshape')

// A capture as the app gets it on Windows: BGRA.
function load (file: string): BgraImage {
  const img = decodePng(fs.readFileSync(path.join(DIR, file)))
  const data = new Uint8Array(img.width * img.height * 4)
  for (let i = 0; i < data.length; i += 4) {
    data[i] = img.data[i + 2]
    data[i + 1] = img.data[i + 1]
    data[i + 2] = img.data[i]
    data[i + 3] = 255
  }
  return { width: img.width, height: img.height, data }
}

interface Row { y: number, height: number, cells: IconCell[], keys: RuneKey[] }

// The chain the C# tests run: text rows, then each row searched between its
// neighbours' text lines.
function readRows (img: BgraImage): Row[] {
  const rows = detectTextRows(img)
  return rows.map((r, i) => {
    const searchTop = i === 0 ? 0 : rows[i - 1].y + rows[i - 1].height
    const searchBottom = i === rows.length - 1 ? img.height : rows[i + 1].y
    return {
      ...r,
      cells: detectCells(img, searchTop, searchBottom, r.y, r.height),
      keys: extractRowKeys(img, searchTop, searchBottom, r.y, r.height)
    }
  })
}

function state (c: IconCell) {
  return c.gilded ? 'GILDED' : c.ambiguous ? 'ambig' : 'plain'
}

function dump (name: string, rows: Row[]) {
  const lines = [name]
  rows.forEach((r, i) => {
    lines.push(`row ${i}: text y=${r.y} h=${r.height}, ${r.cells.length} cell(s)`)
    r.cells.forEach((c, j) => lines.push(`    [${j}] ${state(c)} ${c.rect.x},${c.rect.y} ${c.rect.width}x${c.rect.height} ring=${c.ring.toFixed(3)}`))
    for (const k of r.keys) lines.push(`    key cell ${k.cellIndex}/${k.cellCount} ${k.hash} hue ${k.hue}`)
  })
  console.log(lines.join('\n'))
}

const lowerMedian = (v: number[]) => [...v].sort((a, b) => a - b)[(v.length - 1) >> 1]

// Margins every RuneTracker fixture test holds the rings to.
const MIN_GILDED_RING = 0.20
const MAX_PLAIN_RING = 0.08
const SAME_RUNE_MAX_HAMMING = 8
const DIFFERENT_RUNE_MIN_HAMMING = 16

describe('runeshape: 1920x1080 (Rune1080pFixtureTests)', () => {
  // Four "Nx Divine Orb" rows of 9, 6, 5 and 4 icons, ~34px cells; the
  // gilded rune is the third cell in every row, and the nine-icon row has a
  // second one in its seventh.
  const truth = [
    { icons: 9, gilded: [2, 6] },
    { icons: 6, gilded: [2] },
    { icons: 5, gilded: [2] },
    { icons: 4, gilded: [2] }
  ]

  it('segments the unclipped rows exactly and keeps gilded and plain rings apart', () => {
    const rows = readRows(load('combos-1080p-1.png'))
    dump('combos-1080p-1', rows)
    expect(rows.length).toBe(truth.length)

    const gildedRings: number[] = []
    const plainRings: number[] = []
    const failures: string[] = []
    rows.forEach((row, i) => {
      const { icons, gilded } = truth[i]
      // Row 0 is clipped by the top of the capture box and comes back as 8
      // cells from x=35 in RuneTracker too. Its weaker bar there is "nothing
      // in it is misnamed", which needs the combination table: not ported.
      if (i === 0 && row.cells.length !== icons) return

      if (row.cells.length !== icons) failures.push(`row ${i}: ${row.cells.length} cells, expected ${icons}`)
      row.cells.forEach((cell, j) => {
        if (gilded.includes(j)) {
          if (!cell.gilded) failures.push(`row ${i} cell ${j}: expected gilded, was ${state(cell)}`)
          gildedRings.push(cell.ring)
        } else {
          if (cell.gilded || cell.ambiguous) failures.push(`row ${i} cell ${j}: expected plain, was ${state(cell)}`)
          plainRings.push(cell.ring)
        }
      })
      if (row.keys.length !== gilded.length) failures.push(`row ${i}: ${row.keys.length} gilded keys, expected ${gilded.length}`)
      // The table names Power (cell 3) and Toxic (cell 7) by index and count.
      for (const k of row.keys) {
        if (!gilded.includes(k.cellIndex) || k.cellCount !== icons) failures.push(`row ${i}: key at cell ${k.cellIndex}/${k.cellCount}`)
      }
      // 1080p cells are ~34px, not the 45 of 1440p.
      const plainHeights = row.cells.filter(c => !c.gilded).map(c => c.rect.height)
      const height = plainHeights.length ? Math.max(...plainHeights) : 0
      if (row.cells.length > 0 && (height < 28 || height > 42)) failures.push(`row ${i}: icon height ${height} is not a plausible 1080p cell`)
    })

    expect(failures).toEqual([])
    expect(gildedRings.length).toBe(3)
    expect(Math.min(...gildedRings)).toBeGreaterThanOrEqual(MIN_GILDED_RING)
    expect(Math.max(...plainRings)).toBeLessThanOrEqual(MAX_PLAIN_RING)
    expect(Math.min(...gildedRings)).toBeGreaterThan(Math.max(...plainRings))
  })
})

describe('runeshape: 2560x1440 capture 1 (RuneIconFingerprinterFixtureTests)', () => {
  // Rows of 6, 6, 6, 4, 4, 4 icons, one gilded rune each, third cell. Four
  // distinct gilded runes: row 0 alone, rows 1 and 3, rows 2 and 4, row 5.
  const iconCounts = [6, 6, 6, 4, 4, 4]
  const gildedIndex = 2
  const runeGroups = [[0], [1, 3], [2, 4], [5]]

  it('isolates exactly one gilded cell per row, with no ring overlap', () => {
    const rows = readRows(load('combos-1440p-1.png'))
    dump('combos-1440p-1', rows)
    expect(rows.length).toBe(iconCounts.length)

    const gildedRings: number[] = []
    const plainRings: number[] = []
    const failures: string[] = []
    rows.forEach((row, i) => {
      if (row.cells.length !== iconCounts[i]) failures.push(`row ${i}: expected ${iconCounts[i]} cells, got ${row.cells.length}`)
      row.cells.forEach((cell, j) => {
        const should = j === gildedIndex;
        (should ? gildedRings : plainRings).push(cell.ring)
        if (cell.gilded !== should || (!should && cell.ambiguous)) failures.push(`row ${i} cell ${j}: ${state(cell)}, expected gilded=${should}`)
      })
      if (row.keys.length !== 1) failures.push(`row ${i}: expected exactly 1 gilded key, got ${row.keys.length}`)
    })
    expect(failures).toEqual([])
    expect(Math.min(...gildedRings)).toBeGreaterThan(Math.max(...plainRings))
    expect(Math.min(...gildedRings)).toBeGreaterThanOrEqual(MIN_GILDED_RING)
    expect(Math.max(...plainRings)).toBeLessThanOrEqual(MAX_PLAIN_RING)

    // The same rune hashes the same in every row; different runes don't.
    // Hue isn't compared: RuneTracker measures the same rune either side of
    // the colour threshold in rows 1 and 3 (RUNE-16).
    const keys = rows.map(r => r.keys[0])
    for (const group of runeGroups) {
      for (let a = 0; a < group.length; a++) {
        for (let b = a + 1; b < group.length; b++) {
          const d = hamming(keys[group[a]].hash, keys[group[b]].hash)
          expect(d, `rows ${group[a]} and ${group[b]} show the same rune`).toBeLessThanOrEqual(SAME_RUNE_MAX_HAMMING)
        }
      }
    }
    for (let ga = 0; ga < runeGroups.length; ga++) {
      for (let gb = ga + 1; gb < runeGroups.length; gb++) {
        const d = hamming(keys[runeGroups[ga][0]].hash, keys[runeGroups[gb][0]].hash)
        expect(d, `rows ${runeGroups[ga][0]} and ${runeGroups[gb][0]} show different runes`).toBeGreaterThanOrEqual(DIFFERENT_RUNE_MIN_HAMMING)
      }
    }
  })

  it('gives six keys with real cell boxes (RuneMarkerFixtureTests)', () => {
    const keys = readRows(load('combos-1440p-1.png')).flatMap(r => r.keys)
    expect(keys.length).toBe(6)
    for (const k of keys) {
      expect(k.rect.width).toBeGreaterThan(30)
      expect(k.rect.height).toBeGreaterThan(30)
    }
  })
})

describe('runeshape: 2560x1440 capture 2, two-icon rows (RuneNarrowRowFixtureTests)', () => {
  // Rows of 5, 5, 2, 2, 2 icons with the gilded rune first in every row; row
  // 3 is hovered (the whole row washed gold).
  const iconCounts = [5, 5, 2, 2, 2]

  it('finds every row\'s gilded rune, two-icon rows included', () => {
    const rows = readRows(load('combos-1440p-2.png'))
    dump('combos-1440p-2', rows)
    expect(rows.length).toBe(iconCounts.length)

    const gildedRings: number[] = []
    const plainRings: number[] = []
    const failures: string[] = []
    rows.forEach((row, i) => {
      if (row.cells.length !== iconCounts[i]) failures.push(`row ${i}: ${row.cells.length} cells, expected ${iconCounts[i]}`)
      row.cells.forEach((cell, j) => {
        if (j === 0) {
          if (!cell.gilded) failures.push(`row ${i} cell ${j}: expected gilded, was ${state(cell)}`)
          gildedRings.push(cell.ring)
        } else {
          if (cell.gilded) failures.push(`row ${i} cell ${j}: expected plain, was gilded`)
          plainRings.push(cell.ring)
        }
      })
      // Not the half-height band the old ink-run vote settled on (29-41).
      const height = row.cells.length ? Math.max(...row.cells.map(c => c.rect.height)) : 0
      if (row.cells.length > 0 && (height < 38 || height > 60)) failures.push(`row ${i}: icon height ${height} is not a plausible cell`)
    })
    expect(failures).toEqual([])
    expect(gildedRings.length).toBe(iconCounts.length)
    expect(Math.min(...gildedRings)).toBeGreaterThanOrEqual(MIN_GILDED_RING)
    expect(Math.max(...plainRings)).toBeLessThanOrEqual(MAX_PLAIN_RING)
    expect(Math.min(...gildedRings)).toBeGreaterThan(Math.max(...plainRings))
  })

  // A row could adopt the row below's icons; both would then mark the same
  // cells. RuneTracker notes neither fixture reproduces it: a guard only.
  for (const file of ['combos-1440p-1.png', 'combos-1440p-2.png']) {
    it(`no two rows claim the same icons: ${file}`, () => {
      const claimed: Array<{ row: number, r: Rect }> = []
      readRows(load(file)).forEach((row, i) => row.cells.forEach(c => claimed.push({ row: i, r: c.rect })))
      const overlaps: string[] = []
      for (let a = 0; a < claimed.length; a++) {
        for (let b = a + 1; b < claimed.length; b++) {
          if (claimed[a].row === claimed[b].row) continue
          const A = claimed[a].r
          const B = claimed[b].r
          const iw = Math.min(A.x + A.width, B.x + B.width) - Math.max(A.x, B.x)
          const ih = Math.min(A.y + A.height, B.y + B.height) - Math.max(A.y, B.y)
          if (iw <= 0 || ih <= 0) continue
          // Gilded frames widened past the shared extent can brush by a pixel.
          const share = (iw * ih) / Math.min(A.width * A.height, B.width * B.height)
          if (share > 0.25) overlaps.push(`row ${claimed[a].row} and row ${claimed[b].row} share ${Math.round(share * 100)}%`)
        }
      }
      expect(overlaps).toEqual([])
    })
  }
})

describe('runeshape: 2560x1440 capture 6, two gilded runes a row (RuneTwoGildedRowFixtureTests)', () => {
  // Rows of 6, 6, 6, 6, 6, 6, 4 icons; the gilded rune is second in every
  // row, and the six-icon rows carry a second (purple glyph) one in the sixth
  // cell. The cells' dark bevel line sits at these y, bands 45px tall.
  const iconCounts = [6, 6, 6, 6, 6, 6, 4]
  const bevelLines = [45, 153, 261, 369, 477, 585, 693]

  it('finds both gilded runes in every row, bands on the bevel line', () => {
    const rows = readRows(load('combos-1440p-6.png'))
    dump('combos-1440p-6', rows)
    expect(rows.length).toBe(iconCounts.length)

    const gildedRings: number[] = []
    const plainRings: number[] = []
    const failures: string[] = []
    rows.forEach((row, i) => {
      if (row.cells.length !== iconCounts[i]) failures.push(`row ${i}: ${row.cells.length} cells, expected ${iconCounts[i]}`)
      const hasSecond = iconCounts[i] > 5
      row.cells.forEach((cell, j) => {
        const should = j === 1 || (hasSecond && j === 5)
        if (should) {
          if (!cell.gilded) failures.push(`row ${i} cell ${j}: expected gilded, was ${state(cell)}`)
          gildedRings.push(cell.ring)
        } else {
          if (cell.gilded || cell.ambiguous) failures.push(`row ${i} cell ${j}: expected plain, was ${state(cell)}`)
          plainRings.push(cell.ring)
        }
      })

      // Judged on the undecorated plain cells (index 2 on): gilded frames and
      // the first cell's blue frame sit outside the shared extent by design.
      const undecorated = row.cells.slice(2).filter(c => !c.gilded && !c.ambiguous)
      if (undecorated.length > 0) {
        const bottom = lowerMedian(undecorated.map(c => c.rect.y + c.rect.height - 1))
        const h = lowerMedian(undecorated.map(c => c.rect.height))
        const w = lowerMedian(undecorated.map(c => c.rect.width))
        if (Math.abs(bottom - bevelLines[i]) > 1) failures.push(`row ${i}: band ends at ${bottom}, bevel line is at ${bevelLines[i]}`)
        if (Math.abs(h - w) > 1) failures.push(`row ${i}: plain cells are ${w}x${h}, not square`)
      }

      const expectedKeys = hasSecond ? 2 : 1
      if (row.keys.length !== expectedKeys) failures.push(`row ${i}: ${row.keys.length} gilded keys, expected ${expectedKeys}`)
      if (row.keys.length === 2) {
        const d = hamming(row.keys[0].hash, row.keys[1].hash)
        if (d < DIFFERENT_RUNE_MIN_HAMMING) failures.push(`row ${i}: its two gilded runes hash only ${d} bits apart`)
      }
    })
    expect(failures).toEqual([])
    expect(gildedRings.length).toBe(13)
    expect(Math.min(...gildedRings)).toBeGreaterThanOrEqual(MIN_GILDED_RING)
    expect(Math.max(...plainRings)).toBeLessThanOrEqual(MAX_PLAIN_RING)
    expect(Math.min(...gildedRings)).toBeGreaterThan(Math.max(...plainRings))
  })
})

describe('runeshape: readCombinationRows', () => {
  // RuneTracker has no truth for captures 3-5 (diagnostics only), so these
  // only check the whole-panel read agrees with the step-by-step one and
  // gives each row a text box inside the image.
  for (const file of fs.readdirSync(DIR).filter(f => f.startsWith('combos-'))) {
    it(file, () => {
      const img = load(file)
      const rows = readCombinationRows(img)
      const steps = readRows(img)
      expect(rows.length).toBe(steps.length)
      rows.forEach((row, i) => {
        expect(row.cells).toEqual(steps[i].cells)
        expect(row.keys).toEqual(steps[i].keys)
        const t = row.text
        expect(t.x).toBeGreaterThanOrEqual(0)
        expect(t.width).toBeGreaterThan(0)
        expect(t.x + t.width).toBeLessThanOrEqual(img.width)
        expect(t.y).toBe(steps[i].y)
        // Text right of the icons when it shares their line.
        const last = row.cells[row.cells.length - 1]
        if (last && last.rect.y < t.y + t.height && last.rect.y + last.rect.height > t.y) {
          expect(t.x).toBeGreaterThanOrEqual(last.rect.x + last.rect.width)
        }
      })
    })
  }
})

describe('runeshape: helpers', () => {
  it('capture box matches RuneTracker\'s profiles', () => {
    expect(combinationsRegion(1920, 1080)).toEqual({ x: 52, y: 154, width: 497, height: 536 })
    expect(combinationsRegion(2560, 1440)).toEqual({ x: 69, y: 205, width: 663, height: 715 })
    expect(combinationsRegion(3440, 1440)).toEqual({ x: 69, y: 205, width: 663, height: 715 })
    expect(combinationsRegion(1600, 900)).toEqual({ x: 43, y: 128, width: 414, height: 447 })
    expect(combinationsRegion(3840, 2160)).toEqual({ x: 104, y: 308, width: 994, height: 1072 })
  })

  it('reads seed hashes as unsigned 64-bit, negatives as two\'s complement', () => {
    expect(seedHashToHex('17790598031390427477')).toBe(17790598031390427477n.toString(16).padStart(16, '0'))
    expect(seedHashToHex('-1')).toBe('ffffffffffffffff')
    expect(seedHashToHex('-2')).toBe('fffffffffffffffe')
    expect(seedHashToHex('1')).toBe('0000000000000001')
    expect(hamming('ffffffffffffffff', '0000000000000000')).toBe(64)
    expect(hamming('00000000000000f0', '0000000000000010')).toBe(3)
  })
})
