// The Market window's Map tab (WOKEPOET-913): a squarified treemap of the
// market, tiles sized by traded value and coloured by the 24h move.
// PoE 1: the recorded dense prices + poe.ninja's real Scarab exchange overview.
// PoE 2: poe.ninja's real PoE 2 Currency and Runes replies (testing/fixtures/poe2-ninja).
import { afterAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { fixture } from '../helpers/game-data'
import {
  CHANGE_CLAMP, changeTone, exchangeVolumes, listedValues, mapTiles, MAX_ITEM_TILES, poe1MapItems, poe2MapItems,
  readDenseRows, squarify, tileBackground, weightedChange, type MapItem
} from '@/web/woke/market/market-map'
import { exchangeBlock } from '@/web/background/poe2/ninja'
import { namespaceForType, slugForType } from '@/web/woke/market/types'
import type { DenseChunk } from '@/web/woke/market/parse'

const box = { x: 0, y: 0, w: 600, h: 300 }
const area = (r: { w: number, h: number }) => r.w * r.h

describe('squarified treemap', () => {
  it('gives each value its share of the box, biggest first, with no overlap or gap', () => {
    const values = [6, 6, 4, 3, 2, 2, 1]
    const out = squarify(values, v => v, box)
    expect(out.map(r => r.item)).toEqual([6, 6, 4, 3, 2, 2, 1])
    const total = values.reduce((n, v) => n + v, 0)
    for (const r of out) expect(area(r)).toBeCloseTo(r.item / total * box.w * box.h, 6)
    // Inside the box, and the areas add up to it: no gap, no overlap.
    for (const r of out) {
      expect(r.x).toBeGreaterThanOrEqual(-1e-9)
      expect(r.y).toBeGreaterThanOrEqual(-1e-9)
      expect(r.x + r.w).toBeLessThanOrEqual(box.w + 1e-6)
      expect(r.y + r.h).toBeLessThanOrEqual(box.h + 1e-6)
    }
    expect(out.reduce((n, r) => n + area(r), 0)).toBeCloseTo(box.w * box.h, 6)
    for (let i = 0; i < out.length; i++) {
      for (let j = i + 1; j < out.length; j++) {
        const a = out[i]
        const b = out[j]
        const ox = Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x)
        const oy = Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y)
        expect(ox > 1e-6 && oy > 1e-6).toBe(false)
      }
    }
  })

  it('keeps tiles near square (the classic 6,6,4,3,2,2,1 example)', () => {
    const out = squarify([6, 6, 4, 3, 2, 2, 1], v => v, { x: 0, y: 0, w: 6, h: 4 })
    const worst = Math.max(...out.map(r => Math.max(r.w / r.h, r.h / r.w)))
    // Slicing 7 values into strips would give ratios over 10; squarified stays under 3.
    expect(worst).toBeLessThan(3)
    // The first two share the short side, as in the paper.
    expect(out[0]).toMatchObject({ x: 0, y: 0 })
    expect(out[0].w).toBeCloseTo(3, 6)
    expect(out[1].w).toBeCloseTo(3, 6)
  })

  it('leaves out zero, negative and broken values, and an empty box', () => {
    expect(squarify([0, -1, NaN, Infinity], v => v, box)).toEqual([])
    expect(squarify([1, 2], v => v, { x: 0, y: 0, w: 0, h: 100 })).toEqual([])
    const one = squarify([5], v => v, box)
    expect(one).toEqual([{ item: 5, ...box }])
  })
})

describe('colour scale', () => {
  it('runs red to neutral to green, full colour at ±20%', () => {
    expect(CHANGE_CLAMP).toBe(20)
    expect(changeTone(null)).toEqual({ tone: 'flat', strength: 0 })
    expect(changeTone(0)).toEqual({ tone: 'flat', strength: 0 })
    expect(changeTone(10)).toEqual({ tone: 'up', strength: 0.5 })
    expect(changeTone(-5)).toEqual({ tone: 'down', strength: 0.25 })
    // Clamped: a 60% jump is no greener than 20%.
    expect(changeTone(60)).toEqual({ tone: 'up', strength: 1 })
    expect(changeTone(-20)).toEqual({ tone: 'down', strength: 1 })
    expect(changeTone(NaN)).toEqual({ tone: 'flat', strength: 0 })
  })

  it('mixes the theme\'s own up and down colours into the tile ground', () => {
    expect(tileBackground(null)).toBe('var(--w-panel-3)')
    expect(tileBackground(20)).toBe('color-mix(in srgb, var(--w-up) 55%, var(--w-panel-3))')
    expect(tileBackground(-40)).toBe('color-mix(in srgb, var(--w-down) 55%, var(--w-panel-3))')
    const half = tileBackground(-10)
    expect(half).toContain('var(--w-down) 28%')
  })
})

describe('tiles', () => {
  const item = (name: string, traded: number, change: number | null, type = 'Currency'): MapItem =>
    ({ type, name, variant: '', chaos: 1, traded, change, basis: 'traded' })

  it('gives big items their own tile and folds small ones into their category', () => {
    const items = [
      item('Divine Orb', 5000, 3),
      item('Chaos Orb', 3000, -9),
      item('The Apothecary', 10, 10, 'DivinationCard'),
      item('The Doctor', 30, -10, 'DivinationCard'),
      item('Rain of Chaos', 0, 5, 'DivinationCard')
    ]
    const tiles = mapTiles(items)
    expect(tiles.map(t => t.kind === 'item' ? t.item.name : t.label)).toEqual(['Divine Orb', 'Chaos Orb', 'Divination Cards'])
    const cards = tiles[2]
    expect(cards).toMatchObject({ kind: 'category', type: 'DivinationCard', count: 2, value: 40 })
    // Weighted by what trades: (10×10 + 30×-10) / 40.
    expect(cards.change).toBeCloseTo(-5, 6)
  })

  it('caps the item tiles', () => {
    const items = Array.from({ length: MAX_ITEM_TILES + 10 }, (_, i) => item(`Orb ${i}`, 100, null))
    const tiles = mapTiles(items)
    expect(tiles.filter(t => t.kind === 'item')).toHaveLength(MAX_ITEM_TILES)
    expect(tiles.find(t => t.kind === 'category')).toMatchObject({ count: 10, change: null })
  })

  it('weighs no change where none is known', () => {
    expect(weightedChange([item('a', 10, null)])).toBeNull()
    expect(weightedChange([item('a', 10, null), item('b', 5, 4)])).toBe(4)
  })
})

// The recorded dense download, split as background/Prices.ts keeps it.
function poe1Chunks (): DenseChunk[] {
  const dense = JSON.parse(fixture('http/poe.ninja/poe1/api/economy/current/dense/overviews.json'))
  return [...dense.currencyOverviews, ...dense.itemOverviews].map((o: { type: string, lines: unknown[] }) =>
    ({ ns: namespaceForType(o.type), url: slugForType(o.type), lines: JSON.stringify({ type: o.type, lines: o.lines }) }))
}

describe('PoE 1: prices from the download, volume from poe.ninja\'s exchange', () => {
  it('reads chaos traded a day from a real exchange overview', () => {
    const feed = JSON.parse(fixture('http/poe.ninja/poe1/api/economy/exchange/current/overview.json'))
    const vol = exchangeVolumes(feed)!
    expect(vol.get('Ambush Scarab of Containment')).toBe(6338)
    expect(vol.size).toBeGreaterThan(50)
    // Not in chaos: a changed format, nothing read.
    expect(exchangeVolumes({ ...feed, core: { ...feed.core, primary: 'divine' } })).toBeNull()
  })

  it('joins volumes to the download by category and name, with the 24h change', () => {
    const rows = readDenseRows(poe1Chunks())
    expect(rows.some(r => r.vol != null)).toBe(false)
    const feed = JSON.parse(fixture('http/poe.ninja/poe1/api/economy/exchange/current/overview.json'))
    const items = poe1MapItems(rows, new Map([
      ['Scarab', { basis: 'traded' as const, byName: exchangeVolumes(feed)! }],
      // The same feed answered for Currency (as the fake app does) matches nothing there.
      ['Currency', { basis: 'traded' as const, byName: exchangeVolumes(feed)! }]
    ]))
    expect(items.every(i => i.type === 'Scarab')).toBe(true)
    const containment = items.find(i => i.name === 'Ambush Scarab of Containment')!
    // The download's price, poe.ninja's volume.
    expect(containment).toMatchObject({ chaos: 8, traded: 6338, basis: 'traded' })
    // poe.ninja's line [.., 30, 40]: 1.40 / 1.30 - 1.
    const cloister = items.find(i => i.name === 'Divination Scarab of The Cloister')!
    expect(cloister.change).toBeCloseTo((1.4 / 1.3 - 1) * 100, 6)
    // The most traded scarab is the first, biggest tile.
    const top = [...items].sort((a, b) => b.traded - a.traded)[0]
    const tiles = mapTiles(items)
    expect(tiles[0]).toMatchObject({ kind: 'item', key: `Scarab\u0000${top.name}\u0000` })
  })

  it('sizes uniques by listings × price, plain versions only', () => {
    const page = {
      lines: [
        { name: 'Mageblood', detailsId: 'mageblood-heavy-belt', listingCount: 40, chaosValue: 30000 },
        { name: 'Mageblood', detailsId: 'mageblood-heavy-belt-relic', listingCount: 2, chaosValue: 90000 },
        { name: "Kaom's Heart", detailsId: 'kaoms-heart-glorious-plate-6l', listingCount: 9, chaosValue: 400 },
        { name: 'Tabula Rasa', detailsId: 'tabula-rasa-simple-robe', listingCount: 0, chaosValue: 5 }
      ]
    }
    expect([...listedValues(page)]).toEqual([['Mageblood', 1200000]])
  })
})

describe('PoE 2: volume comes with the prices', () => {
  afterAll(() => Data.useGameData('poe1'))

  it('reads the traded volume of real PoE 2 exchange rows, in chaos', () => {
    Data.useGameData('poe2')
    const currency = JSON.parse(fixture('poe2-ninja/Currency.json'))
    const chunks: DenseChunk[] = ['Currency', 'Runes'].map(type => {
      const block = exchangeBlock(type, JSON.parse(fixture(`poe2-ninja/${type}.json`)))!
      return { ns: namespaceForType(type), url: slugForType(type), lines: block }
    })
    const rows = readDenseRows(chunks)
    expect(rows.some(r => r.vol != null && r.vol > 0)).toBe(true)
    const items = poe2MapItems(rows)
    expect(items.length).toBeGreaterThan(10)
    expect(items.some(i => i.type === 'Runes')).toBe(true)
    // vol is in divines; the map's size is chaos traded.
    const divine = currency.core.rates.chaos as number
    const exalted = currency.items.find((i: { name: string }) => i.name === 'Exalted Orb')
    const line = currency.lines.find((l: { id: string }) => l.id === exalted.id)
    const ex = items.find(i => i.name === 'Exalted Orb')!
    expect(ex.traded).toBeCloseTo(Number(line.volumePrimaryValue.toPrecision(4)) * divine, 3)
    expect(ex.basis).toBe('traded')
    // A row with no volume (the Divine Orb is the unit) gets no tile.
    expect(mapTiles(items).length).toBeGreaterThan(0)
  })

  it('shows nothing without a Divine Orb price to turn divines into chaos', () => {
    expect(poe2MapItems([{ type: 'Runes', name: 'Iron Rune', variant: '', chaos: 1, vol: 4 }])).toEqual([])
  })
})
