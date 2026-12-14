// PoE 2's safety net follows prices into the file by itself, as PoE 1's does
// (filter-price-flows.test.ts). PoE 2's net reads `net2`, not `safety`: the
// auto-save once waited for `safety`, which PoE 2 never has.
import { describe, it, expect, vi, beforeAll, afterAll, beforeEach, afterEach } from 'vitest'
import { effectScope, nextTick, reactive, ref, shallowRef } from 'vue'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { useLootFilter } from '@/web/woke/loot-filter/store'
import { initLootFilterWidget } from '@/web/woke/loot-filter/widget'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { SAFETY_RULE_TYPE } from '@/web/woke/loot-filter/safety'
import type { NetList } from '@/web/woke/loot-filter/safety'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { activeGame } from '@/web/woke/game'
import { ECONOMY_GROUPS, applyPriceMoves, isVolatile, mergeMoves, planRetier, priceLookup, priceSwing, swingText } from '@/web/woke/loot-filter/economy'
import type { PriceLookup, PriceMove } from '@/web/woke/loot-filter/economy'
import { loadGameData } from '../helpers/game-data'
import { fakeHost } from '../helpers/filter-host'
import type { FakeHost } from '../helpers/filter-host'

const sent = vi.hoisted(() => ({ chat: [] as string[], log: null as null | ((lines: unknown[]) => void), host: null as FakeHost | null, toasts: [] as string[] }))

vi.mock('@/web/woke/shared/host', () => ({ hostRequest: (name: string, args: Record<string, unknown>) => sent.host!.request(name, args) }))
vi.mock('@/web/background/IPC', () => ({
  MainProcess: {
    sendEvent: (e: { payload: { text: string } }) => { sent.chat.push(e.payload.text) },
    onEvent: () => ({ abort () {} })
  },
  Host: {}
}))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: (fn: (lines: unknown[]) => void) => { sent.log = fn; return () => {} } }))
vi.mock('@/web/woke/loot-filter/build-input', () => ({ useBuildRuleInput: () => ref(null) }))
vi.mock('@/web/woke/loot-filter/prices', () => ({ useFilterPrices: () => P }))
vi.mock('@/web/woke/loot-filter/active-filter', () => ({ publishActiveFilter () {} }))
vi.mock('@/web/woke/loot-filter/sounds', () => ({ customSoundsIn: () => [], installPackSounds: async () => 0 }))
vi.mock('@/web/woke/ui', () => ({ toast: (text: string) => { sent.toasts.push(text) } }))

const P = {
  lookup: shallowRef<PriceLookup | null>(null),
  // The Loot tab's lookup follows the test's prices too.
  get lootLookup () { return P.lookup },
  safety: shallowRef<PriceLookup | null>(null),
  net2: shallowRef<((doc: FilterDoc) => NetList) | null>(null),
  currentLeague: shallowRef<string | null>('Allflame'),
  updatedAt: shallowRef<number | null>(null),
  wantPrices () {}
}

const OUTPUT = 'NeverSink (woke).filter'
const SOURCE = [
  'Show # $type->divination $tier->t1',
  '\tClass == "Divination Cards"',
  '\tBaseType == "House of Mirrors" "The Doctor"',
  '\tSetFontSize 45',
  '',
  'Show # $type->divination $tier->t2',
  '\tClass == "Divination Cards"',
  '\tBaseType == "The Hermit" "The Lover"',
  '\tSetFontSize 40',
  '',
  'Hide # $type->divination $tier->t3',
  '\tClass == "Divination Cards"',
  '\tBaseType == "Rain of Chaos" "The Carrion Crow"',
  ''
].join('\n')

const prices = (list: Record<string, number>): PriceLookup => (_, base) => list[base] != null ? { chaos: list[base], thin: false } : null
const VALUABLE = prices({ 'House of Mirrors': 1000, 'The Doctor': 900, 'The Hermit': 50, 'The Lover': 40, 'Rain of Chaos': 300, 'The Carrion Crow': 0.01 })

let host: FakeHost
beforeAll(loadGameData)
beforeAll(() => { lootGame.value = 'poe2'; activeGame.value = 'poe2' })
afterAll(() => { lootGame.value = 'poe1'; activeGame.value = 'poe1' })
beforeEach(() => {
  host = fakeHost()
  sent.host = host
  sent.chat = []
  sent.toasts = []
  P.lookup.value = null
  P.safety.value = null
  P.net2.value = null
  P.currentLeague.value = 'Allflame'
  P.updatedAt.value = null
})
afterEach(() => {
  vi.useRealTimers()
  scopes.splice(0).forEach(s => { s.stop() })
})

// Each test's stores stop with it: they all watch the same fake prices.
const scopes: Array<ReturnType<typeof effectScope>> = []
function make (config: () => LootFilterWidget) {
  const scope = effectScope()
  scopes.push(scope)
  return scope.run(() => useLootFilter(config))!
}

function widget (over: Partial<LootFilterWidget> = {}): LootFilterWidget {
  const w = { wmId: 1, wmType: 'woke-loot-filter', wmTitle: '', wmWants: 'show', wmZorder: null, wmFlags: [] } as unknown as LootFilterWidget
  initLootFilterWidget(w)
  return reactive(Object.assign(w, over)) as LootFilterWidget
}

async function opened (over: Partial<LootFilterWidget> = {}) {
  host.files.set('NeverSink.filter', SOURCE)
  const config = widget({ sourceName: 'NeverSink.filter', ...over })
  const store = make(() => config)
  await store.listFiles()
  await store.load()
  return { store, config }
}

const written = () => parseFilter(host.files.get(OUTPUT)!)
const netBases = () => written().blocks.filter(b => b.type === SAFETY_RULE_TYPE).flatMap(b => b.conditions.find(c => c.key === 'BaseType')!.values)
const settled = async () => { await nextTick(); await nextTick(); await new Promise(resolve => setTimeout(resolve, 0)) }

// A list as PoE 2's net2 makes it: Rain of Chaos is hidden and worth it.
const NET: (doc: FilterDoc) => NetList = () => ({ plain: ['Rain of Chaos'], unique: [] })

describe('PoE 2: the net follows prices into the file', () => {
  it('writes a new list by itself when nothing of yours is unsaved', async () => {
    const { store } = await opened()
    await store.save()
    expect(netBases()).toEqual([])
    P.net2.value = NET
    await settled()
    expect(netBases()).toEqual(['Rain of Chaos'])
    expect(store.dirty.value).toBe(false)
  })

  it('waits while you have unsaved changes', async () => {
    const { store } = await opened()
    await store.save()
    // PoE 2 opens on woke's own filter: a change to one of its own rules.
    store.edit({ kind: 'visibility', type: 'woke->rest', tier: 'gold', visibility: 'Hide' })
    expect(store.dirty.value).toBe(true)
    P.net2.value = NET
    await settled()
    expect(netBases()).toEqual([])
  })

  it('with PoE 2 prices in, the net is not "without prices"', async () => {
    const { store } = await opened()
    await store.save()
    expect(store.netWithoutPrices.value).toBe(true)
    P.net2.value = NET
    await settled()
    expect(store.netWithoutPrices.value).toBe(false)
  })
})

