// Pale Sovereign's Demand (PoE 2 unique Diamond) rolls its own three
// Affinities out of ~100. The lines have no number, so the price check hid
// them as fixed unique lines and searched every copy the same. Real copy from
// Guy, 17 Dec.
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
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
  useGameReader(POE2_READER)
})

const statFilters = (text: string) => initUiModFilters(parseItem(text), { searchStatRange: 10 }) as StatFilter[]

describe("PoE 2: Pale Sovereign's Demand", () => {
  it('shows and ticks each Affinity, and searches them', () => {
    const item = parseItem(fixture('poe2/PaleSovereignsDemand.txt'))
    const stats = initUiModFilters(item, { searchStatRange: 10 }) as StatFilter[]
    const aff = stats.filter(f => f.text.endsWith('Affinity'))
    expect(aff.map(f => f.text)).toEqual([
      'Grants Lesser Assault Affinity',
      'Grants Moderate Crushing Affinity',
      'Grants Greater Assault Affinity'
    ])
    for (const f of aff) expect({ text: f.text, hidden: f.hidden, disabled: f.disabled }).toEqual({ text: f.text, hidden: undefined, disabled: false })

    const req = toPoe2Request(createTradeRequest(createFilters(item, OPTS), stats))
    const ids = req.query.stats.flatMap(g => g.filters.map(f => f.id))
    expect(ids).toEqual(expect.arrayContaining(aff.map(f => f.tradeId[0])))
  })

  it("still hides another PoE 2 unique's fixed lines", () => {
    const stats = statFilters(`Item Class: Body Armours
Rarity: Unique
The Wanderer
Leather Vest
--------
Item Level: 80
--------
{ Unique Modifier }
+138(100-150) to Ailment Threshold
{ Unique Modifier }
Ignore all Movement Penalties from Armour — Unscalable Value
--------
Some go to find themselves. Others, to lose themselves.`)
    const fixed = stats.find(f => f.text === 'Ignore all Movement Penalties from Armour')!
    expect(fixed.hidden).toBe('filters.hide_const_roll')
    expect(fixed.disabled).toBe(true)
  })
})
