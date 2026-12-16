// Strictness corpus (Guy 2026-12-01): real PoE 1 items, each labelled with
// the strictest level our own filter should still show it at, checked at
// every level a fresh profile can pick (Soft .. Uber plus). Who each level is
// for (Guy): Soft through Strict the campaign into yellow maps, Very strict
// red maps, Uber and Uber plus the high end.
//
// testing/fixtures/drops/poe1-levels.json, one item a line:
//   - {"corpus": i}: drop i of poe1-drops.json (Guy's stash and sales, the
//     item fixtures), on the ground of a T16 map;
//   - {"item", "area"}: what a new player sees on the way from Act 1 into
//     yellow maps (helpers/campaign-drops.ts), at that area level.
// `show`: the strictest level it should show at (0 Soft .. 6 Uber plus, -1
// never). `now`: where the filter shows it today when that isn't `show` yet,
// an open question for Guy (`why` says what's wanted); the test holds the
// filter to `now` so a change either way is seen.
//
// The real filter store builds a fresh profile's filter (our own filter,
// Loot and Equipment on) over the drop corpus's frozen prices, then each
// level as the Strictness slider saves it. Each level must show exactly the
// items labelled for it, every item must show at every level below its
// strictest, and each level must show fewer than the one before.
//
// WOKE_LEVELS_ACCEPT=1 writes what the filter does now: into `show` for
// settled items, into `now` for open ones (dropped once it meets `show`).
// For a change that moves items on purpose, so the diff shows which moved. WOKE_LEVELS_GEN=1 rebuilds the file from the drop corpus and
// campaign-drops.ts with the recommended labels.
import fs from 'fs'
import path from 'path'
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { reactive, shallowRef } from 'vue'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { useLootFilter } from '@/web/woke/loot-filter/store'
import { seedLootFilterWidget } from '@/web/woke/loot-filter/widget'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { matchItem, settleDoc } from '@/web/woke/loot-filter/match'
import { LEVEL_IDS, LEVEL_NAMES } from '@/web/woke/loot-filter/strictness'
import { loadOwnTables } from '@/web/woke/loot-filter/own-lists'
import { loadCardFacts } from '@/web/woke/loot-filter/card-facts'
import { loadAffixTable } from '@/web/woke/loot-filter/id-mods'
import { clusterPrices } from '@/web/woke/loot-filter/cluster-ninja'
import { readClusterLines } from '@/web/woke/loot-filter/cluster-prices'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { loadGameData } from '../helpers/game-data'
import { fakeHost } from '../helpers/filter-host'
import type { FakeHost } from '../helpers/filter-host'
import { DROPS_DIR, dropFacts, dropLabel, fixedPrices, loadDrops } from '../helpers/drop-corpus'
import type { Drop, SourceItem } from '../helpers/drop-corpus'
import { campaignDrops, recommend } from '../helpers/campaign-drops'
import type { TuningId } from '@/web/woke/loot-filter/tuning'
import { neverSinkLatest, LEVELS as NS_LEVELS } from '../helpers/neversink'

const sent = vi.hoisted(() => ({ host: null as FakeHost | null }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: (name: string, args: Record<string, unknown>) => sent.host!.request(name, args) }))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: {} }))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: () => () => {} }))
vi.mock('@/web/woke/loot-filter/build-input', () => ({ useBuildRuleInput: () => shallowRef(null) }))
vi.mock('@/web/woke/loot-filter/active-filter', () => ({ publishActiveFilter () {} }))
vi.mock('@/web/woke/loot-filter/sounds', () => ({ customSoundsIn: () => [], installPackSounds: async () => 0 }))
vi.mock('@/web/woke/ui', () => ({ toast: () => {} }))
vi.mock('@/web/woke/loot-filter/prices', () => import('../helpers/fixed-prices-mock'))

interface LevelItem {
  corpus?: number
  item?: SourceItem
  area?: number
  stack?: number
  group: string
  show: number
  now?: number
  why?: string
  // NeverSink's newest filter (testing/fixtures/filters/neversink-latest, its prices
  // baked in): the strictest of its levels the item shows at, for comparing
  // (Guy 2026-12-02). Written by GEN and ACCEPT, not checked.
  ns?: number
  // Where the default tuning (Standard, tuning.ts) shows it: held
  // like `show`, written by GEN and ACCEPT. `show`/`now` are Woke tuned's.
  std?: number
}

const FILE = path.join(DROPS_DIR, 'poe1-levels.json')
// The most item-levels the default tuning may be from NeverSink (see above).
// +23 on purpose (Guy 2026-12-16, WOKEPOET-1025): mechanic splinters and
// lifeforce, and drop tier 3+ rares, show through Very strict where NeverSink stops sooner.
// +98 on purpose (Guy 2026-12-17, WOKEPOET-1036): plain utility flasks in maps
// 75+ hide from Strict where NeverSink shows them to Strict or Very strict.
// +37 on purpose (Guy 2026-12-17, WOKEPOET-1037): Very strict's gear line 44 -> 31,
// so magic gear with marked mods and low-tier rares show one level longer than NeverSink.
// +34 on purpose (Guy 2026-12-17): rings, belts and amulets are rank 1 (but
// Iron and Paua Ring and the regen amulets), so their rares show longer than NeverSink's.
const STD_GAP_BUDGET = 6879
const LEVELS = LEVEL_IDS.length

// Each level's filter, per tuning (Guy 2026-12-02: the default as close to
// NeverSink as we can get, his own tuning as Woke tuned).
const docsBy: Record<TuningId, FilterDoc[]> = { woke: [], std: [] }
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
  // Each level as the Strictness slider saves it, in each tuning.
  for (const t of ['woke', 'std'] as TuningId[]) {
    config.presets.currency.tuning = t === 'std' ? undefined : t
    await store.load()
    expect(await store.save()).toBe(true)
    for (let lvl = 0; lvl < LEVELS; lvl++) {
      if (config.neversink.level !== lvl) expect(await store.setLevel(lvl)).not.toBeNull()
      docsBy[t][lvl] = settleDoc(parseFilter(host.writes.at(-1)!.text))
      expect(docsBy[t][lvl].strictness).toBe(LEVEL_IDS[lvl])
    }
  }
}, 300_000)

// A corpus drop's group, for the report: what kind of item it is.
function corpusGroup (f: ItemFacts): string {
  const cls = f.itemClass ?? ''
  if (f.rarity === 'Unique') return 'uniques'
  if (cls === 'Divination Cards') return 'cards'
  if (/Gems$/.test(cls)) return 'gems'
  if (cls === 'Maps') return 'maps'
  if (cls === 'Map Fragments' || cls === 'Misc Map Items' || cls === 'Vault Keys') return 'fragments'
  if (/Currency/.test(cls)) return 'currency'
  if (/Flasks|Tinctures/.test(cls)) return 'flasks'
  if (/Jewels/.test(cls)) return 'jewels'
  if (f.rarity === 'Rare') return 'gear-rare'
  return 'other'
}

// The strictest level an item shows at, -1 when hidden at Soft too.
const shownAt = (row: boolean[]) => row.lastIndexOf(true)

// Shown or not at each level. Faint shows a hidden pile faintly: the Loot
// tab counts it as off, so does this. `unsure`: items whose verdict hangs on
// a rule the facts can't settle (it would flip had that rule taken them).
const unsure: string[] = []
function run (items: Array<{ drop: Drop, area: number }>, docs: FilterDoc[] = docsBy.woke): boolean[][] {
  return items.map(({ drop, area }) => {
    const facts = dropFacts(drop, area)
    // The stash doesn't say an unidentified item's drop tier: the lowest.
    if (facts.identified === false && (facts.rarity === 'Rare' || facts.rarity === 'Magic') && facts.unidentifiedItemTier == null) facts.unidentifiedItemTier = 1
    return docs.map((doc, lvl) => {
      const m = matchItem(doc, facts, { brief: true })
      const shown = m.visibility !== 'Hide' && m.final?.block.tier !== 'faint'
      if (m.uncertain.some(u => (u.block.visibility !== 'Hide' && u.block.tier !== 'faint') !== shown)) unsure.push(`${dropLabel(drop)} at area ${area}, ${LEVEL_NAMES[lvl]}`)
      return shown
    })
  })
}

// NeverSink's level per item (no assertions: it's the yardstick).
function nsLevels (items: Array<{ drop: Drop, area: number }>): number[] {
  const docs = NS_LEVELS.map(l => settleDoc(parseFilter(neverSinkLatest(l))))
  return items.map(({ drop, area }) => {
    const facts = dropFacts(drop, area)
    if (facts.identified === false && (facts.rarity === 'Rare' || facts.rarity === 'Magic') && facts.unidentifiedItemTier == null) facts.unidentifiedItemTier = 1
    return shownAt(docs.map(doc => matchItem(doc, facts, { brief: true }).visibility !== 'Hide'))
  })
}

const asDrop = (it: LevelItem, corpus: Drop[]): { drop: Drop, area: number } =>
  it.corpus != null ? { drop: corpus[it.corpus], area: 83 } : { drop: { item: it.item, stack: it.stack, expect: 'Hidden' }, area: it.area! }

const write = (items: LevelItem[]) => fs.writeFileSync(FILE, '[\n' + items.map(i => JSON.stringify(i)).join(',\n') + '\n]\n')

describe('strictness corpus: each level shows what it should (fresh profile, fixed prices)', () => {
  it('every item at every level', () => {
    const corpus = loadDrops()
    if (process.env.WOKE_LEVELS_GEN === '1') {
      const camp = campaignDrops()
      const all = [...corpus.map(drop => ({ drop, area: 83 })), ...camp.map(c => ({ drop: { item: c.item, stack: c.stack, expect: 'Hidden' as const }, area: c.area }))]
      const rows = run(all)
      const std = run(all, docsBy.std).map(shownAt)
      const ns = nsLevels(all)
      write([
        ...corpus.map((d, i) => ({ corpus: i, group: corpusGroup(dropFacts(d)), show: shownAt(rows[i]), ns: ns[i], std: std[i] })),
        ...camp.map((c, i) => {
          const now = shownAt(rows[corpus.length + i])
          const r = recommend(c.group, c.area, now)
          return { item: c.item, area: c.area, ...(c.stack ? { stack: c.stack } : {}), group: c.group, show: r.show, ...(r.show !== now ? { now, why: r.why } : {}), ns: ns[corpus.length + i], std: std[corpus.length + i] }
        })
      ])
      return
    }
    const items = JSON.parse(fs.readFileSync(FILE, 'utf8')) as LevelItem[]
    expect(items.length).toBeGreaterThan(1000)
    const rows = run(items.map(it => asDrop(it, corpus)))
    const stdRows = run(items.map(it => asDrop(it, corpus)), docsBy.std)
    const label = (it: LevelItem) => `${dropLabel(asDrop(it, corpus).drop)}${it.area != null ? ` at area ${it.area}` : ''}`
    if (process.env.WOKE_LEVELS_ACCEPT === '1') {
      // `show` stays what's wanted: only `now` follows the filter.
      const ns = nsLevels(items.map(it => asDrop(it, corpus)))
      write(items.map((it, i) => ({ ...it, ns: ns[i], std: shownAt(stdRows[i]) })).map((it, i) => {
        const got = shownAt(rows[i])
        if (it.now == null) return { ...it, show: got }
        const rest: LevelItem = { ...it, now: got }
        if (got === it.show) { delete rest.now; delete rest.why }
        return rest
      }))
      return
    }
    // Every verdict is the filter's own, not a guess over facts it lacks.
    expect(unsure).toEqual([])
    // An item shows at every level below the strictest it shows at.
    expect(items.flatMap((it, i) => rows[i].slice(0, shownAt(rows[i]) + 1).includes(false) ? [`${label(it)}: ${rows[i].map(s => s ? 'shown' : 'hidden').join(', ')}`] : [])).toEqual([])
    // Each level shows exactly what's labelled for it.
    for (let lvl = 0; lvl < LEVELS; lvl++) {
      const wrong = items.flatMap((it, i) => {
        const want = it.now ?? it.show
        return rows[i][lvl] === (want >= lvl) ? [] : [`${label(it)}: ${rows[i][lvl] ? 'shown' : 'hidden'}, labelled ${want < 0 ? 'never shown' : `up to ${LEVEL_NAMES[want]}`}`]
      })
      expect(wrong, `at ${LEVEL_NAMES[lvl]}`).toEqual([])
    }
    // The default tuning: each item where it was held (moves on purpose: ACCEPT).
    expect(items.flatMap((it, i) => shownAt(stdRows[i]) === it.std ? [] : [`${label(it)}: Standard shows it up to ${shownAt(stdRows[i])}, held at ${it.std}`])).toEqual([])
    // How far the default is from NeverSink: over every group and level, the
    // items one shows and the other doesn't. Only ever goes down.
    const gap = items.reduce((n, it) => n + Math.abs((it.std ?? -1) - (it.ns ?? -1)), 0)
    console.log(`Standard vs NeverSink 8.21.2: ${gap} item-levels apart`)
    expect(gap).toBeLessThanOrEqual(STD_GAP_BUDGET)
    // Stricter shows less, in maps and in the campaign alike.
    for (const part of [(it: LevelItem) => it.corpus != null, (it: LevelItem) => it.corpus == null]) {
      const counts = Array.from({ length: LEVELS }, (_, lvl) => items.filter((it, i) => part(it) && rows[i][lvl]).length)
      for (let lvl = 1; lvl < LEVELS; lvl++) expect(counts[lvl], `${LEVEL_NAMES[lvl]} shows fewer than ${LEVEL_NAMES[lvl - 1]}`).toBeLessThan(counts[lvl - 1])
    }
  }, 120_000)
})
