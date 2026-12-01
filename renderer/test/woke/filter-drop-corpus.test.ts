// The drop corpus (WOKEPOET-859, Guy's pick A on the NeverSink gap page):
// real PoE 1 drops, from Guy's stash, his trade sales and the item fixtures,
// each with the step it should land on. The real filter store builds the
// filter a fresh profile gets (our own filter, Regular, Loot and Equipment
// on, the safety net on) over a frozen price snapshot, saves it, and every
// drop goes through the file the game would read.
//
// A drop on another step fails with its name: either the filter broke, or
// the change was meant and the drop's `expect` in
// testing/fixtures/drops/poe1-drops.json moves with it (say why in `why`).
// WOKE_DROPS_OUT=<file> writes every drop's step for review (and, beside
// it, the saved filter and the Loot tab's rows). WOKE_DROPS_ACCEPT=1 writes
// the steps the filter gives now into the corpus: for a change that moves
// steps on purpose, so the diff shows which drops moved.
import fs from 'fs'
import path from 'path'
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { computed, reactive, shallowRef } from 'vue'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import type { UniqueRule } from '@/web/woke/loot-filter/economy'
import { useLootFilter } from '@/web/woke/loot-filter/store'
import { seedLootFilterWidget } from '@/web/woke/loot-filter/widget'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { runDrops } from '@/web/woke/loot-filter/shower'
import { stepOf } from '@/web/woke/loot-filter/step-pile'
import { loadOwnTables } from '@/web/woke/loot-filter/own-lists'
import { loadCardFacts } from '@/web/woke/loot-filter/card-facts'
import { loadAffixTable } from '@/web/woke/loot-filter/id-mods'
import { clusterPrices } from '@/web/woke/loot-filter/cluster-ninja'
import { scaled, stacksFor } from '@/web/woke/loot-filter/currency-weights'
import { readClusterLines } from '@/web/woke/loot-filter/cluster-prices'
import { loadGameData } from '../helpers/game-data'
import { fakeHost } from '../helpers/filter-host'
import type { FakeHost } from '../helpers/filter-host'
import { DROPS_DIR, STEP_NAMES, dropFacts, dropLabel, fixedPrices, loadDrops } from '../helpers/drop-corpus'

const sent = vi.hoisted(() => ({ host: null as FakeHost | null }))

vi.mock('@/web/woke/shared/host', () => ({ hostRequest: (name: string, args: Record<string, unknown>) => sent.host!.request(name, args) }))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: {} }))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: () => () => {} }))
vi.mock('@/web/woke/loot-filter/build-input', () => ({ useBuildRuleInput: () => shallowRef(null) }))
vi.mock('@/web/woke/loot-filter/active-filter', () => ({ publishActiveFilter () {} }))
vi.mock('@/web/woke/loot-filter/sounds', () => ({ customSoundsIn: () => [], installPackSounds: async () => 0 }))
vi.mock('@/web/woke/ui', () => ({ toast: () => {} }))
// The app's prices, from the frozen snapshot instead of poe.ninja: the same
// lookups useFilterPrices makes, without day-1 fill-ins (the snapshot has
// every line) so the expected steps never move with a new day-1 table.
vi.mock('@/web/woke/loot-filter/prices', async () => {
  const economy = await import('@/web/woke/loot-filter/economy')
  const random = await import('@/web/woke/loot-filter/random-drops')
  const { uniquesOnBase } = await import('@/web/woke/shared/uniques-on-base')
  const { fixedPrices: fixed } = await import('../helpers/drop-corpus')
  const fs = await import('fs')
  const path = await import('path')
  const tips = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, `../../public/data/tips/${f}.json`), 'utf8'))
  const p = fixed()
  const drops = tips('drops')
  const tiers = tips('unique-drop-tiers')
  const onBase = random.randomDropsOnBase(drops)
  const boss = random.bossDrop(drops)
  return {
    useFilterPrices: (rule: () => UniqueRule, notAvg: () => string[] = () => [], bossIn: () => string[] = () => []) => ({
      lookup: computed(() => economy.priceLookup(p.items, onBase, rule())),
      lootLookup: computed(() => economy.dropLookup(p.items, onBase, tiers, new Set(notAvg()), uniquesOnBase, boss, new Set(bossIn()))),
      safety: computed(() => economy.safetyLookup(p.items, onBase)),
      pricedTypes: computed(() => new Set(p.items.map(i => i.type))),
      breakdown: computed(() => economy.priceBreakdown(p.items, uniquesOnBase)),
      items: computed(() => p.items),
      currentLeague: shallowRef(p.league),
      // Fresh, as a new install's are: the store's "prices too old" never kicks in.
      updatedAt: shallowRef(Date.now()),
      league: shallowRef(p.league),
      divine: shallowRef(p.divine),
      wantPrices () {}
    })
  }
})

const OUT = process.env.WOKE_DROPS_OUT

let doc: FilterDoc

beforeAll(async () => {
  await loadGameData()
  await Promise.all([loadOwnTables(), loadCardFacts(), loadAffixTable()])
  const p = fixedPrices()
  clusterPrices.value = { league: p.league, ts: Date.now() + 365 * 24 * 3600e3, prices: readClusterLines(p.clusters) }
  const host = fakeHost()
  sent.host = host
  // A fresh profile: what a new install seeds, on our own filter.
  const config = reactive(seedLootFilterWidget(1)) as LootFilterWidget
  config.ownBase = true
  config.folder = 'C:/filters'
  const store = useLootFilter(() => config)
  await store.load()
  expect(store.error.value).toBeNull()
  expect(await store.save()).toBe(true)
  const written = host.writes.at(-1)!
  doc = parseFilter(written.text)
  if (OUT) {
    fs.writeFileSync(path.resolve(OUT.replace(/.json$/, '.filter')), written.text)
    const c = scaled(config.presets.currency, doc.strictness ?? null)
    fs.writeFileSync(path.resolve(OUT.replace(/.json$/, '.rows.json')), JSON.stringify(store.currencyItems.value.map(it => ({ name: it.name, bt: it.bt, cat: it.cat, cls: it.cls, chaos: it.chaos, est: it.est, stacks: stacksFor(it, c) }))))
  }
}, 120_000)

describe('real PoE 1 drops land on their step (fresh profile, fixed prices)', () => {
  it('every drop', () => {
    const drops = loadDrops()
    expect(drops.length).toBeGreaterThan(300)
    const shown = runDrops(doc, drops.map((d, i) => ({ id: i, label: dropLabel(d), facts: dropFacts(d) })))
    const rows = drops.map((d, i) => ({ label: dropLabel(d), expect: d.expect, got: STEP_NAMES[stepOf(shown[i])], rule: `${shown[i].type ?? '(none)'}/${shown[i].tier ?? ''}` }))
    if (OUT) fs.writeFileSync(path.resolve(OUT), JSON.stringify(rows, null, 1))
    if (process.env.WOKE_DROPS_ACCEPT === '1') {
      drops.forEach((d, i) => { d.expect = rows[i].got })
      fs.writeFileSync(path.join(DROPS_DIR, 'poe1-drops.json'), '[\n' + drops.map(d => JSON.stringify(d)).join(',\n') + '\n]\n')
      return
    }
    // Nothing falls to the pink catch-all: every real drop has a rule of its own.
    expect(rows.filter(r => r.rule === 'woke->rest/unknown').map(r => r.label)).toEqual([])
    expect(rows.filter(r => r.got !== r.expect).map(r => `${r.label}: expected ${r.expect}, got ${r.got} (${r.rule})`)).toEqual([])
  })
})
