// Every PoE 2 item has a picture. Items the trade site and poe.ninja have no
// art for take the game's own, read from its files and shipped with the app
// (scripts/build-poe2-game-art.mjs -> public/images/poe2-art, the line's
// localArt). PoE 1's data and art are untouched.
import { beforeAll, describe, expect, it } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'
import * as Data from '@/assets/data'
import { ITEM_BY_REF, ITEMS_ITERATOR } from '@/assets/data'
import { gameIcon } from '@/web/woke/ui/game-icons'
import { artPath } from '@/web/woke/loot-filter/base-families'
import { ART_URL, CELL_PX, MANIFEST, artUrlOf, ddsFor, decodeDds, encodePng, fit, resize, samePng } from '../../../scripts/build-poe2-game-art.mjs'
import { buildItems } from '../../../scripts/poe2-item-build.mjs'

const ROOT = path.join(__dirname, '../../..')
const PUBLIC = path.join(ROOT, 'public')
const ART_DIR = path.join(PUBLIC, 'images/poe2-art')
const read = (f: string) => fs.readFileSync(f, 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))
const poe2: Line[] = read(path.join(PUBLIC, 'data/poe2/en/items.ndjson'))
const poe1: Line[] = read(path.join(PUBLIC, 'data/en/items.ndjson'))
const NOT_FOUND = '%NOT_FOUND%'
const CDN = /^https:\/\/web\.poecdn\.com\/gen\/image\/[\w-]+\/[0-9a-f]+\/[\w.%-]+\.png$/

const pngSize = (file: string) => { const b = fs.readFileSync(file); return { sig: b.readUInt32BE(0), w: b.readUInt32BE(16), h: b.readUInt32BE(20) } }
type Line = { name: string, refName: string, namespace: string, icon: string, localArt?: string, w?: number, h?: number, unique?: { base: string } }
const ownArt = (l: Line) => (l.icon !== NOT_FOUND && l.icon) || l.localArt
const baseArt = (name: string) => poe2.some(b => b.namespace === 'ITEM' && b.refName === name && ownArt(b))

describe('PoE 2 item art: a rebuild', () => {
  it('knows its own picture packed another way, and a changed one', () => {
    const img = { width: 2, height: 2, data: new Uint8Array(16).map((_, i) => i * 9) }
    const png = encodePng(img)
    // The same rows, stored without squeezing.
    const at = png.indexOf('IDAT')
    const n = png.readUInt32BE(at - 4)
    const loose = zlib.deflateSync(zlib.inflateSync(png.subarray(at + 4, at + 4 + n)), { level: 0 })
    const size = Buffer.alloc(4); size.writeUInt32BE(loose.length)
    const other = Buffer.concat([png.subarray(0, at - 4), size, Buffer.from('IDAT'), loose, png.subarray(at + 4 + n)])
    expect(other.equals(png)).toBe(false)
    expect(samePng(png, other)).toBe(true)
    img.data[5]++
    expect(samePng(png, encodePng(img))).toBe(false)
  })
})

describe('PoE 2 item art: shipped data', () => {
  it('every base, gem and currency has art; a unique has its own or its base\'s', () => {
    const missing = poe2.filter(l => !ownArt(l) && !(l.namespace === 'UNIQUE' && l.unique?.base && baseArt(l.unique.base)))
    expect(missing.map(l => `${l.namespace}:${l.name}`)).toEqual([])
    // Only the trade site's placeholders and uniques the game has no picture of their own for lean on the base.
    const onBase = poe2.filter(l => !ownArt(l)).map(l => l.name)
    expect(onBase.filter(n => n !== 'INCOMPLETE').length).toBeLessThanOrEqual(5)
  })

  it('art is a CDN url or a shipped picture; local art only where the CDN has none', () => {
    for (const l of poe2) {
      expect(l.icon === NOT_FOUND || CDN.test(l.icon), l.name).toBe(true)
      if (l.localArt) expect(l.icon, l.name).toBe(NOT_FOUND)
    }
  })

  it('every shipped picture is a PNG at 47 px a cell, and every file is used', () => {
    const used = new Set<string>()
    for (const l of poe2.filter((l): l is Line & { localArt: string } => !!l.localArt)) {
      expect(l.localArt.startsWith(ART_URL), l.localArt).toBe(true)
      expect(l.localArt, l.name).toMatch(/^\/images\/poe2-art\/[\w/-]+(\.\d+x\d+)?\.png$/)
      const file = path.join(PUBLIC, l.localArt)
      expect(fs.existsSync(file), l.localArt).toBe(true)
      const { sig, w, h } = pngSize(file)
      expect(sig).toBe(0x89504e47)
      // Every line, not only the first: one picture serves only one item size.
      expect([w, h], l.name).toEqual([(l.w ?? 1) * CELL_PX, (l.h ?? 1) * CELL_PX])
      used.add(l.localArt)
    }
    const files: string[] = []
    const walk = (d: string) => {
      for (const e of fs.readdirSync(d, { withFileTypes: true })) {
        if (e.isDirectory()) walk(path.join(d, e.name))
        else if (path.join(d, e.name) !== path.join(ART_DIR, MANIFEST)) files.push(ART_URL + path.relative(ART_DIR, path.join(d, e.name)).split(path.sep).join('/'))
      }
    }
    walk(ART_DIR)
    expect(files.filter(f => !used.has(f))).toEqual([])
    expect(used.size).toBe(files.length)
    // The manifest the app checks localArt against lists exactly these.
    const manifest = JSON.parse(fs.readFileSync(path.join(ART_DIR, MANIFEST), 'utf8')) as string[]
    expect(manifest.map(f => ART_URL + f).sort()).toEqual([...used].sort())
  })

  it('PoE 1 is untouched: no local art in its data', () => {
    expect(poe1.length).toBeGreaterThan(1000)
    expect(poe1.filter(l => 'localArt' in l)).toEqual([])
  })
})

describe('PoE 2 item art: in the app', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init()
  })

  it('an item the CDN has no art for shows the game\'s (Shroud, 1.0 bases, uniques)', () => {
    const shroud = ITEM_BY_REF('GEM', 'Shroud')![0]
    expect(shroud.icon).toBe('/images/poe2-art/Gems/New/ShadowSmokeBombSkillGem.png')
    expect(gameIcon('Shroud', 'GEM')).toBe(shroud.icon)
    // Abyssus had only the game's picture until listings gave it a CDN url: its local one is dropped.
    expect(ITEM_BY_REF('UNIQUE', 'Abyssus')![0].icon).toMatch(/^https:\/\/web\.poecdn\.com\/.*Abyssus\.png$/)
    // Renamed in 1.0: the old name looks like the base it became.
    expect(ITEM_BY_REF('ITEM', 'Vampiric Blade')![0].icon).toBe(ITEM_BY_REF('ITEM', 'Sanctuary Sword')![0].icon)
    // One picture, two item sizes: each its own file, neither stretched.
    expect(ITEM_BY_REF('ITEM', 'Runic Fork')![0].icon).toBe('/images/poe2-art/Weapons/OneHandWeapons/Wands/Basetypes/Wand01.png')
    expect(ITEM_BY_REF('ITEM', 'Twisted Wand')![0].icon).toBe('/images/poe2-art/Weapons/OneHandWeapons/Wands/Basetypes/Wand01.1x3.png')
    // A listed item keeps its CDN url.
    expect(ITEM_BY_REF('ITEM', 'Divine Orb')![0].icon).toMatch(CDN)
  })

  it('no PoE 2 lookup is left without art', () => {
    const none = [...ITEMS_ITERATOR('')].filter(r => r.icon === NOT_FOUND).map(r => `${r.namespace}:${r.name}`)
    expect(none).toEqual([])
  })

  it('the loot filter reads a shipped picture\'s art path like a CDN one', () => {
    expect(artPath('/images/poe2-art/Weapons/OneHandWeapons/Daggers/Basetypes/Dagger03.png')).toBe('Weapons/OneHandWeapons/Daggers/Basetypes/Dagger03')
  })
})

describe('PoE 2 item art: the build', () => {
  // A 4x2 DDS, DX10 R8G8B8A8: left half opaque red, right half clear.
  function dds (dxgi = 28) {
    const head = Buffer.alloc(148)
    head.write('DDS ', 0, 'latin1'); head.writeUInt32LE(2, 12); head.writeUInt32LE(4, 16)
    head.write('DX10', 84, 'latin1'); head.writeUInt32LE(dxgi, 128)
    const px = Buffer.alloc(4 * 2 * 4)
    for (let y = 0; y < 2; y++) for (let x = 0; x < 2; x++) px.set([255, 0, 0, 255], (y * 4 + x) * 4)
    return Buffer.concat([head, px])
  }

  it('reads uncompressed DDS, refuses formats it can\'t read', () => {
    const img = decodeDds(dds())
    expect([img.width, img.height]).toEqual([4, 2])
    expect([...img.data.subarray(0, 4)]).toEqual([255, 0, 0, 255])
    expect([...decodeDds(dds(87)).data.subarray(0, 4)]).toEqual([0, 0, 255, 255])
    expect(() => decodeDds(dds(98))).toThrow(/not handled/)
    expect(() => decodeDds(Buffer.from('nope'))).toThrow()
  })

  it('fits a picture into another item size without stretching it', () => {
    // 4x2 into 2x2: 2x1 (red, clear) at the top row (centred: (2-1)>>1 = 0), the rest clear.
    const out = fit(decodeDds(dds()), 2, 2)
    expect([out.width, out.height]).toEqual([2, 2])
    expect([...out.data]).toEqual([255, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
    expect(artUrlOf('Art/2DItems/Wands/Wand01.dds', '1x3')).toBe('/images/poe2-art/Wands/Wand01.1x3.png')
    expect(artUrlOf("Art/2DItems/Odd Name's.dds")).toBe('/images/poe2-art/Odd_Name_s.png')
  })

  it('scales by area without darkening edges, and writes a valid PNG', () => {
    const small = resize(decodeDds(dds()), 2, 1)
    // Red pixel stays pure red; the clear one stays clear.
    expect([...small.data]).toEqual([255, 0, 0, 255, 0, 0, 0, 0])
    const half = resize(decodeDds(dds()), 1, 1)
    expect([...half.data]).toEqual([255, 0, 0, 128])
    const png = encodePng(small)
    expect(png.readUInt32BE(0)).toBe(0x89504e47)
    expect([png.readUInt32BE(16), png.readUInt32BE(20)]).toEqual([2, 1])
  })

  it('finds a line\'s picture: base by name, old name by its new one, unique by stash layout (not alternate art)', () => {
    const visuals = [{ DDSFile: 'Art/2DItems/A.dds' }, { DDSFile: 'Art/2DItems/U.dds' }, { DDSFile: 'Art/2DItems/Ualt.dds' }]
    const lines = [
      { name: 'Base A', refName: 'Base A', namespace: 'ITEM', icon: NOT_FOUND },
      { name: 'Old A', refName: 'Old A', namespace: 'ITEM', icon: NOT_FOUND },
      { name: 'Uni', refName: 'Uni', namespace: 'UNIQUE', icon: NOT_FOUND },
      { name: 'Listed', refName: 'Base A', namespace: 'ITEM', icon: 'https://web.poecdn.com/x.png' },
      { name: 'Gone', refName: 'Gone', namespace: 'ITEM', icon: NOT_FOUND }
    ]
    const got = ddsFor(lines, {
      bases: [{ Name: 'Base A', ItemVisualIdentity: 0 }],
      visuals,
      stashLayout: [{ WordsKey: 0, ItemVisualIdentityKey: 2, IsAlternateArt: true }, { WordsKey: 0, ItemVisualIdentityKey: 1, IsAlternateArt: false }],
      words: [{ Text: 'Uni', Text2: '' }],
      renamed: { 'Old A': 'Base A' }
    })
    expect([...got]).toEqual([[0, 'Art/2DItems/A.dds'], [1, 'Art/2DItems/A.dds'], [2, 'Art/2DItems/U.dds']])
    expect(artUrlOf('Art/2DItems/Gems/New/Foo.dds')).toBe('/images/poe2-art/Gems/New/Foo.png')
  })

  it('a data rebuild keeps local art only while the item has no CDN art', () => {
    const src = (prev: object[]) => (buildItems as (s: unknown) => Line[])({ tradeItems: [['currency', '', 'Novel Orb']], tradeStatic: [], baseItems: { x: { id: 'x', name: 'Novel Orb', item_class: 'StackableCurrency', tags: [], inventory_width: 1, inventory_height: 1 } }, itemClasses: { StackableCurrency: { category_id: 'Currency' } }, augments: {}, stats: [], prev })
    const kept = src([{ name: 'Novel Orb', refName: 'Novel Orb', namespace: 'ITEM', icon: NOT_FOUND, localArt: '/images/poe2-art/Currency/Novel.png' }])
    expect(kept.find(i => i.name === 'Novel Orb')?.localArt).toBe('/images/poe2-art/Currency/Novel.png')
    const listed = src([{ name: 'Novel Orb', refName: 'Novel Orb', namespace: 'ITEM', icon: 'https://web.poecdn.com/gen/image/a/1/b.png', localArt: '/images/poe2-art/Currency/Novel.png' }])
    expect(listed.find(i => i.name === 'Novel Orb')?.localArt).toBeUndefined()
  })
})
