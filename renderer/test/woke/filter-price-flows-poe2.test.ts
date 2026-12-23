// PoE 2's safety net follows prices into the file by itself, as PoE 1's does
// (filter-price-flows.test.ts). PoE 2's net reads `net2`, not `safety`: the
// auto-save once waited for `safety`, which PoE 2 never has.
import { describe, it, expect, vi, beforeAll, afterAll, beforeEach, afterEach } from 'vitest'
import { effectScope, nextTick, reactive, ref, shallowRef } from 'vue'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { useLootFilter } from '@/web/woke/loot-filter/store'
import { dayOf } from '@/web/woke/loot-filter/move-log'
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
  league: shallowRef<string | null>(null),
  items: shallowRef<never[]>([]),
  breakdown: shallowRef(null),
  pricedTypes: shallowRef(null),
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
import { poe2, setupPoe2Filter } from '../helpers/poe2/poe2-filter'
import { ownTables } from '@/web/woke/loot-filter/own-lists'
beforeAll(loadGameData)
beforeAll(async () => { await setupPoe2Filter(); ownTables.value = poe2.own })
beforeAll(() => { lootGame.value = 'poe2'; activeGame.value = 'poe2' })
afterAll(() => { lootGame.value = 'poe1'; activeGame.value = 'poe1'; ownTables.value = null })
beforeEach(() => {
  host = fakeHost()
  sent.host = host
  sent.chat = []
  sent.toasts = []
  P.lookup.value = null
  P.safety.value = null
  P.net2.value = null
  P.league.value = null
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

// A list as PoE 2's net2 makes it.
const NET: (doc: FilterDoc) => NetList = () => ({ plain: ['Mirror of Kalandra'], unique: [] })

describe('PoE 2: the net follows prices into the file', () => {
  it('writes a new list by itself when nothing of yours is unsaved', async () => {
    const { store } = await opened()
    await store.save()
    expect(netBases()).toEqual([])
    P.net2.value = NET
    await settled()
    expect(netBases()).toEqual(['Mirror of Kalandra'])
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


// Review price moves (step-hold.ts): with it on, a price that moves an item
// to another Loot step waits for Apply, then reaches the file by itself.
// Each rule that names the item, with its stack size: where it shows.
const where = (name: string) => written().blocks.filter(b => b.conditions.some(c => c.key === 'BaseType' && c.values.includes(name))).map(b => `${b.tier}${b.conditions.filter(c => c.key === 'StackSize').map(c => c.op + c.values.join()).join()}`).join(',')

describe('PoE 2: review price moves', () => {
  it('a price move waits, and Apply writes it', async () => {
    P.league.value = 'Allflame'
    P.lookup.value = prices({ 'Orb of Annulment': 1 })
    const { store, config } = await opened()
    config.presets.currency.on = true
    config.presets.currency.review = true
    await settled()
    await store.save()
    await settled()
    const before = where('Orb of Annulment')
    expect(before).not.toBe('')
    P.lookup.value = prices({ 'Orb of Annulment': 500 })
    await settled()
    expect(store.priceReview.value).toEqual([expect.objectContaining({ name: 'Orb of Annulment', ref: 1, live: 500 })])
    expect(store.reviewCount.value).toBe(1)
    expect(where('Orb of Annulment')).toBe(before)
    store.answerPrices(store.priceReview.value, 'apply')
    await settled()
    await settled()
    expect(store.reviewCount.value).toBe(0)
    expect(where('Orb of Annulment')).not.toBe(before)
    expect(store.dirty.value).toBe(false)
    // The Price updates tab's log: PoE 2's own file, your Apply.
    const today = dayOf(Date.now())
    expect(await store.moveLog.loadDay('Allflame', today)).toEqual([expect.objectContaining({ n: 'Orb of Annulment', a: 1, b: 500, w: 'you' })])
    expect(host.docs.has(`loot-filter-poe2/move-log-${today}`)).toBe(true)
    expect(host.docs.has(`loot-filter/move-log-${today}`)).toBe(false)
  })

  it("sticky steps' file held at the start is never replaced", async () => {
    const id = 'loot-filter-poe2/step-hold'
    const saved = { league: 'Allflame', p: { 'Orb of Scouring': 3 }, s: {}, u: 2 }
    host.docs.set(id, saved)
    const request = host.request
    host.request = async (name, args) => {
      if (args?.key === 'step-hold' && name === 'doc-get') return null
      if (args?.key === 'step-hold' && name === 'doc-get-strict') throw new Error('EBUSY')
      return await request(name, args)
    }
    P.league.value = 'Allflame'
    P.lookup.value = prices({ 'Orb of Annulment': 1 })
    const { store, config } = await opened()
    config.presets.currency.on = true
    await settled()
    await store.save()
    await settled()
    P.lookup.value = prices({ 'Orb of Annulment': 8 })
    await settled()
    store.flushHistory()
    expect(host.docs.get(id)).toEqual(saved)
  })

  it('without review, the move reaches the file by itself once it applies', async () => {
    P.league.value = 'Allflame'
    P.lookup.value = prices({ 'Orb of Annulment': 1 })
    const { store, config } = await opened()
    config.presets.currency.on = true
    await settled()
    await store.save()
    await settled()
    const before = where('Orb of Annulment')
    // A 3x jump applies at once (no day's wait).
    // Under 10x: a sure move (a 10x jump waits 3 days, filter-price-doubt.test.ts).
    P.lookup.value = prices({ 'Orb of Annulment': 8 })
    await settled()
    await settled()
    expect(store.priceReview.value).toEqual([])
    expect(where('Orb of Annulment')).not.toBe(before)
    expect(store.dirty.value).toBe(false)
    const day = await store.moveLog.loadDay('Allflame', dayOf(Date.now()))
    expect(day).toEqual([expect.objectContaining({ n: 'Orb of Annulment', a: 1, b: 8, w: 'auto' })])
  })

  it('Apply, then quit at once: the answer is still there on the next start', async () => {
    P.league.value = 'Allflame'
    P.lookup.value = prices({ 'Orb of Annulment': 1 })
    const { store, config } = await opened()
    config.presets.currency.on = true
    config.presets.currency.review = true
    await settled()
    await store.save()
    // The first hold is written (its 2 s wait).
    await new Promise(resolve => setTimeout(resolve, 2200))
    const before = where('Orb of Annulment')
    P.lookup.value = prices({ 'Orb of Annulment': 500 })
    await settled()
    expect(store.reviewCount.value).toBe(1)
    store.answerPrices(store.priceReview.value, 'apply')
    await settled()
    await settled()
    const applied = where('Orb of Annulment')
    expect(applied).not.toBe(before)
    // What the widget hands beforeQuitSave; then only what's on disk is left.
    store.flushHistory()
    const disk = new Map(host.docs)
    expect(disk.has('loot-filter-poe2/step-hold')).toBe(true)
    scopes.splice(0).forEach(s => { s.stop() })
    host.docs = disk
    const next = make(() => config)
    await next.load()
    for (let i = 0; i < 6; i++) await settled()
    expect(next.reviewCount.value).toBe(0)
    expect(where('Orb of Annulment')).toBe(applied)
  })
})
