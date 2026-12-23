// NOT RUN YET: written while the laptop couldn't run node, so there is no
// compose-fresh-poe1 or drops-poe1 file. `sh run.sh fresh-poe1` makes them; then take
// the #[ignore] off the tests in crates/loot/tests/drops.rs.
//
// The files the real filter store saves for a new profile (PoE 1), at every
// Strictness in both tunings and with Loot off, over the drop corpus's prices;
// and what each does with every item of testing/fixtures/drops/poe1-levels.json
// (all of poe1-drops.json, and a campaign's drops). As
// renderer/test/woke/filter-strictness-corpus.test.ts sets it up.
import fs from 'fs'
import path from 'path'
import { expect, it, vi } from 'vitest'
import { effectScope, reactive, shallowRef } from 'vue'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { useLootFilter } from '@/web/woke/loot-filter/store'
import { seedLootFilterWidget, type LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { matchItem, settleDoc } from '@/web/woke/loot-filter/match'
import { LEVEL_IDS } from '@/web/woke/loot-filter/strictness'
import { loadOwnTables } from '@/web/woke/loot-filter/own-lists'
import { loadCardFacts } from '@/web/woke/loot-filter/card-facts'
import { loadAffixTable } from '@/web/woke/loot-filter/id-mods'
import { clusterPrices } from '@/web/woke/loot-filter/cluster-ninja'
import { readClusterLines } from '@/web/woke/loot-filter/cluster-prices'
import { loadGameData } from '../../../../renderer/test/helpers/game-data'
import { fakeHost, type FakeHost } from '../../../../renderer/test/helpers/filter-host'
import { DROPS_DIR, dropFacts, fixedPrices, loadDrops, type Drop } from '../../../../renderer/test/helpers/drop-corpus'
import { answers } from './answers'
import { saveJson, saveTexts, type TextCase } from './save'

const sent = vi.hoisted(() => ({ host: null as FakeHost | null }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: (name: string, args: Record<string, unknown>) => sent.host!.request(name, args) }))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: {} }))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: () => () => {} }))
vi.mock('@/web/woke/loot-filter/build-input', () => ({ useBuildRuleInput: () => shallowRef(null) }))
vi.mock('@/web/woke/loot-filter/active-filter', () => ({ publishActiveFilter () {} }))
vi.mock('@/web/woke/loot-filter/sounds', () => ({ customSoundsIn: () => [], installPackSounds: async () => 0 }))
vi.mock('@/web/woke/ui', () => ({ toast: () => {} }))
vi.mock('@/web/woke/loot-filter/prices', () => import('../../../../renderer/test/helpers/fixed-prices-mock'))

const WAYS = [{ id: 'woke', tuning: 'woke' as const, loot: true }, { id: 'std', tuning: undefined, loot: true }, { id: 'loot off', tuning: undefined, loot: false }]

// The config is what the Rust test builds from: the parts a filter is made of.
const KEEP = ['presets', 'rules', 'edits', 'buildRules', 'safetyNet', 'netDismissed', 'ownBase'] as const

async function capture (): Promise<TextCase[]> {
  const out: TextCase[] = []
  for (const way of WAYS) {
    // A new profile each: nothing held over from the one before.
    const host = fakeHost()
    sent.host = host
    const scope = effectScope()
    const config = reactive(seedLootFilterWidget(1)) as LootFilterWidget
    config.ownBase = true
    config.folder = 'C:/filters'
    config.presets.currency.tuning = way.tuning
    config.presets.currency.on = way.loot
    const store = scope.run(() => useLootFilter(() => config))!
    await store.load()
    expect(store.error.value).toBeNull()
    expect(await store.save()).toBe(true)
    for (const level of LEVEL_IDS.keys()) {
      if (config.neversink.level !== level) expect(await store.setLevel(level)).not.toBeNull()
      const text = host.writes.at(-1)!.text
      expect(parseFilter(text).strictness).toBe(LEVEL_IDS[level])
      out.push({ id: `${way.id} ${level}`, input: { level, config: JSON.parse(JSON.stringify(Object.fromEntries(KEEP.map(k => [k, config[k]])))) }, text })
    }
    scope.stop()
  }
  return out
}

it('fresh-poe1', async () => {
  await loadGameData()
  await Promise.all([loadOwnTables(), loadCardFacts(), loadAffixTable()])
  const p = fixedPrices()
  clusterPrices.value = { league: p.league, ts: Date.now() + 365 * 24 * 3600e3, prices: readClusterLines(p.clusters) }
  const a = await capture()
  const b = await capture()
  saveTexts('compose-fresh-poe1', a, b)

  const corpus = loadDrops()
  const items = JSON.parse(fs.readFileSync(path.join(DROPS_DIR, 'poe1-levels.json'), 'utf8')) as Array<{ corpus?: number, item?: Drop['item'], area?: number, stack?: number }>
  expect(new Set(items.map(i => i.corpus).filter(i => i != null)).size).toBe(corpus.length)
  const facts = items.map(i => {
    const f = i.corpus != null ? dropFacts(corpus[i.corpus], 83) : dropFacts({ item: i.item, stack: i.stack, expect: 'Hidden' }, i.area!)
    // The stash doesn't say an unidentified item's drop tier: the lowest.
    if (f.identified === false && (f.rarity === 'Rare' || f.rarity === 'Magic') && f.unidentifiedItemTier == null) f.unidentifiedItemTier = 1
    return f
  })
  saveJson('drops-poe1', () => ({ facts, filters: a.map(x => ({ id: x.id, answers: answers(settleDoc(parseFilter(x.text)), facts, (d, f) => matchItem(d, f)) })) }))
})
