// A new PoE 1 profile's files over the drop corpus's prices, and what they do
// with every item of testing/fixtures/drops/poe1-levels.json (all of
// poe1-drops.json, and a campaign's drops). Set up as
// renderer/test/woke/filter-strictness-corpus.test.ts does.
import fs from 'fs'
import path from 'path'
import { expect, it, vi } from 'vitest'
import { shallowRef } from 'vue'
import { matchItem } from '@/web/woke/loot-filter/match'
import { loadOwnTables } from '@/web/woke/loot-filter/own-lists'
import { loadAffixTable } from '@/web/woke/loot-filter/id-mods'
import { clusterPrices } from '@/web/woke/loot-filter/cluster-ninja'
import { readClusterLines } from '@/web/woke/loot-filter/cluster-prices'
import type { FakeHost } from '../../../../renderer/test/helpers/filter-host'
import { DROPS_DIR, dropFacts, fixedPrices, loadDrops, type Drop } from '../../../../renderer/test/helpers/drop-corpus'
import { saveFresh } from './fresh'
import { loadCards } from './prices'
import { useGame } from './setup'

const sent = vi.hoisted(() => ({ host: null as FakeHost | null }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: (name: string, args: Record<string, unknown>) => sent.host!.request(name, args) }))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: {} }))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: () => () => {} }))
vi.mock('@/web/woke/loot-filter/build-input', () => ({ useBuildRuleInput: () => shallowRef(null) }))
vi.mock('@/web/woke/loot-filter/active-filter', () => ({ publishActiveFilter () {} }))
vi.mock('@/web/woke/loot-filter/sounds', () => ({ customSoundsIn: () => [], installPackSounds: async () => 0 }))
vi.mock('@/web/woke/ui', () => ({ toast: () => {} }))
vi.mock('@/web/woke/loot-filter/prices', () => import('../../../../renderer/test/helpers/fixed-prices-mock'))

it('poe1', async () => {
  await useGame('poe1')
  await Promise.all([loadOwnTables(), loadAffixTable()])
  loadCards()
  const p = fixedPrices()
  clusterPrices.value = { league: p.league, ts: Date.now() + 365 * 24 * 3600e3, prices: readClusterLines(p.clusters) }

  const corpus = loadDrops()
  const items = JSON.parse(fs.readFileSync(path.join(DROPS_DIR, 'poe1-levels.json'), 'utf8')) as Array<{ corpus?: number, item?: Drop['item'], area?: number, stack?: number }>
  expect(new Set(items.map(i => i.corpus).filter(i => i != null)).size).toBe(corpus.length)
  const facts = items.map(i => {
    const f = i.corpus != null ? dropFacts(corpus[i.corpus], 83) : dropFacts({ item: i.item, stack: i.stack, expect: 'Hidden' }, i.area!)
    // The stash doesn't say an unidentified item's drop tier: the lowest.
    if (f.identified === false && (f.rarity === 'Rare' || f.rarity === 'Magic') && f.unidentifiedItemTier == null) f.unidentifiedItemTier = 1
    return f
  })
  await saveFresh('poe1', host => { sent.host = host }, facts, (d, f) => matchItem(d, f))
})
