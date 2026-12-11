// PoE 2 parity picks "listed" and "youhave": stash sync's public-tab items
// with a price note are your listings (Net worth › Listed, the price check's
// "Listed in your public tab" bar), and the tooltip's "You have N" counts the
// synced public tabs. Real PoE 2 trade2 fetch replies (testing/fixtures/poe2-trade2)
// and real PoE 2 prices (public/data/poe2/day1-prices.json).
import { afterAll, describe, expect, it, vi } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { asSale, listedRead } from '@/web/woke/net-worth/poe2-stash'
import type { Poe2StashItem, Poe2StashReply } from '@/web/woke/net-worth/poe2-stash'
import { ageText, mergeRead, pendingRows, sortPending } from '@/web/woke/net-worth/pending'
import { asksAtMost, listingsFor, priceLabel, suggestions } from '@/web/woke/net-worth/listed-target'
import { saleChaos } from '@/web/woke/net-worth/sales'
import { salesLookup } from '@/web/woke/search/lookups/sales'
import { asksOf } from '@/web/woke/price-insight/last-asks'

const host = vi.hoisted(() => ({ asked: [] as Array<[string, unknown]>, reply: null as unknown }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async (name: string, args: unknown) => { host.asked.push([name, args]); return host.reply } }))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { onEvent: () => {} }, Host: { isElectron: false } }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ leagueId: 'Mercenaries', woke: { poe2: { leagueId: 'Conquerors of Wraeclast' } } }) }))

const LEAGUE = 'Conquerors of Wraeclast'
const FIX = join(__dirname, '../../../../testing/fixtures/poe2-trade2')
type Raw = { id: string, item: Record<string, unknown>, listing: { indexed: string, stash: { name: string, x: number, y: number }, price?: { amount: number, currency: string } } }
const raw = (file: string) => (JSON.parse(readFileSync(join(FIX, file), 'utf8')) as { result: Raw[] }).result

// What main's stash sync keeps of each fetch result (poe2-stash-sync.ts parseListing).
function synced (r: Raw, readAt: number): Poe2StashItem {
  const i = r.item as { name: string, typeLine: string, baseType: string, frameType: number, icon: string, stackSize?: number }
  const price = r.listing.price
  return {
    id: r.id,
    name: i.name,
    typeLine: i.typeLine,
    baseType: i.baseType || i.typeLine,
    frameType: i.frameType,
    icon: i.icon,
    stack: i.stackSize ?? 1,
    tab: r.listing.stash.name,
    x: r.listing.stash.x,
    y: r.listing.stash.y,
    ask: price && price.amount > 0 ? { amount: price.amount, currency: price.currency } : null,
    indexed: Date.parse(r.listing.indexed),
    readAt
  }
}
// The ten Gold Rings, priced in their tabs (~b/o 1 transmute, aug, regal),
// and ten unpriced items (uncut gems, a ring, a waystone).
const RINGS = raw('fetch-gold-rings.json')
const UNPRICED = raw('fetch-stash-unpriced.json')
const SYNC_1 = Date.parse('2026-12-12T08:00:00Z')
const reply = (items: Poe2StashItem[], readAt: number | null, running = false): Pick<Poe2StashReply, 'items' | 'readAt' | 'running'> => ({ items, readAt, running })
const items1 = [...RINGS, ...UNPRICED].map(r => synced(r, SYNC_1))

// Real PoE 2 prices, chaos, from the day-one table.
const table = JSON.parse(readFileSync(join(__dirname, '../../../public/data/poe2/day1-prices.json'), 'utf8')) as { divineChaos: number, items: Array<[string, string, string, number, number]> }
const chaosOf = (name: string) => { const row = table.items.find(i => i[0] === 'Currency' && i[1] === name); return row ? row[3] * table.divineChaos : null }
const RATES = { chaos: 1, divine: table.divineChaos, transmute: chaosOf('Orb of Transmutation')!, aug: chaosOf('Orb of Augmentation')!, regal: chaosOf('Regal Orb')!, exalted: chaosOf('Exalted Orb')! }

afterAll(() => { Data.useGameData('poe1') })

describe('listed: public-tab listings', () => {
  it('takes the items with a price note as listings, listed since the trade site indexed them', () => {
    const read = listedRead(reply(items1, SYNC_1))!
    expect(read.at).toBe(SYNC_1)
    expect(read.listings).toHaveLength(10)
    expect(new Set(read.listings.map(l => l.typeLine))).toEqual(new Set(['Gold Ring']))
    const eagle = read.listings.find(l => l.name === 'Eagle Coil')!
    expect(eagle).toMatchObject({ price: { amount: 1, currency: 'regal' }, at: Date.parse('2026-11-20T12:10:30Z'), tab: { name: '~sell 3', x: 11, y: 8 } })
    // Mid-sync, or never synced: nothing to merge yet.
    expect(listedRead(reply(items1, SYNC_1, true))).toBeNull()
    expect(listedRead(reply(items1, null))).toBeNull()
  })

  it('days listed, ask against poe.ninja and the stale ones first', () => {
    const doc = mergeRead(null, LEAGUE, listedRead(reply(items1, SYNC_1))!)
    // poe.ninja has no price for a rare ring: no suggestion, as in PoE 1.
    const rows = sortPending(pendingRows(doc, [], RATES, () => null, SYNC_1, 3))
    expect(rows).toHaveLength(10)
    const hate = rows.find(r => r.item.name === 'Hate Hold')!
    expect(ageText(hate.ageMs)).toBe(`${Math.floor((SYNC_1 - Date.parse('2026-08-24T10:39:43Z')) / 86_400_000)}d`)
    expect(hate.stale).toBe(true)
    expect(hate.chaos).toBeCloseTo(RATES.regal, 5)
    // Oldest stale first: Brimstone Finger (13 June).
    expect(rows[0].item.name).toBe('Brimstone Finger')
    // A priced one: 1 regal asked for an item poe.ninja puts at 2 regals.
    const priced = pendingRows(doc, [], RATES, l => l.name === 'Eagle Coil' ? { chaos: RATES.regal * 2 } : null, SYNC_1)
    const eagle = priced.find(r => r.item.name === 'Eagle Coil')!
    expect(eagle.vs).toBeCloseTo(-0.5, 5)
    expect(eagle.confidence).toBe('sure')
  })

  it('a reprice keeps the first time a sync saw it (sync is hourly: rough)', () => {
    const doc1 = mergeRead(null, LEAGUE, listedRead(reply(items1, SYNC_1))!)
    // An hour on: Eagle Coil repriced to 2 exalted (the site re-indexes it); Hate Hold sold.
    const SYNC_2 = SYNC_1 + 3_600_000
    const items2 = items1
      .filter(i => i.typeLine !== 'Gold Ring' || RINGS.find(r => r.id === i.id)!.item.name !== 'Hate Hold')
      .map(i => RINGS.find(r => r.id === i.id)?.item.name === 'Eagle Coil' ? { ...i, ask: { amount: 2, currency: 'exalted' }, indexed: SYNC_2 - 60_000, readAt: SYNC_2 } : i)
    const doc2 = mergeRead(doc1, LEAGUE, listedRead(reply(items2, SYNC_2))!)
    const eagle = RINGS.find(r => r.item.name === 'Eagle Coil')!.id
    expect(doc2.firstSeen[eagle]).toBe(Date.parse('2026-11-20T12:10:30Z'))
    expect(doc2.listings.find(l => l.id === eagle)!.price).toEqual({ amount: 2, currency: 'exalted' })
    expect(doc2.listings).toHaveLength(9)
  })

  it('a category left out in Settings drops its listings from the same sync (re-merged, nothing else lost)', () => {
    const doc1 = mergeRead(null, LEAGUE, listedRead(reply(items1, SYNC_1))!)
    // Accessories left out: main's answer has no rings, same readAt.
    const doc2 = mergeRead(doc1, LEAGUE, listedRead(reply(items1.filter(i => i.typeLine !== 'Gold Ring'), SYNC_1))!)
    expect(doc2.listings).toHaveLength(0)
    // Counted again: back with their first times.
    const doc3 = mergeRead(doc2, LEAGUE, listedRead(reply(items1, SYNC_1))!)
    expect(doc3).toEqual(doc1)
  })

  it("the price check's bar finds your listing of the checked ring by name and base", () => {
    const listings = listedRead(reply(items1, SYNC_1))!.listings
    const found = listingsFor({ name: 'Eagle Coil', base: 'Gold Ring', rarity: 'Rare' }, listings)
    expect(found.map(l => l.name)).toEqual(['Eagle Coil'])
    // Its ask in PoE 2's unit.
    expect(priceLabel(found[0].price, c => c === 'regal' ? 'regal' : c)).toBe('1 regal')
    expect(priceLabel({ amount: 3, currency: 'exalted' }, c => c === 'exalted' ? 'ex' : c)).toBe('3 ex')
  })

  it('suggests a price in exalts under a divine, divines above', () => {
    const exalt = RATES.exalted
    const div = RATES.divine
    // Cheapest other: 12 exalts' worth.
    expect(suggestions(12 * exalt, div, null, 1, exalt)).toEqual({ match: { amount: 12, currency: 'exalted' }, under: { amount: 11, currency: 'exalted' } })
    // Copied as its seller priced it when it's in exalts.
    expect(suggestions(12 * exalt, div, { amount: 12, currency: 'exalted', stack: 1 }, 1, exalt)!.match).toEqual({ amount: 12, currency: 'exalted' })
    // 0.5 div down a step lands in exalts.
    const under = suggestions(1.05 * div, div, { amount: 1, currency: 'divine', stack: 1 }, 1, exalt)!.under
    expect(under.currency).toBe('exalted')
    expect(under.amount).toBe(Math.max(1, Math.round(0.9 * div / exalt)))
    // Your 10 ex ask already beats a 12 ex suggestion.
    expect(asksAtMost({ price: { amount: 10, currency: 'exalted' } }, { amount: 12, currency: 'exalted' }, div, exalt)).toBe(true)
    expect(asksAtMost({ price: { amount: 10, currency: 'exalted' } }, { amount: 1, currency: 'divine' }, div, exalt)).toBe(10 * exalt <= div)
  })

  it("the price check's asks in exalts count (they had no rate, so only divine asks did)", () => {
    const exalt = RATES.exalted
    const list = [{ priceAmount: 4, priceCurrency: 'exalted', isMine: false }, { priceAmount: 1, priceCurrency: 'divine', isMine: false }, { priceAmount: 1, priceCurrency: 'regal', isMine: true }]
    const a = asksOf(list, RATES.divine, null, 3, true, 3, undefined, exalt)
    expect(a.chaos[0]).toBeCloseTo(4 * exalt, 8)
    expect(a.cheapest).toEqual({ amount: 4, currency: 'exalted', stack: 1 })
    expect(a.mine).toBe(1)
    expect(suggestions(a.chaos[0], RATES.divine, a.cheapest, 1, exalt)).toEqual({ match: { amount: 4, currency: 'exalted' }, under: { amount: 3, currency: 'exalted' } })
    // PoE 1 (no exalt rate): as before, the exalted ask isn't a chaos price.
    expect(asksOf(list, RATES.divine, null).cheapest).toEqual({ amount: 1, currency: 'divine', stack: 1 })
  })

  it('PoE 1 suggestions stay in chaos', () => {
    expect(suggestions(30, 200, null, 1)).toEqual({ match: { amount: 30, currency: 'chaos' }, under: { amount: 29, currency: 'chaos' } })
    expect(priceLabel({ amount: 30, currency: 'chaos' })).toBe('30c')
    // PoE 1's own text for an exalted ask, as before.
    expect(priceLabel({ amount: 5, currency: 'exalted' })).toBe('5 exalted')
  })

  it('an ask in a PoE 2 orb is valued at its price', () => {
    const s = asSale(items1.find(i => i.ask?.currency === 'aug')!)
    expect(saleChaos(s, RATES)).toBeCloseTo(RATES.aug, 5)
  })
})

describe('the saved Listed doc in PoE 2', () => {
  it('writes the listings once per change and no dock glance (PoE 2 has none)', async () => {
    vi.resetModules()
    ;(await import('@/assets/data')).useGameData('poe2')
    host.asked.length = 0
    host.reply = null
    const { notePendingRead } = await import('@/web/woke/net-worth/pending-store')
    const read = listedRead(reply(items1, SYNC_1))!
    await notePendingRead(LEAGUE, read)
    await notePendingRead(LEAGUE, read)
    const puts = host.asked.filter(([n]) => n === 'doc-put').map(([, a]) => (a as { key: string }).key)
    expect(puts).toEqual([`${LEAGUE}-pending`])
  })
})

describe('youhave: "You have N" from the synced public tabs', () => {
  it('counts the PoE 2 stash sync items in the PoE 2 league', async () => {
    vi.resetModules()
    ;(await import('@/assets/data')).useGameData('poe2')
    host.asked.length = 0
    host.reply = { league: LEAGUE, items: items1 }
    const { heldCount } = await import('@/web/woke/ui/tooltip/held')
    // Two Uncut Skill Gem (Level 13) in the gem tab.
    expect(await heldCount('Uncut Skill Gem (Level 13)')).toBe(2)
    expect(await heldCount('Gold Ring')).toBe(10)
    expect(await heldCount('Divine Orb')).toBeNull()
    expect(host.asked).toEqual([['poe2-stash', { league: LEAGUE }]])
  })

  it('uses the reply Net worth already holds, with no ask to main', async () => {
    vi.resetModules()
    ;(await import('@/assets/data')).useGameData('poe2')
    host.asked.length = 0
    host.reply = { league: LEAGUE, items: items1, readAt: SYNC_1 }
    const store = await import('@/web/woke/net-worth/poe2-stash-store')
    await store.loadPoe2Stash(LEAGUE)
    host.asked.length = 0
    const { heldCount } = await import('@/web/woke/ui/tooltip/held')
    expect(await heldCount('Gold Ring')).toBe(10)
    expect(host.asked.filter(([n]) => n === 'poe2-stash')).toEqual([])
  })

  it('nothing with stash sync off', async () => {
    vi.resetModules()
    ;(await import('@/assets/data')).useGameData('poe2')
    host.reply = { off: true }
    const { heldCount } = await import('@/web/woke/ui/tooltip/held')
    expect(await heldCount('Gold Ring')).toBeNull()
  })

  it('PoE 1 still reads the stash cache in its own league', async () => {
    vi.resetModules()
    ;(await import('@/assets/data')).useGameData('poe1')
    host.asked.length = 0
    host.reply = { tabs: [{ items: [{ name: '', typeLine: 'Orb of Annulment', frame: 5, stack: 20 }] }] }
    const { heldCount } = await import('@/web/woke/ui/tooltip/held')
    expect(await heldCount('Orb of Annulment')).toBe(20)
    expect(host.asked).toEqual([['stash-cache', { league: 'Mercenaries' }]])
  })
})

describe('raw price tags', () => {
  const sale = { ...asSale({ ...items1[0], ask: { amount: 2, currency: 'greater-exalted-orb' } }), at: SYNC_1 }
  const ctx = { now: SYNC_1, divine: null, price: () => null } as unknown as Parameters<ReturnType<typeof salesLookup>>[1]
  it("Ctrl+Space's sales rows label a PoE 2 orb in PoE 2's unit", () => {
    const unit = (c: string) => c === 'greater-exalted-orb' ? 'Greater Exalted Orb' : c
    const cards = salesLookup([sale], new Set(), unit)('Honour Grasp', ctx)
    expect(JSON.stringify(cards)).toContain('2 Greater Exalted Orb ·')
    expect(JSON.stringify(cards)).not.toContain('greater-exalted-orb')
  })
  it('PoE 1 rows keep the tag as before', () => {
    const cards = salesLookup([sale], new Set())('Honour Grasp', ctx)
    expect(JSON.stringify(cards)).toContain('2 greater-exalted-orb ·')
  })
})
