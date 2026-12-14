// Added mod groups on PoE 2's trade site (trade2 takes the same stat group types,
// checked live 2026-12-14). Real item: a PoE 2 rare ring.
import { beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { addedModFrom, buildAddIndex, AddEntry } from '@/web/woke/price-insight/add-mod-search'
import { addGroup } from '@/web/price-check/filters/added-groups'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

let index: AddEntry[]
beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
  useGameReader(POE2_READER)
  index = buildAddIndex(Data.STATS_ITERATOR(''))
})

describe('PoE 2: added mod groups', () => {
  it('Count, Not and Weighted sum v2 groups reach the trade2 request', () => {
    const item = parseItem(fixture('poe2/RareRingResLife.txt'))
    const filters = createFilters(item, OPTS)
    const stats = initUiModFilters(item, { searchStatRange: 10 })
    const byRef = (ref: string) => index.find(e => e.ref === ref && e.ids.pseudo?.length)!
    const str = addedModFrom(byRef('+# total to Strength'), 'pseudo')
    const dex = addedModFrom(byRef('+# total to Dexterity'), 'pseudo')
    const mana = addedModFrom(byRef('+# total maximum Mana'), 'pseudo')
    const count = addGroup(filters, 'count'); count.min = 1
    const not = addGroup(filters, 'not')
    const w = addGroup(filters, 'weight2'); w.min = 50
    str.group = count.id; dex.group = w.id; dex.weight = 2; mana.group = not.id
    filters.addedMods = [str, dex, mana]

    const req = toPoe2Request(createTradeRequest(filters, stats))
    const groups = req.query.stats
    expect(groups.find(g => g.type === 'count')).toMatchObject({ value: { min: 1 }, filters: [{ id: str.tradeId[0] }] })
    expect(groups.find(g => g.type === 'not')!.filters).toContainEqual(expect.objectContaining({ id: mana.tradeId[0] }))
    expect(groups.find(g => g.type === 'weight2')).toMatchObject({ value: { min: 50 }, filters: [{ id: dex.tradeId[0], value: { weight: 2 } }] })
    // The item's own rolled stats stay in the And group.
    expect(groups[0].type).toBe('and')
  })
})
