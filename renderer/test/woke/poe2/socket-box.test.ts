// Asking for sockets or links an item hasn't got (Guy's picks A + A, 22 Dec):
// PoE 2 gets a Sockets box on all gear (0 and off when it has none), PoE 1 a
// Links box on gear with 2+ sockets (off under 5). Real copies in testing/fixtures.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { maxLinks, socketCount } from '@/web/price-check/filters/create-item-filters'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { corruptedForSockets, socketBoxFilter, socketBoxRow } from '@/web/price-check/filters/socket-box'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

// The trade request's parts these tests read.
interface Req { query: { filters?: Record<string, { filters: Record<string, unknown> } | undefined> } }
const req = (r: unknown) => r as Req

function check (text: string) {
  const item = parseItem(text)
  const out = createPresets(item, OPTS)
  const preset = out.presets.find(p => p.id === out.active)!
  return { item, filters: preset.filters, stats: preset.stats }
}

describe('PoE 1 Links box', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('reads links from the socket layout', () => {
    expect([socketCount('B-B-B-B '), maxLinks('B-B-B-B ')]).toEqual([4, 4])
    expect([socketCount('R-G B'), maxLinks('R-G B')]).toEqual([3, 2])
    expect([socketCount('R G B'), maxLinks('R G B')]).toEqual([3, 1])
    expect(maxLinks('R-R G-G-G-B')).toBe(4)
    // Abyssal sockets take no links: no Links box on Bubonic Trail.
    expect(socketCount('A A')).toBe(0)
  })

  it('a 4-link Hale Negator gets the Links box at 4, off, and raising it searches 6 links', () => {
    const { filters, stats } = check(fixture('items/unique-hale-negator.txt'))
    expect(filters.linkedSockets).toEqual({ value: 4, disabled: true })
    // Off: no links in the search.
    const off = req(createTradeRequest(filters, stats))
    expect(off.query.filters?.socket_filters).toBeUndefined()
    filters.linkedSockets!.value = 6
    filters.linkedSockets!.disabled = false
    const on = req(createTradeRequest(filters, stats))
    expect(on.query.filters?.socket_filters?.filters.links).toEqual({ min: 6 })
  })

  it('5 and 6 links stay on as before', () => {
    const { filters } = check(fixture('items/unique-carcass-jack-6l.txt'))
    expect(filters.linkedSockets).toEqual({ value: 6, disabled: false })
  })

  it('one socket gets no Links box', () => {
    const text = fixture('items/unique-hale-negator.txt').replace(/^Sockets: .*$/m, 'Sockets: B ')
    expect(check(text).filters.linkedSockets).toBeUndefined()
  })
})

describe('PoE 2 Sockets box', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    usePoe2PriceRows(POE2_PRICE_ROWS)
  })
  afterAll(async () => {
    usePoe2PriceRows(null)
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('a unique focus with no sockets gets the row at 0, off; set to 2 it searches 2 sockets and leaves Not', () => {
    const { item, filters, stats } = check(fixture('poe2/UniqueItem.txt'))
    expect(item.runeSockets).toBeUndefined()
    const row = socketBoxRow(stats)!
    expect([row.roll!.min, row.disabled]).toEqual([0, true])
    const off = req(toPoe2Request(createTradeRequest(filters, stats)))
    expect(off.query.filters?.equipment_filters?.filters.rune_sockets).toBeUndefined()

    let changes = 0
    const box = socketBoxFilter(row, () => { changes++ })
    box.value = 2
    box.disabled = false
    expect(changes).toBe(2)
    expect([row.roll!.min, row.disabled]).toEqual([2, false])
    const on = req(toPoe2Request(createTradeRequest(filters, stats)))
    expect(on.query.filters?.equipment_filters?.filters.rune_sockets).toEqual({ min: 2 })

    // A focus holds one uncorrupted: two can only be found corrupted.
    filters.corrupted = { search: 'not-corrupted' }
    expect(corruptedForSockets(filters, row, 1)).toBe('any')
    box.value = 1
    expect(corruptedForSockets(filters, row, 1)).toBeUndefined()
  })

  it('a tower shield with two sockets keeps its row at 2, ticked (more than one-handed gear holds)', () => {
    const row = socketBoxRow(check(fixture('poe2/ExceptionalShield.txt')).stats)!
    expect([row.roll!.min, row.disabled]).toEqual([2, false])
  })

  it('an uncorrupted armour with 3 sockets keeps Corrupted on Not at its own count', () => {
    const { item, filters, stats } = check(fixture('poe2/ArmourHighValueRareItem.txt'))
    const row = socketBoxRow(stats)!
    expect([item.runeSockets, row.roll!.min, row.disabled]).toEqual([3, 3, false])
    filters.corrupted = { search: 'not-corrupted' }
    expect(corruptedForSockets(filters, row, 2, item.runeSockets)).toBeUndefined()
    row.roll!.min = 4
    expect(corruptedForSockets(filters, row, 2, item.runeSockets)).toBe('any')
  })

  it('jewellery gets no Sockets box', () => {
    expect(socketBoxRow(check(fixture('poe2/RareAmuletInstilled.txt')).stats)).toBeUndefined()
  })
})
