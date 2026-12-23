/* eslint-disable @typescript-eslint/no-explicit-any -- filters read by name */
// PoE 2's site has no place for some of PoE 1's filters, and the request leaves
// those out. Nothing a PoE 2 price check offers may be one of them: a ticked
// row would be dropped without a word.
import { afterAll, beforeAll, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, fixtureFiles, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }), poeWebApi: () => 'www.pathofexile.com' }))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
  useGameReader(POE2_READER)
  usePoe2PriceRows(POE2_PRICE_ROWS)
}, 60_000)
afterAll(() => { usePoe2PriceRows(null); Data.useGameData('poe1') })

const names = (req: any): string[] => Object.values<any>(req.query.filters ?? {}).flatMap(g => Object.keys(g.filters))

// Hidden "not foulborn, not vestigial, not split" on PoE 1's searches: PoE 2 has
// none of the three. "Chaos or Divine" searches any currency there.
const NOT_IN_POE2 = new Set(['foulborn_item', 'vestigial', 'split', 'price'])

it.each([['as it opens', false], ['with everything ticked', true]])('every PoE 2 item, %s, keeps all its filters', (_how, all) => {
  const lost: Record<string, string[]> = {}
  // An outdated tablet the reader doesn't know.
  for (const file of fixtureFiles('poe2', '.txt').filter(f => f !== 'TwoLineOneImplicitItem.txt')) {
    for (const preset of createPresets(parseItem(fixture(`poe2/${file}`)), OPTS).presets) {
      if (all) {
        for (const f of Object.values<any>(preset.filters)) if (f && typeof f === 'object' && f.disabled === true) f.disabled = false
        for (const s of preset.stats) if (!s.group) s.disabled = false
      }
      const req = createTradeRequest(preset.filters, preset.stats)
      const kept = names(toPoe2Request(req))
      for (const n of names(req)) if (!NOT_IN_POE2.has(n) && !kept.includes(n) && !lost[n]?.includes(file)) (lost[n] ??= []).push(file)
    }
  }
  expect(lost).toEqual({})
})
