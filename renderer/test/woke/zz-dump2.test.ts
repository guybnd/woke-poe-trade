import { describe, it, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))
/* eslint-disable */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { type StatFilter } from '@/web/price-check/filters/interfaces'
import { sideOf } from '@/web/price-check/filters/affix-sides'
import { affixSlots } from '@/web/price-check/filters/create-stat-filters'
import { removableSide } from '@/web/woke/price-insight/remove-mod'
const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

describe('poe2', () => {
  beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en'); useGameReader(POE2_READER); usePoe2PriceRows(POE2_PRICE_ROWS) })
  afterAll(async () => { usePoe2PriceRows(null); useGameReader(null); Data.useGameData('poe1'); await Data.init('en') })
  for (const f of ['TabletCorruptedFiveMods.txt', 'TabletRareRemnant.txt', 'RareRubyInstilled.txt', 'RareRubyJewel.txt', 'RareTimeLostSapphire.txt', 'BowThreeAugments.txt', 'RareStaffSanctified.txt', 'ItemAllTheModifierTypes.txt', 'ArmourHighValueRareItem.txt', 'RareBuckler.txt', 'WaystoneMagic.txt', 'RareWaystoneT15Corrupted.txt', 'RareMap.txt', 'CharmQuality.txt', 'MagicRingLifeCast.txt']) {
    it(f, () => {
      const item = parseItem(fixture('poe2/' + f))
      console.log('=== ' + f, item.category, item.rarity, 'corrupted', item.isCorrupted, 'slots', JSON.stringify(affixSlots(item)))
      console.log('  mods', item.newMods.map(m => `${m.info.type}/${m.info.generation ?? '-'}/${m.info.origin ?? ''}/${m.info.name ?? ''}`).join(' | '))
      const out = createPresets(item, OPTS)
      const active = out.presets.find(p => p.id === out.active)!
      for (const r of active.stats.filter((s): s is StatFilter => !s.group)) {
        const s = sideOf(r); if (s || r.sources.length > 1) console.log('   ', JSON.stringify(r.text), r.tradeId[0], 'side', s, 'rm', removableSide(r, item), 'srcs', r.sources.length)
      }
    })
  }
})
