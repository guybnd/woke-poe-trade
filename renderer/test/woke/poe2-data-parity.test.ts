// PoE 2's item and stat data is built by our own script from RePoE and the
// trade site (scripts/refresh-poe2-data.mjs, WOKEPOET-885). Every real PoE 2
// copy in testing/fixtures/poe2 must read the same as it did on the data that
// was there before: same base, same mods, same trade search. The snapshot
// (testing/fixtures/poe2-parity/parse.json) was taken on the old data; a data
// rebuild that changes how an item reads fails here.
//
// A rebuild that rightly changes a read (a new league's wording): look at the
// diff, then rewrite the snapshot with WOKE_WRITE_PARITY=1 and say why in the PR.
import fs from 'fs'
import path from 'path'
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { FIXTURES, fixture, fixtureFiles, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { Poe2ModTiers, type Poe2ModTierFile } from '@/assets/data/poe2/mod-tiers'
import { POE2_READER } from '@/parser/poe2/steps'
import type { ParsedItem } from '@/parser'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { ItemFilters, StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
/* eslint-enable import-x/first */

const SNAPSHOT = path.join(FIXTURES, 'poe2-parity/parse.json')
const KINDS = path.join(FIXTURES, 'poe2-parity/kinds.json')
const DATA = path.join(__dirname, '../../public/data/poe2')
const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
// The reader can't read this old Delirium tablet (poe2-reader.test.ts).
const KNOWN_GAPS = new Set(['TwoLineOneImplicitItem.txt'])

function summary (item: ParsedItem) {
  const { presets } = createPresets(item, OPTS)
  return {
    item: { namespace: item.info.namespace, name: item.info.name, refName: item.info.refName, tradeTag: item.info.tradeTag ?? null },
    category: item.category ?? null,
    rarity: item.rarity ?? null,
    itemLevel: item.itemLevel ?? null,
    mapTier: item.mapTier ?? null,
    mods: item.statsByType.map(s => ({
      ref: s.stat.ref,
      type: s.type,
      trade: s.stat.trade.ids,
      values: s.sources.map(x => x.contributes?.value ?? null)
    })),
    unknown: item.unknownModifiers.map(u => u.text),
    // Every preset, every mod filter ticked: the searches the price check can send.
    searches: presets.map(p => {
      const stats = (p.stats as StatFilter[]).map(s => ({ ...s, disabled: false }))
      return toPoe2Request(createTradeRequest(p.filters as ItemFilters, stats))
    })
  }
}

describe('PoE 2 data rebuild: real items read as before', () => {
  const now: Record<string, unknown> = {}
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    for (const f of fixtureFiles('poe2', '.txt')) {
      if (!KNOWN_GAPS.has(f)) now[f] = JSON.parse(JSON.stringify(summary(parseItem(fixture(`poe2/${f}`)))))
    }
    if (process.env.WOKE_WRITE_PARITY) {
      fs.mkdirSync(path.dirname(SNAPSHOT), { recursive: true })
      fs.writeFileSync(SNAPSHOT, JSON.stringify(now, null, 1) + '\n')
    }
  })
  afterAll(() => { useGameReader(null); Data.useGameData('poe1') })

  it('reads every copy the way the snapshot does', () => {
    const before = JSON.parse(fs.readFileSync(SNAPSHOT, 'utf8')) as Record<string, unknown>
    expect(Object.keys(now).sort()).toEqual(Object.keys(before).sort())
    for (const f of Object.keys(before)) expect(now[f], f).toEqual(before[f])
  })
})

// The mod tier tables pick a base's page by its tags (mod-tiers.ts kindOf), so
// every base must land on the same page as before.
describe('PoE 2 data rebuild: every base keeps its mod tier page', () => {
  it('kindOf of every base is what the snapshot has', () => {
    const tiers = new Poe2ModTiers(JSON.parse(fs.readFileSync(path.join(DATA, 'mod-tiers.json'), 'utf8')) as Poe2ModTierFile)
    const items = fs.readFileSync(process.env.WOKE_PARITY_ITEMS ?? path.join(DATA, 'en/items.ndjson'), 'utf8').split(/\r?\n/).filter(Boolean)
      .map(l => JSON.parse(l) as { name: string, namespace: string, tags?: string[], craftable?: { category: string } })
    const now: Record<string, string | null> = {}
    for (const i of items) {
      if (i.namespace !== 'ITEM' || !i.craftable) continue
      now[`${i.name}|${i.craftable.category}`] = tiers.kindOf({ name: i.name, category: i.craftable.category, tags: i.tags })
    }
    if (process.env.WOKE_WRITE_PARITY) fs.writeFileSync(KINDS, JSON.stringify(now, null, 1) + '\n')
    expect(now).toEqual(JSON.parse(fs.readFileSync(KINDS, 'utf8')))
  })
})
