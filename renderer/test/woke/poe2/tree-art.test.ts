// PoE 2 passive tree art from the game files (scripts/build-poe2-tree-art.mjs):
// every node the tree draws has its picture, the frames the drawing asks for
// exist, and the texture decoder reads the game's BC1 and BC7 blocks.
import { afterEach, describe, expect, it, vi } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import type { Poe2TreeFile } from '@/assets/data/poe2/passive-tree'
import { frameOf, iconSizeOf, loadMiddleArt, MIDDLES_KEPT } from '@/web/woke/pob-builds/poe2/tree-art'
import type { Poe2TreeArtFile } from '@/web/woke/pob-builds/poe2/tree-art'
import { FRAMES, cutRound, iconSizeOf as scriptIconSize, iconsOf, pack, readUiImages } from '../../../scripts/build-poe2-tree-art.mjs'
import { bcFormat, decodeBcDds } from '../../../scripts/dds-bc.mjs'

const PUBLIC = path.join(__dirname, '../../../public')
const tree = JSON.parse(fs.readFileSync(path.join(PUBLIC, 'data/poe2/passive-tree.json'), 'utf8')) as Poe2TreeFile
const art = JSON.parse(fs.readFileSync(path.join(PUBLIC, 'images/poe2-tree/art.json'), 'utf8')) as Poe2TreeArtFile

describe('PoE 2 tree art', () => {
  it('has an icon for every node the tree draws with one (rerun build-poe2-tree-art.mjs after a tree update)', () => {
    const missing = iconsOf(tree).filter(i => !art.sheets.icons.coords[i.key]).map(i => i.key)
    expect(missing).toEqual([])
    expect(Object.keys(art.sheets.icons.coords).length).toBeGreaterThan(700)
  })

  it('has the icons classes and ascendancies swap in (Abyssal Lich, Witch over Sorceress)', () => {
    const lich = tree.classes.flatMap(c => c.ascendancies).find(a => a.variantOf && a.overrides)!
    const [id, overrideId] = Object.entries(lich.overrides!)[0]
    const node = tree.nodes.find(n => n.id === Number(id))!
    const icon = tree.overrides[overrideId].icon
    expect(art.sheets.icons.coords[`${iconSizeOf({ ...node, icon })}:${icon}`]).toBeDefined()
  })

  it('draws the Lich phylactery as a jewel socket, not an ascendancy frame', () => {
    const socket = tree.nodes.find(n => n.asc && n.kind === 'jewel')!
    expect(frameOf(socket, false)).toBe('jewelOff')
  })

  it('has every frame the drawing asks for, on and off', () => {
    const asked = new Set<string>()
    for (const n of tree.nodes) for (const on of [true, false]) { const f = frameOf(n, on); if (f) asked.add(f) }
    for (const f of asked) {
      expect(art.sheets.frames.coords[f], f).toBeDefined()
      expect(art.frames[f], f).toBeDefined()
    }
    expect([...asked].sort()).toEqual(expect.arrayContaining(['ascLargeOn', 'ascSmallOff', 'ascStart', 'jewelOff', 'keystoneOn', 'notableOff', 'plusOn', 'smallOff']))
    expect(art.sheets.frames.coords.centre).toBeDefined()
    expect(Object.keys(FRAMES).every(k => art.sheets.frames.coords[k])).toBe(true)
  })

  it('keeps the game proportions: keystone frame > notable > small, in tree units', () => {
    expect(art.frames.keystoneOn[0]).toBeGreaterThan(art.frames.notableOn[0])
    expect(art.frames.notableOn[0]).toBeGreaterThan(art.frames.smallOn[0])
    expect(art.frames.notableOn[0]).toBe(152)
    expect(art.icons).toEqual({ small: 68, notable: 98, keystone: 136 })
  })

  it('every sheet it names is shipped', () => {
    for (const s of Object.values(art.sheets)) expect(fs.existsSync(path.join(PUBLIC, s.url)), s.url).toBe(true)
  })

  it('the app and the build script agree on icon sizes', () => {
    for (const n of tree.nodes) expect(iconSizeOf(n)).toBe(scriptIconSize(n))
  })

  it('reads attribute nodes as plus frames and ascendancy notables as large ascendancy frames', () => {
    const attr = tree.nodes.find(n => n.anyAttribute && !n.asc)!
    expect(frameOf(attr, false)).toBe('plusOff')
    const ascNotable = tree.nodes.find(n => n.asc && n.kind === 'notable')!
    expect(frameOf(ascNotable, true)).toBe('ascLargeOn')
    expect(frameOf(tree.nodes.find(n => n.kind === 'mastery')!, true)).toBeNull()
  })
})

describe('build helpers', () => {
  it('reads UIImages lines as crop boxes', () => {
    const ui = readUiImages('"Art/2DArt/UIImages/InGame/4K/X" "Art/Textures/X.dds" 8 8 353 353\r\n"bad line"')
    expect(ui.get('Art/2DArt/UIImages/InGame/4K/X')).toEqual({ file: 'Art/Textures/X.dds', x: 8, y: 8, w: 345, h: 345 })
    expect(ui.size).toBe(1)
  })

  it('cuts icons round: corners clear, middle kept', () => {
    const img = { width: 8, height: 8, data: new Uint8Array(8 * 8 * 4).fill(255) }
    cutRound(img)
    expect(img.data[3]).toBe(0)
    expect(img.data[(4 * 8 + 4) * 4 + 3]).toBe(255)
  })

  it('packs pictures without overlap', () => {
    const pic = (w: number, h: number) => ({ width: w, height: h, data: new Uint8Array(w * h * 4) })
    const sheet = pack([{ key: 'a', img: pic(10, 10) }, { key: 'b', img: pic(6, 12) }, { key: 'c', img: pic(10, 4) }], 16)
    const boxes = Object.values(sheet.coords) as Array<[number, number, number, number]>
    for (const [i, a] of boxes.entries()) {
      expect(a[0] + a[2]).toBeLessThanOrEqual(16)
      for (const b of boxes.slice(i + 1)) {
        const apart = a[0] + a[2] <= b[0] || b[0] + b[2] <= a[0] || a[1] + a[3] <= b[1] || b[1] + b[3] <= a[1]
        expect(apart).toBe(true)
      }
    }
  })
})

// A DDS header (DX10) around 4x4 block data.
function dds (dxgi: number, block: Buffer): Buffer {
  const head = Buffer.alloc(148)
  head.write('DDS ', 0, 'latin1')
  head.writeUInt32LE(4, 12)
  head.writeUInt32LE(4, 16)
  head.write('DX10', 84, 'latin1')
  head.writeUInt32LE(dxgi, 128)
  return Buffer.concat([head, block])
}

// Bits written low first, as BC7 reads them.
function bits (fields: Array<[number, number]>): Buffer {
  const out = Buffer.alloc(16)
  let pos = 0
  for (const [value, n] of fields) for (let i = 0; i < n; i++, pos++) if ((value >> i) & 1) out[pos >> 3] |= 1 << (pos & 7)
  return out
}

describe('BC texture decoder', () => {
  it('decodes a BC1 block: pure red with index 0, pure blue with index 1', () => {
    const block = Buffer.alloc(8)
    block.writeUInt16LE(0xf800, 0) // red
    block.writeUInt16LE(0x001f, 2) // blue
    block.writeUInt32LE(0b01, 4) // first pixel index 1, the rest 0
    const buf = dds(71, block)
    expect(bcFormat(buf)).toBe('bc1')
    const img = decodeBcDds(buf)
    expect([...img.data.subarray(0, 4)]).toEqual([0, 0, 255, 255])
    expect([...img.data.subarray(4, 8)]).toEqual([255, 0, 0, 255])
  })

  it('decodes a BC7 mode 6 block: index 0 is endpoint 0, index 15 endpoint 1 (a p-bit of 1 makes 0 read 1)', () => {
    // Mode 6: one subset, RGBA 7 bits + a p-bit per endpoint, 4-bit indices.
    const block = bits([
      [0b1000000, 7], // mode 6
      [127, 7], [0, 7], // R
      [0, 7], [127, 7], // G
      [0, 7], [0, 7], // B
      [127, 7], [127, 7], // A
      [1, 1], [1, 1], // p-bits
      [0, 3], // pixel 0 (anchor: 3 bits)
      [15, 4] // pixel 1
    ])
    const img = decodeBcDds(dds(98, block))
    expect([...img.data.subarray(0, 4)]).toEqual([255, 1, 1, 255])
    expect([...img.data.subarray(4, 8)]).toEqual([1, 255, 1, 255])
    expect([...img.data.subarray(8, 12)]).toEqual([255, 1, 1, 255])
  })

  it('refuses formats it does not decode', () => {
    expect(bcFormat(dds(28, Buffer.alloc(64)))).toBeNull()
    expect(() => decodeBcDds(dds(28, Buffer.alloc(64)))).toThrow()
  })
})

describe('middle pictures kept in memory', () => {
  afterEach(() => { vi.unstubAllGlobals() })

  it('keeps only the last few middle pictures (2.4 MB each decoded), most recently used first', async () => {
    // A stand-in Image that loads as soon as it's given a source.
    vi.stubGlobal('Image', class { onload: (() => void) | null = null; onerror: (() => void) | null = null; set src (_: string) { queueMicrotask(() => this.onload?.()) } })
    const url = (i: number) => `images/poe2-tree/middle/lru-test-${i}.jpg`
    const first = loadMiddleArt(url(0))
    const kept = [first, loadMiddleArt(url(1)), loadMiddleArt(url(2))]
    await Promise.all(kept)
    // Seen again: the same picture, and now the newest.
    expect(loadMiddleArt(url(0))).toBe(first)
    // A fourth pushes out the oldest unused one (1), not the one just seen (0).
    await loadMiddleArt(url(3))
    expect(loadMiddleArt(url(0))).toBe(first)
    expect(loadMiddleArt(url(1))).not.toBe(kept[1])
    expect(MIDDLES_KEPT).toBe(3)
  })
})
