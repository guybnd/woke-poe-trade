// A new PoE 2 profile's files over the day-one prices, and what they do with
// every item of testing/fixtures/drops/poe2-levels.json. The fixture's own
// levels (`s`) are held to an older generator (poe2/shadow/own2.ts), so they
// aren't compared. Importing the corpus runs its own check here too.
import fs from 'fs'
import path from 'path'
import { beforeAll, expect, it, vi } from 'vitest'
import { shallowRef } from 'vue'
import * as Data from '@/assets/data'
import { activeGame } from '@/web/woke/game'
import { matchItem2 } from '@/web/woke/loot-filter/poe2/match'
import { loadOwnTables, ownTables } from '@/web/woke/loot-filter/own-lists'
import { loadAffixTable } from '@/web/woke/loot-filter/id-mods'
import { lookups2 } from '@/web/woke/loot-filter/prices2'
import { filterNames, loadFilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import { DEFAULT_SAFETY2, safetyNet2 } from '@/web/woke/loot-filter/poe2/safety2'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { FakeHost } from '../../../../renderer/test/helpers/filter-host'
import { corpus2 } from '../../../../renderer/test/woke/poe2-strictness-corpus.test'
import { saveFresh } from './fresh'
import { loadLists } from './prices'
import { RENDERER, readJson, useGame } from './setup'

const sent = vi.hoisted(() => ({ host: null as FakeHost | null, prices: null as any }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: (name: string, args: Record<string, unknown>) => sent.host!.request(name, args) }))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: {} }))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: () => () => {} }))
vi.mock('@/web/woke/loot-filter/build-input', () => ({ useBuildRuleInput: () => shallowRef(null) }))
vi.mock('@/web/woke/loot-filter/active-filter', () => ({ publishActiveFilter () {} }))
vi.mock('@/web/woke/loot-filter/sounds', () => ({ customSoundsIn: () => [], installPackSounds: async () => 0 }))
vi.mock('@/web/woke/ui', () => ({ toast: () => {} }))
vi.mock('@/web/woke/loot-filter/prices', () => ({ useFilterPrices: () => sent.prices }))

beforeAll(async () => {
  await useGame('poe2')
  activeGame.value = 'poe2'
  await Promise.all([loadOwnTables(), loadAffixTable(), loadFilterNames()])
  expect(filterNames.value).not.toBeNull()
  // The gem lines were in when the store's lists were made.
  const { own } = await loadLists('poe2')
  const kinds = (t: any) => t.lists.map((l: any) => [...l, t.typeOf(...l)])
  expect(kinds(ownTables.value)).toEqual(kinds(own))

  // As prices.ts useFilterPrices2 makes them, from the day-one table.
  const day1 = readJson('public/data/poe2/day1-prices.json')
  const uniques = readJson('public/data/poe2/uniques.json').uniques
  const chaos = new Map<string, number>(day1.items.filter((r: any) => !r[2]).map((r: any) => [r[1], r[3] * day1.divineChaos]))
  const price = (n: string) => chaos.get(n) ?? null
  const l = lookups2({ exalt: 1, item: price, unique: price, uniquesOn: b => own.bases!().get(b) ?? [], restricted: n => Boolean(uniques[n]?.restricted), noDrop: n => Boolean(uniques[n]?.noDrop || uniques[n]?.removed), notAvg: new Set(), bossIn: new Set() })
  const lists = readLists2([...Data.ITEMS_ITERATOR('"namespace":"')] as any)
  const prices = { divine: day1.divineChaos, item: price, unique: price }
  sent.prices = {
    lookup: shallowRef(l.lookup),
    lootLookup: shallowRef(l.loot),
    safety: shallowRef(null),
    net2: shallowRef((doc: any) => safetyNet2(doc, { lists, prices, line: { on: true, minDiv: DEFAULT_SAFETY2.minDiv } })),
    pricedTypes: shallowRef(null),
    breakdown: shallowRef(l.breakdown),
    items: shallowRef([]),
    currentLeague: shallowRef('Test'),
    league: shallowRef('Test'),
    updatedAt: shallowRef(Date.now()),
    startedAt: shallowRef(null),
    divine: shallowRef(day1.divineChaos),
    wantPrices () {}
  }
})

it('poe2', async () => {
  const held = JSON.parse(fs.readFileSync(path.resolve(RENDERER, '../testing/fixtures/drops/poe2-levels.json'), 'utf8')) as Array<{ k: string, a: number }>
  const all = new Map(corpus2().map(x => [`${x.k}@${x.a}`, x.facts]))
  const facts = held.map(h => all.get(`${h.k}@${h.a}`)!)
  expect(facts.filter(f => !f).length).toBe(0)
  await saveFresh('poe2', host => { sent.host = host }, facts, (d, f) => matchItem2(d, f))
})
