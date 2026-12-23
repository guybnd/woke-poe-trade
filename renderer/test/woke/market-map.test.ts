// The Market window's Map tab (WOKEPOET-913): a squarified treemap of the
// market, tiles sized by traded value and coloured by the 24h move.
// PoE 1: the recorded dense prices + poe.ninja's real Scarab exchange overview.
// PoE 2: poe.ninja's real PoE 2 Currency and Runes replies (testing/fixtures/poe2-ninja).
import { afterAll, afterEach, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture } from '../helpers/game-data'
import {
  CHANGE_CLAMP, changeTone, exchangeVolumes, mapTiles, MAX_ITEM_TILES, MIN_CATEGORY_SHARE, poe1MapItems, poe2MapItems,
  listedValues, poe1UniqueItems, poe2UniqueItems, readDenseRows, squarify, tileBackground, weightedChange, type MapItem
} from '@/web/woke/market/market-map'
import { EXCHANGE_TYPES, FULL_MAX_AGE_MS, LISTED, PARTIAL_MAX_AGE_MS, TRADED, UNIQUE_TYPES, createVolumeReader, loadVolumes, readVolumes, resetVolumeCache, type VolumeRead } from '@/web/woke/market/map-feed'
import { denseBlock, exchangeBlock, itemRows } from '@/web/background/poe2/ninja'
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
    ({ type, name, variant: '', chaos: 1, traded, change })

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

  it('folds the smallest categories into one Other tile', () => {
    const items = [
      item('Divine Orb', 100_000, 1),
      item('Ambush Scarab', 300, 2, 'Scarab'),
      item('Fossil A', 50, 4, 'Fossil'),
      item('Oil A', 50, -4, 'Oil')
    ]
    // 300 of ~100k is over 0.2%; 50 is under.
    expect(300 / 100_400).toBeGreaterThan(MIN_CATEGORY_SHARE)
    const tiles = mapTiles(items)
    expect(tiles.map(t => t.kind === 'item' ? t.item.name : t.label)).toEqual(['Divine Orb', 'Scarabs', 'Other'])
    expect(tiles[2]).toMatchObject({ kind: 'other', count: 2, value: 100, change: 0 })
  })

  it('shows one small category as itself, not as Other', () => {
    const tiles = mapTiles([item('Divine Orb', 100_000, 1), item('Ambush Scarab', 300, 2, 'Scarab'), item('Fossil A', 50, 4, 'Fossil')])
    expect(tiles.map(t => t.kind === 'item' ? t.item.name : t.label)).toEqual(['Divine Orb', 'Scarabs', 'Fossils'])
    expect(tiles[2]).toMatchObject({ kind: 'category', type: 'Fossil', count: 1, value: 50 })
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
      ['Scarab', { byName: exchangeVolumes(feed)! }],
      // The same feed answered for Currency (as the fake app does) matches nothing there.
      ['Currency', { byName: exchangeVolumes(feed)! }]
    ]))
    expect(items.every(i => i.type === 'Scarab')).toBe(true)
    const containment = items.find(i => i.name === 'Ambush Scarab of Containment')!
    // The download's price, poe.ninja's volume.
    expect(containment).toMatchObject({ chaos: 8, traded: 6338 })
    // poe.ninja's line [.., 30, 40]: 1.40 / 1.30 - 1.
    const cloister = items.find(i => i.name === 'Divination Scarab of The Cloister')!
    expect(cloister.change).toBeCloseTo((1.4 / 1.3 - 1) * 100, 6)
    // The most traded scarab is the first, biggest tile.
    const top = [...items].sort((a, b) => b.traded - a.traded)[0]
    const tiles = mapTiles(items)
    expect(tiles[0]).toMatchObject({ kind: 'item', key: `Scarab\u0000${top.name}\u0000` })
  })

  it('leaves uniques off the map: listed stock is not traded value', () => {
    const rows = readDenseRows(poe1Chunks())
    // Hundreds of Headhunters listed at 40k+ each would be ~18M "value", far
    // over the Divine Orb's 900k traded a day. They never become tiles.
    const items = poe1MapItems(rows, new Map([
      ['Currency', { byName: new Map([['Divine Orb', 900_000], ['Exalted Orb', 240_000]]) }],
      ['UniqueAccessory', { byName: new Map([['Mageblood', 210 * 36_000]]) }],
      ['UniqueArmour', { byName: new Map([['Headhunter', 400 * 45_000]]) }]
    ]))
    expect(items.map(i => i.name).sort()).toEqual(['Divine Orb', 'Exalted Orb'])
    expect(mapTiles(items)[0]).toMatchObject({ kind: 'item', item: { name: 'Divine Orb' } })
    expect(EXCHANGE_TYPES.some(t => t.startsWith('Unique'))).toBe(false)
    expect(EXCHANGE_TYPES).toEqual(expect.arrayContaining(['AllflameEmber', 'Resonator']))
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
    // Rows without a volume (the reply's own unit rows) get no tile.
    expect(items.every(i => i.traded > 0)).toBe(true)
    expect(mapTiles(items).length).toBeGreaterThan(0)
  })

  it('shows nothing without a Divine Orb price to turn divines into chaos', () => {
    expect(poe2MapItems([{ type: 'Runes', name: 'Iron Rune', variant: '', chaos: 1, vol: 4 }])).toEqual([])
  })
})

describe('reading PoE 1 volumes', () => {
  const T0 = Date.UTC(2026, 11, 3, 12)
  const feed = fixture('http/poe.ninja/poe1/api/economy/exchange/current/overview.json')
  // Answers each category, or the status `fail` gives it.
  function server (fail: Record<string, number> = {}) {
    const asked: string[] = []
    const get = async (url: string) => {
      const type = new URL(`https://${url}`).searchParams.get('type')!
      asked.push(type)
      return fail[type] ? new Response('no', { status: fail[type] }) : new Response(feed)
    }
    return { asked, get }
  }

  it('a 429 late in a slow batch still pauses a full minute', async () => {
    vi.useFakeTimers({ toFake: ['Date'] })
    resetVolumeCache()
    const s = server({ Thread: 429 })
    // Each category takes 40 s: the 429 comes two minutes in.
    const r = await readVolumes('Keepers', T0, async (url) => { vi.setSystemTime(Date.now() + 40_000); return await s.get(url) })
    expect(r.retryAt - T0).toBe(3 * 40_000 + 60_000)
    const n = s.asked.length
    expect((await readVolumes('Keepers', T0 + 3 * 40_000 + 59_000, s.get)).limited).toBe(true)
    expect(s.asked.length).toBe(n)
    resetVolumeCache()
    vi.useRealTimers()
  })

  it('stops the batch at a 429 and backs off, doubling', async () => {
    vi.useFakeTimers({ toFake: ['Date'] })
    resetVolumeCache()
    const s = server({ Thread: 429 })
    const r = await readVolumes('Keepers', T0, s.get)
    // Currency and Fragment, then Thread's 429: nothing more is asked.
    expect(s.asked).toEqual(['Currency', 'Fragment', 'Thread'])
    expect(r.limited).toBe(true)
    expect(r.failed).toEqual(EXCHANGE_TYPES.slice(2))
    expect(r.retryAt - T0).toBe(60_000)
    // Inside the wait nothing is asked, for either map.
    const n = s.asked.length
    expect((await readVolumes('Keepers', T0 + 1000, s.get)).retryAt - T0).toBe(60_000)
    expect((await readVolumes('Keepers', T0 + 1000, s.get, LISTED)).limited).toBe(true)
    expect(s.asked.length).toBe(n)
    // Another 429 after it: twice as long.
    const again = await readVolumes('Keepers', T0 + 60_000, s.get)
    expect(again.retryAt - (T0 + 60_000)).toBe(120_000)
    resetVolumeCache()
    vi.useRealTimers()
  })

  it('keeps a full read 20 minutes, a partial one 2, and asks nothing in between', async () => {
    resetVolumeCache()
    const s = server({ Currency: 503 })
    const first = await loadVolumes('Keepers', { now: T0, get: s.get })
    expect(first.failed).toEqual(['Currency'])
    expect(first.retryAt - T0).toBe(PARTIAL_MAX_AGE_MS)
    const n = s.asked.length
    // Within the wait: the same read, nothing asked.
    expect(await loadVolumes('Keepers', { now: T0 + 60_000, get: s.get })).toBe(first)
    expect(s.asked.length).toBe(n)
    // After it: only Currency is asked again, merged in; now complete, kept
    // 20 minutes from the first read.
    const ok = server()
    const second = await loadVolumes('Keepers', { now: T0 + PARTIAL_MAX_AGE_MS + 1, get: ok.get })
    expect(ok.asked).toEqual(['Currency'])
    expect(second.failed).toEqual([])
    expect(second.volumes.size).toBeGreaterThan(first.volumes.size)
    expect(second.ts).toBe(T0)
    expect(second.retryAt).toBe(T0 + FULL_MAX_AGE_MS)
    expect(await loadVolumes('Keepers', { now: T0 + FULL_MAX_AGE_MS - 1, get: ok.get })).toBe(second)
    expect(ok.asked).toEqual(['Currency'])
    // Then everything is read again.
    await loadVolumes('Keepers', { now: T0 + FULL_MAX_AGE_MS + 1, get: ok.get })
    expect(ok.asked.length).toBe(1 + EXCHANGE_TYPES.length)
    resetVolumeCache()
  })

  it('a 404 is no such category: not failed, never asked again', async () => {
    resetVolumeCache()
    const s = server({ Runegraft: 404 })
    const r = await loadVolumes('Keepers', { now: T0, get: s.get })
    expect(r.failed).toEqual([])
    expect(r.dropped).toEqual([])
    expect(r.retryAt).toBe(T0 + FULL_MAX_AGE_MS)
    resetVolumeCache()
  })

  it('stops asking a category after it failed twice', async () => {
    resetVolumeCache()
    const s = server({ Tattoo: 500 })
    const first = await loadVolumes('Keepers', { now: T0, get: s.get })
    expect(first.failed).toEqual(['Tattoo'])
    const t1 = T0 + PARTIAL_MAX_AGE_MS + 1
    const second = await loadVolumes('Keepers', { now: t1, get: s.get })
    expect(second.failed).toEqual([])
    expect(second.dropped).toEqual(['Tattoo'])
    // No more 2-minute retries: the read waits out its 20 minutes.
    expect(second.retryAt).toBe(T0 + FULL_MAX_AGE_MS)
    const n = s.asked.length
    expect(await loadVolumes('Keepers', { now: t1 + PARTIAL_MAX_AGE_MS + 1, get: s.get })).toBe(second)
    expect(s.asked.length).toBe(n)
    resetVolumeCache()
  })

  it('a Retry click reads again, but never inside a 429 wait', async () => {
    resetVolumeCache()
    const limited = server({ Currency: 429 })
    const r = await loadVolumes('Keepers', { now: T0, get: limited.get })
    expect(r.limited).toBe(true)
    const ok = server()
    expect(await loadVolumes('Keepers', { now: T0 + 1000, get: ok.get, force: true })).toBe(r)
    expect(ok.asked).toEqual([])
    resetVolumeCache()
  })
})

describe('the uniques map: sized by what is listed', () => {
  // Realistic PoE 1 unique pages: hundreds of Headhunters at 40k+, a 6-link
  // and a relic copy that are left out.
  const ACCESSORIES = {
    lines: [
      { name: 'Headhunter', detailsId: 'headhunter-leather-belt', listingCount: 412, chaosValue: 45_000 },
      { name: 'Mageblood', detailsId: 'mageblood-heavy-belt', listingCount: 168, chaosValue: 61_000 },
      { name: 'Headhunter', detailsId: 'headhunter-leather-belt-relic', listingCount: 6, chaosValue: 90_000 },
      { name: "Ventor's Gamble", detailsId: 'ventors-gamble-gold-ring', listingCount: 2900, chaosValue: 1.5 },
      { name: 'Broken', detailsId: 'broken', listingCount: 0, chaosValue: 10 }
    ]
  }
  const ARMOURS = {
    lines: [
      { name: "Kaom's Heart", detailsId: 'kaoms-heart-glorious-plate', listingCount: 320, chaosValue: 25 },
      { name: "Kaom's Heart", detailsId: 'kaoms-heart-glorious-plate-6l', links: 6, listingCount: 40, chaosValue: 400 }
    ]
  }

  it('reads listings × price, plain versions only, Foulborn with its unique', () => {
    const acc = listedValues(ACCESSORIES)!
    expect(acc.get('Headhunter')).toBe(412 * 45_000)
    const armour = listedValues({ lines: [...ARMOURS.lines, { name: "Foulborn Kaom's Heart", detailsId: 'foulborn-kaoms-heart-glorious-plate', listingCount: 12, chaosValue: 200 }] })!
    expect(armour.get("Kaom's Heart")).toBe(320 * 25 + 12 * 200)
    expect(armour.has("Foulborn Kaom's Heart")).toBe(false)
    expect(acc.get('Mageblood')).toBe(168 * 61_000)
    expect(acc.has('Broken')).toBe(false)
    expect(listedValues(ARMOURS)!.get("Kaom's Heart")).toBe(320 * 25)
    expect(listedValues({} as never)).toBeNull()
  })

  it('PoE 1: joins the listings with the price download; the traded map never shows them', () => {
    const rows = [
      { type: 'UniqueAccessory', name: 'Headhunter', variant: '', chaos: 45_000, graph: [0, 0, 0, 0, 0, 0, 10] },
      { type: 'UniqueAccessory', name: 'Mageblood', variant: '', chaos: 61_000 },
      { type: 'UniqueArmour', name: "Kaom's Heart", variant: '6L', chaos: 400 },
      { type: 'UniqueArmour', name: "Kaom's Heart", variant: '', chaos: 25 },
      { type: 'Currency', name: 'Divine Orb', variant: '', chaos: 190 }
    ]
    const listed = new Map([
      ['UniqueAccessory', { byName: listedValues(ACCESSORIES)! }],
      ['UniqueArmour', { byName: listedValues(ARMOURS)! }],
      ['Currency', { byName: new Map([['Divine Orb', 999]]) }]
    ])
    const items = poe1UniqueItems(rows, listed)
    expect(items.map(i => i.name).sort()).toEqual(['Headhunter', "Kaom's Heart", 'Mageblood'])
    expect(items.find(i => i.name === "Kaom's Heart")).toMatchObject({ variant: '', chaos: 25, traded: 8000 })
    expect(items.find(i => i.name === 'Headhunter')!.change).toBeCloseTo(10)
    const tiles = mapTiles(items)
    expect(tiles[0]).toMatchObject({ kind: 'item', item: { name: 'Headhunter' } })
    // The same listings never reach the traded map.
    expect(poe1MapItems(rows, listed).map(i => i.name)).toEqual(['Divine Orb'])
    expect(UNIQUE_TYPES.every(t => t.startsWith('Unique'))).toBe(true)
  })

  it('PoE 1: reads each unique page from poe.ninja', async () => {
    resetVolumeCache()
    const asked: string[] = []
    const get = async (url: string) => {
      asked.push(url)
      return new Response(JSON.stringify(url.includes('UniqueAccessory') ? ACCESSORIES : { lines: [] }))
    }
    const r = await loadVolumes('Keepers', { now: 0, get, source: LISTED })
    expect(asked).toHaveLength(UNIQUE_TYPES.length)
    expect(asked.every(u => u.startsWith('poe.ninja/poe1/api/economy/stash/current/item/overview?league=Keepers&type=Unique'))).toBe(true)
    expect(r.failed).toEqual([])
    expect(r.volumes.get('UniqueAccessory')!.byName.get('Headhunter')).toBe(412 * 45_000)
    resetVolumeCache()
  })
})

describe('PoE 2: the uniques map from the price download', () => {
  afterAll(() => Data.useGameData('poe1'))

  it('sizes real PoE 2 unique rows by listings × price', () => {
    Data.useGameData('poe2')
    const reply = JSON.parse(fixture('poe2-ninja/UniqueAccessories.json'))
    const rows = itemRows('UniqueAccessory', reply)!
    const chunks: DenseChunk[] = [{ ns: namespaceForType('UniqueAccessory'), url: slugForType('UniqueAccessory'), lines: denseBlock('UniqueAccessory', rows) }]
    const dense = readDenseRows(chunks)
    const mageblood = dense.find(r => r.name === 'Mageblood')!
    // Real reply: 3752 Magebloods listed.
    expect(mageblood.list).toBe(3752)
    const items = poe2UniqueItems(dense)
    // Every row the price download keeps (3+ listings) gets a size.
    expect(items.length).toBe(rows.length)
    expect(items.length).toBeGreaterThan(1)
    expect(items.find(i => i.name === 'Mageblood')!.traded).toBeCloseTo(3752 * mageblood.chaos, 3)
    // A Foulborn copy counts with its unique: one tile, the plain one's price.
    const folded = poe2UniqueItems([
      { type: 'UniqueAccessory', name: 'Foulborn Mageblood', variant: 'Utility Belt', chaos: 2000, list: 5 },
      { type: 'UniqueAccessory', name: 'Mageblood', variant: 'Utility Belt', chaos: 1000, list: 100 }
    ])
    expect(folded).toEqual([expect.objectContaining({ name: 'Mageblood', chaos: 1000, traded: 100 * 1000 + 5 * 2000 })])
    // Exchange rows (no listings) aren't uniques.
    expect(poe2UniqueItems([{ type: 'Currency', name: 'Divine Orb', variant: '', chaos: 8, vol: 50 }])).toEqual([])
    expect(mapTiles(items).length).toBeGreaterThan(0)
  })
})

describe('the Map tab reading loop', () => {
  const read = (over: Partial<VolumeRead> = {}): VolumeRead => ({ volumes: new Map(), failed: [], dropped: [], fails: new Map(), limited: false, ts: 0, retryAt: 0, ...over })
  afterEach(() => { vi.useRealTimers() })

  it('drops a read that lands after the tab is gone, and leaves no timer', async () => {
    vi.useFakeTimers()
    let land!: (r: VolumeRead) => void
    const load = vi.fn(() => new Promise<VolumeRead>(resolve => { land = resolve }))
    const onRead = vi.fn()
    const reader = createVolumeReader({ active: () => true, league: () => 'Keepers', source: () => TRADED, onRead, load, now: () => 0 })
    const pending = reader.refresh()
    reader.stop()
    land(read({ failed: ['Currency'], retryAt: 120_000 }))
    await pending
    await vi.advanceTimersByTimeAsync(60 * 60_000)
    expect(onRead).not.toHaveBeenCalled()
    expect(load).toHaveBeenCalledTimes(1)
    expect(vi.getTimerCount()).toBe(0)
  })

  it('asks the gaps again once while active, and nothing while hidden', async () => {
    vi.useFakeTimers()
    let active = true
    const load = vi.fn(async () => read({ failed: ['Currency'], retryAt: 120_000 }))
    const reader = createVolumeReader({ active: () => active, league: () => 'Keepers', source: () => TRADED, onRead: () => {}, load, now: () => 0 })
    await reader.refresh()
    expect(vi.getTimerCount()).toBe(1)
    await vi.advanceTimersByTimeAsync(120_000)
    expect(load).toHaveBeenCalledTimes(2)
    // Hidden (window or overlay): the timer goes, nothing more is asked.
    active = false
    await reader.refresh()
    expect(vi.getTimerCount()).toBe(0)
    await vi.advanceTimersByTimeAsync(60 * 60_000)
    expect(load).toHaveBeenCalledTimes(2)
    reader.stop()
  })
})
