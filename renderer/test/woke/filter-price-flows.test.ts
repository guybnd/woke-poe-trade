// Prices over time: the store with prices that arrive, age and change league,
// against a fake folder. Every result is checked in what was written.
import { describe, it, expect, vi, beforeAll, beforeEach, afterEach } from 'vitest'
import { effectScope, nextTick, reactive, ref, shallowRef } from 'vue'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { useLootFilter } from '@/web/woke/loot-filter/store'
import { dayOf } from '@/web/woke/loot-filter/move-log'
import { initLootFilterWidget, normalizeLootFilterWidget } from '@/web/woke/loot-filter/widget'
import { normalizePresets } from '@/web/woke/loot-filter/presets'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { SAFETY_RULE_TYPE } from '@/web/woke/loot-filter/safety'
import { ECONOMY_GROUPS, priceLookup, priceSwing } from '@/web/woke/loot-filter/economy'
import type { PriceLookup } from '@/web/woke/loot-filter/economy'
import { loadGameData } from '../helpers/game-data'
import { fakeHost } from '../helpers/filter-host'
import { loadOwnTables } from '@/web/woke/loot-filter/own-lists'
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
  currentLeague: shallowRef<string | null>('Allflame'),
  league: shallowRef<string | null>(null),
  items: shallowRef<never[]>([]),
  breakdown: shallowRef(null),
  pricedTypes: shallowRef(null),
  updatedAt: shallowRef<number | null>(null),
  startedAt: shallowRef<number | null>(null),
  wantPrices () {}
}

const OUTPUT = 'NeverSink (woke).filter'
const prices = (list: Record<string, number>): PriceLookup => (_, base) => list[base] != null ? { chaos: list[base], thin: false } : null
// Uniques worth something, on bases your own rules below name.
const VALUABLE: PriceLookup = (group, base) => group.unique ? prices({ 'Leather Belt': 300, 'Heavy Belt': 50 })(group, base) : null
// A rule of yours with no Rarity says nothing about a unique of its base, so
// the net shows the ones worth it. The first hides, the second shows.
const baseRule = (id: number, base: string, visibility: 'Show' | 'Hide') => ({ id, on: true, name: base, visibility, conditions: [{ key: 'BaseType', op: '==', values: [base] }], patch: {} }) as unknown as LootFilterWidget['rules'][number]
const hideHeavy = (store: ReturnType<typeof useLootFilter>) => { store.changeWithUndo(c => { c.rules[1].visibility = 'Hide' }) }

let host: FakeHost
beforeAll(loadGameData)
beforeEach(() => {
  host = fakeHost()
  sent.host = host
  sent.chat = []
  sent.toasts = []
  P.lookup.value = null
  P.safety.value = null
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
  const config = widget({
    ownBase: true,
    neversink: { ...widget().neversink, on: true },
    rules: [baseRule(1, 'Leather Belt', 'Hide'), baseRule(2, 'Heavy Belt', 'Show')],
    ...over
  })
  const store = make(() => config)
  await store.listFiles()
  await store.load()
  return { store, config }
}

const written = () => parseFilter(host.files.get(OUTPUT)!)
const netBases = () => written().blocks.filter(b => b.type === SAFETY_RULE_TYPE).flatMap(b => b.conditions.find(c => c.key === 'BaseType')!.values)
const netBasesSoFar = () => host.files.has(OUTPUT) ? netBases() : []
const settled = async () => { await nextTick(); await nextTick(); await new Promise(resolve => setTimeout(resolve, 0)) }

describe('the net follows prices into the file', () => {
  it('writes a new list by itself when nothing of yours is unsaved', async () => {
    const { store } = await opened()
    await store.save()
    const chatBefore = sent.chat.length
    const wasPending = store.pendingReload.value
    expect(netBases()).toEqual([])
    P.safety.value = VALUABLE
    await settled()
    expect(netBases()).toEqual(['Leather Belt'])
    expect(store.dirty.value).toBe(false)
    // Nobody pressed a key, so nothing is typed into the game for it.
    expect(sent.chat.filter(c => c.startsWith('/itemfilter'))).toHaveLength(chatBefore)
    expect(store.pendingReload.value).toBe(wasPending)
    expect(store.netWaitsForReload.value).toBe(true)
  })

  it.each(['first', 'second'])('prices that come in while your %s save is being written reach the file after it', async (which) => {
    const { store } = await opened()
    if (which === 'second') {
      await store.save()
      hideHeavy(store)
    }
    let release = () => {}
    const held = new Promise<void>(resolve => { release = resolve })
    const real = sent.host!
    sent.host = { ...real, request: async (name: string, args: Record<string, unknown>) => { if (name === 'filter-write') await held; return await real.request(name, args) } } as FakeHost
    const saving = store.save()
    await settled()
    P.safety.value = VALUABLE
    await settled()
    expect(netBasesSoFar()).toEqual([])
    release()
    await saving
    await settled()
    await settled()
    expect(netBases()).toContain('Leather Belt')
    expect(store.dirty.value).toBe(false)
  })

  it('waits while you have unsaved changes', async () => {
    const { store } = await opened()
    await store.save()
    hideHeavy(store)
    P.safety.value = VALUABLE
    await settled()
    expect(netBases()).toEqual([])
    await store.save()
    expect(netBases()).toEqual(['Heavy Belt', 'Leather Belt'])
  })

  it('never starts a file you have not saved yet', async () => {
    await opened()
    P.safety.value = VALUABLE
    await settled()
    expect(host.files.has(OUTPUT)).toBe(false)
  })

  it('keeps the last list when prices go away, and says so', async () => {
    const { store, config } = await opened()
    await store.save()
    P.safety.value = VALUABLE
    await settled()
    expect(config.safetyNet.last?.unique).toContain('Leather Belt')
    P.safety.value = null
    await settled()
    expect(store.netWithoutPrices.value).toBe(true)
    await store.save()
    expect(netBases()).toEqual(['Leather Belt'])
  })

  it('remembers what was valuable, so a stricter level is judged without prices', async () => {
    const { store, config } = await opened()
    await store.save()
    P.safety.value = VALUABLE
    await settled()
    P.safety.value = null
    await settled()
    hideHeavy(store)
    expect(config.safetyNet.last?.unique).toContain('Heavy Belt')
    await store.save()
    expect(netBases()).toEqual(['Heavy Belt', 'Leather Belt'])
  })

  it('holds a dismissed item back from the file', async () => {
    const { store, config } = await opened()
    await store.save()
    P.safety.value = VALUABLE
    await settled()
    config.netDismissed = { 'uniques|Leather Belt': 300 }
    await settled()
    expect(netBases()).toEqual([])
    expect(store.dirty.value).toBe(false)
  })
})


describe('auto saves stay out of your way', () => {
  it('never overwrites a file this editor has not saved', async () => {
    host.files.set(OUTPUT, '# made by hand')
    await opened()
    P.safety.value = VALUABLE
    await settled()
    expect(host.files.get(OUTPUT)).toBe('# made by hand')
  })

  it('waits when one of your changes no longer fits', async () => {
    const { store } = await opened()
    await store.save()
    const before = host.files.get(OUTPUT)
    store.edit({ kind: 'visibility', type: 'woke->rest', tier: 'gone', visibility: 'Hide' })
    await store.save()
    expect(store.failed.value).toHaveLength(1)
    P.safety.value = VALUABLE
    await settled()
    expect(netBases()).toEqual([])
    expect(before).toBeTruthy()
  })

  it('remembers stacks, and forgets a list made at a lower line', async () => {
    const { store, config } = await opened()
    await store.save()
    P.safety.value = VALUABLE
    await settled()
    expect(config.safetyNet.last?.line).toBe(20)
    P.safety.value = null
    config.safetyNet.minChaos = 5000
    await settled()
    await store.save()
    expect(netBases()).toEqual([])
  })

  it('a save you made leaves no notice about a reload still to come', async () => {
    const { store, config } = await opened()
    await store.save()
    P.safety.value = VALUABLE
    await settled()
    expect(store.netWaitsForReload.value).toBe(true)
    config.netDismissed = { 'uniques|Leather Belt': 300 }
    await store.save({ reloadNow: true })
    await settled()
    expect(store.netWaitsForReload.value).toBe(false)
  })
})

describe('old prices', () => {
  const hours = (n: number) => Date.now() - n * 3600000

  it('warns from a day old', async () => {
    P.lookup.value = VALUABLE
    P.updatedAt.value = hours(30)
    const { store } = await opened()
    expect(store.pricesStale.value).toBe(true)
  })

  it('fresh prices warn about nothing', async () => {
    P.updatedAt.value = hours(1)
    const { store } = await opened()
    expect(store.pricesStale.value).toBe(false)
  })
})

describe('auto strictness and your unsaved changes', () => {
  // NeverSink is retired: auto strictness runs on our own filter.
  const github = () => widget({ ownBase: true, neversink: { ...widget().neversink, on: true } })
  const enter = (areaId: string, areaLevel: number) => sent.log!([{ ev: { kind: 'area', areaId, areaLevel } }])

  it('waits, says so, and switches once you have saved', async () => {
    const config = github()
    const store = make(() => config)
    await store.load()
    await store.save()
    store.edit({ kind: 'group', type: 'woke->rest', hidden: true })
    vi.useFakeTimers()
    enter('MapWorldsBeach', 83)
    enter('HideoutLuxurious', 1)
    await vi.advanceTimersByTimeAsync(4100)
    expect(config.neversink.level).toBe(1)
    expect(sent.toasts.join(' ')).toMatch(/waits until you save/)
    expect(written().blocks.find(b => b.type === 'woke->rest')?.visibility).not.toBe('Hide')
    vi.useRealTimers()
    await store.save()
    vi.useFakeTimers()
    enter('MapWorldsBeach', 83)
    enter('HideoutLuxurious', 1)
    await vi.advanceTimersByTimeAsync(4100)
    vi.useRealTimers()
    await vi.waitFor(() => expect(config.neversink.level).toBe(4))
  })
})

describe('a price that jumped', () => {
  it('reads a jump from the week and the day', () => {
    expect(priceSwing({ chaos: 300, d7: 100 })).not.toBeNull()
    expect(priceSwing({ chaos: 30, d7: 100 })).not.toBeNull()
    expect(priceSwing({ chaos: 200, d1: 100 })).not.toBeNull()
    expect(priceSwing({ chaos: 150, d1: 100, d7: 100 })).toBeNull()
    expect(priceSwing({ chaos: 150 })).toBeNull()
  })

  it('says how far a held price moved, and over what span', () => {
    expect(priceSwing({ chaos: 150, d1: 100, d7: 100 })).toBeNull()
    expect(priceSwing({ chaos: 340, d7: 100 })).toEqual({ was: 100, days: 7 })
    expect(priceSwing({ chaos: 30, d1: 100 })).toEqual({ was: 100, days: 1 })
    // Both windows tripped: the bigger move wins.
    expect(priceSwing({ chaos: 1000, d1: 400, d7: 100 })).toEqual({ was: 100, days: 7 })
    expect(priceSwing({ chaos: 10, d1: 100, d7: 25 })).toEqual({ was: 100, days: 1 })
  })

  it('carries the swing with the price', () => {
    const items = [{ type: 'DivinationCard', name: 'The Hermit', variant: '', chaos: 1000, d7: 100 }]
    const cards = ECONOMY_GROUPS.find(g => g.type === 'divination')!
    expect(priceLookup(items, () => [])(cards, 'The Hermit')).toMatchObject({ volatile: true, swing: { was: 100, days: 7 } })
  })
})

// Our own filter's Loot steps follow prices into the file by themselves, and
// with Review price moves on they wait for Apply (step-hold.ts). PoE 2's side
// is in filter-price-flows-poe2.test.ts.
describe('own filter: Loot steps follow prices into the file', () => {
  // Our own filter's file (no source file in this folder).
  const ownWritten = () => parseFilter([...host.files.values()][0])
  const where = (name: string) => ownWritten().blocks.filter(b => b.conditions.some(c => c.key === 'BaseType' && c.values.includes(name))).map(b => `${b.tier}${b.conditions.filter(c => c.key === 'StackSize').map(c => c.op + c.values.join()).join()}`).join(',')
  async function ownOpened (review: boolean) {
    await loadOwnTables()
    P.league.value = 'Allflame'
    P.lookup.value = prices({ 'Orb of Annulment': 1 })
    const config = widget({ ownBase: true })
    config.presets.currency.on = true
    if (review) config.presets.currency.review = true
    const store = make(() => config)
    await store.load()
    expect(host.files.size).toBe(0)
    await settled()
    await store.save()
    await settled()
    expect(host.files.size).toBe(1)
    return { store, config }
  }
  afterEach(() => { P.league.value = null })

  it('a move writes the file by itself, nothing unsaved', async () => {
    const { store } = await ownOpened(false)
    const before = where('Orb of Annulment')
    expect(before).not.toBe('')
    // Under 10x: a sure move (a 10x jump waits 3 days, filter-price-doubt.test.ts).
    P.lookup.value = prices({ 'Orb of Annulment': 8 })
    await settled()
    await settled()
    expect(where('Orb of Annulment')).not.toBe(before)
    expect(store.dirty.value).toBe(false)
  })

  it("sticky steps' file held at the start is never replaced", async () => {
    const id = 'loot-filter/step-hold'
    const saved = { league: 'Allflame', p: { 'Orb of Scouring': 3 }, s: {} }
    host.docs.set(id, saved)
    const request = host.request
    host.request = async (name, args) => {
      if (args?.key === 'step-hold' && name === 'doc-get') return null
      if (args?.key === 'step-hold' && name === 'doc-get-strict') throw new Error('EBUSY')
      return await request(name, args)
    }
    const { store } = await ownOpened(false)
    P.lookup.value = prices({ 'Orb of Annulment': 8 })
    await settled()
    store.flushHistory()
    expect(host.docs.get(id)).toEqual(saved)
  })

  it('with Review price moves on it waits for Apply', async () => {
    const { store } = await ownOpened(true)
    const before = where('Orb of Annulment')
    P.lookup.value = prices({ 'Orb of Annulment': 500 })
    await settled()
    expect(store.reviewCount.value).toBe(1)
    expect(where('Orb of Annulment')).toBe(before)
    store.answerPrices(store.priceReview.value, 'keep')
    await settled()
    expect(store.reviewCount.value).toBe(0)
    expect(where('Orb of Annulment')).toBe(before)
    store.answerPrices(store.priceReview.value, 'unkeep')
    await settled()
    store.answerPrices(store.priceReview.value, 'apply')
    await settled()
    await settled()
    expect(where('Orb of Annulment')).not.toBe(before)
  })

  // The Price updates tab's log (move-log.ts).
  it('logs a move it made by itself, by day, in its own file', async () => {
    const { store } = await ownOpened(false)
    P.lookup.value = prices({ 'Orb of Annulment': 8 })
    await settled()
    await settled()
    const today = dayOf(Date.now())
    const day = await store.moveLog.loadDay('Allflame', today)
    expect(day).toEqual([expect.objectContaining({ n: 'Orb of Annulment', a: 1, b: 8, w: 'auto' })])
    expect(day[0].t).toBeGreaterThan(day[0].f)
    expect(store.moveLog.daysOf('Allflame')).toEqual([{ day: today, count: [1, 0, 0] }])
    expect(host.docs.get(`loot-filter/move-log-${today}`)).toEqual({ Allflame: [expect.objectContaining({ n: 'Orb of Annulment' })] })
    // The same price again moves nothing more.
    P.lookup.value = prices({ 'Orb of Annulment': 8 })
    await settled()
    expect(await store.moveLog.loadDay('Allflame', today)).toHaveLength(1)
  })

  it('Apply now on Moving soon moves it at once, logs it as yours, and Undo puts it back', async () => {
    const { store } = await ownOpened(false)
    P.lookup.value = prices({ 'Orb of Annulment': 0.5 })
    await settled()
    const soon = store.priceSoon.value.filter(m => m.name === 'Orb of Annulment')
    expect(soon).toHaveLength(1)
    const held = store.stepHold.value!.p[soon[0].key]
    const before = where('Orb of Annulment')
    expect(store.canUndoSoon.value).toBe(false)
    store.answerPrices(soon, 'apply', true)
    expect(store.canUndoSoon.value).toBe(true)
    await settled()
    await settled()
    expect(store.priceSoon.value.some(m => m.name === 'Orb of Annulment')).toBe(false)
    expect(store.stepHold.value!.p[soon[0].key]).toBe(0.5)
    // Written to the game's file, nothing left unsaved.
    expect(where('Orb of Annulment')).not.toBe(before)
    expect(store.dirty.value).toBe(false)
    const today = dayOf(Date.now())
    expect(await store.moveLog.loadDay('Allflame', today)).toEqual([expect.objectContaining({ n: 'Orb of Annulment', a: held, b: 0.5, w: 'you' })])
    store.undoPrices()
    await settled()
    await settled()
    expect(store.stepHold.value!.p[soon[0].key]).toBe(held)
    expect(where('Orb of Annulment')).toBe(before)
    expect(store.priceSoon.value.some(m => m.name === 'Orb of Annulment')).toBe(true)
    expect(await store.moveLog.loadDay('Allflame', today)).toEqual([])
  })

  it('logs your Keep and your Apply, not Let it move', async () => {
    const { store } = await ownOpened(true)
    P.lookup.value = prices({ 'Orb of Annulment': 500 })
    await settled()
    store.answerPrices(store.priceReview.value, 'keep')
    await settled()
    store.answerPrices(store.priceReview.value, 'unkeep')
    await settled()
    store.answerPrices(store.priceReview.value, 'apply')
    await settled()
    await settled()
    const today = dayOf(Date.now())
    const day = await store.moveLog.loadDay('Allflame', today)
    // Newest first, and the Apply isn't logged a second time as a move by itself.
    expect(day.map(m => m.w)).toEqual(['you', 'kept'])
    expect(day[0]).toEqual(expect.objectContaining({ n: 'Orb of Annulment', a: 1, b: 500 }))
    expect(store.moveLog.daysOf('Allflame')).toEqual([{ day: today, count: [1, 0, 1] }])
  })

  it('Undo takes the answer back out of the log', async () => {
    const { store } = await ownOpened(true)
    P.lookup.value = prices({ 'Orb of Annulment': 500 })
    await settled()
    store.answerPrices(store.priceReview.value, 'keep')
    await settled()
    const today = dayOf(Date.now())
    expect((await store.moveLog.loadDay('Allflame', today)).map(m => m.w)).toEqual(['kept'])
    store.undoPrices()
    await settled()
    expect(await store.moveLog.loadDay('Allflame', today)).toEqual([])
    expect(store.moveLog.daysOf('Allflame')).toEqual([])
  })

  it('Undo puts your last answer back, and Tomorrow takes it off the count', async () => {
    const { store } = await ownOpened(true)
    const before = where('Orb of Annulment')
    P.lookup.value = prices({ 'Orb of Annulment': 500 })
    await settled()
    expect(store.reviewCount.value).toBe(1)
    store.answerPrices(store.priceReview.value, 'apply')
    await settled()
    await settled()
    expect(where('Orb of Annulment')).not.toBe(before)
    store.undoPrices()
    await settled()
    await settled()
    expect(where('Orb of Annulment')).toBe(before)
    expect(store.reviewCount.value).toBe(1)
    store.answerPrices(store.priceReview.value, 'snooze')
    await settled()
    expect(store.reviewCount.value).toBe(0)
    expect(store.priceReview.value[0].snoozed).toBeGreaterThan(Date.now())
    expect(where('Orb of Annulment')).toBe(before)
  })

  it('Apply, then quit at once: the answer is still there on the next start', async () => {
    const { store, config } = await ownOpened(true)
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
    expect(disk.has('loot-filter/step-hold')).toBe(true)
    scopes.splice(0).forEach(s => { s.stop() })
    host.docs = disk
    const next = make(() => config)
    await next.load()
    for (let i = 0; i < 6; i++) await settled()
    expect(next.reviewCount.value).toBe(0)
    expect(where('Orb of Annulment')).toBe(applied)
  })

  // How prices update saves by itself: it changes nothing in the file, so it
  // never holds price moves back as an unsaved edit.
  describe('how prices update saves by itself', () => {
    const flush = async () => { await settled(); await settled() }
    const start = () => ownOpened(false)

    it('never reads as unsaved, and works at once', async () => {
      const { store, config } = await start()
      const file = host.files.get([...host.files.keys()].at(-1)!)
      store.setPriceMode(true)
      await flush()
      expect(store.dirty.value).toBe(false)
      expect(store.userDirty()).toBe(false)
      expect(host.files.get([...host.files.keys()].at(-1)!)).toBe(file)
      const before = where('Orb of Annulment')
      P.lookup.value = prices({ 'Orb of Annulment': 8 })
      await flush()
      expect(store.reviewCount.value).toBe(1)
      expect(where('Orb of Annulment')).toBe(before)
      // Back to Automatic: the waiting move goes into the file by itself.
      store.setPriceMode(false)
      await flush()
      expect(config.presets.currency.review).toBeUndefined()
      expect(where('Orb of Annulment')).not.toBe(before)
      expect(store.dirty.value).toBe(false)
    })

    it('leaves your other unsaved changes unsaved, and Discard keeps the choice', async () => {
      const { store, config } = await start()
      // The settings as every start of the app reads them.
      config.presets = normalizePresets(config.presets)
      await flush()
      await store.save()
      const file = host.files.get([...host.files.keys()].at(-1)!)
      config.presets.currency.line = 7
      await flush()
      store.setPriceMode('drops')
      await flush()
      expect(store.userDirty()).toBe(true)
      expect(host.files.get([...host.files.keys()].at(-1)!)).toBe(file)
      expect(store.unsavedSteps.value).toHaveLength(1)
      expect(store.unsavedSteps.value[0].label).not.toMatch(/Price moves/)
      store.discardUnsaved()
      await flush()
      expect(config.presets.currency.review).toBe('drops')
      expect(config.presets.currency.line).not.toBe(7)
      expect(store.dirty.value).toBe(false)
    })

    it('Undo and Redo take only the choice back and forth, still nothing unsaved', async () => {
      const { store, config } = await start()
      config.presets.currency.palette = 'vivid'
      await flush()
      await store.save()
      store.setPriceMode('drops')
      await flush()
      expect(store.lastStep.value).toBe('Price moves: Ask about drops')
      store.undoStep()
      await flush()
      expect(config.presets.currency.review).toBeUndefined()
      expect(config.presets.currency.palette).toBe('vivid')
      expect(store.dirty.value).toBe(false)
      store.redoStep()
      await flush()
      expect(config.presets.currency.review).toBe('drops')
      expect(store.dirty.value).toBe(false)
    })

    it('Discard on a brand new filter reads as saved', async () => {
      const { store, config } = await start()
      config.presets.currency.line = 7
      await flush()
      expect(store.userDirty()).toBe(true)
      store.discardUnsaved()
      await flush()
      expect(config.presets.currency.line).not.toBe(7)
      expect(store.userDirty()).toBe(false)
      expect(store.dirty.value).toBe(false)
      // A real change after it still counts.
      config.presets.currency.line = 7
      await flush()
      expect(store.dirty.value).toBe(true)
    })

    it('a brand new filter still reads as saved after a restart', async () => {
      const { store, config } = await start()
      store.setPriceMode('drops')
      await flush()
      scopes.splice(0).forEach(s => { s.stop() })
      const next = JSON.parse(JSON.stringify(config)) as LootFilterWidget
      normalizeLootFilterWidget(next)
      const kept = reactive(next) as LootFilterWidget
      const again = make(() => kept)
      await again.load()
      await flush()
      expect(kept.presets.currency.review).toBe('drops')
      expect(again.userDirty()).toBe(false)
      expect(again.dirty.value).toBe(false)
    })

    it('a filter saved before this with Ask about drops, and changed since without a save, reads as saved', async () => {
      const { store, config } = await start()
      store.setPriceMode('drops')
      config.presets.currency.line = 6
      await flush()
      await store.save()
      // As the version before marked it: the choice among the presets.
      const hash = (text: string) => { let h = 5381; for (let i = 0; i < text.length; i++) h = ((h << 5) + h + text.charCodeAt(i)) | 0; return (h >>> 0).toString(36) }
      const p = JSON.parse(JSON.stringify(config.savedSettings!.presets))
      Object.assign(p, { look: undefined, clusterPrices: undefined, chancing: undefined })
      config.savedUserSig = hash(JSON.stringify([config.edits, 'null', true, [], config.rules, config.sourceName, config.sourceOnline, config.saveMode, p, ['own', config.neversink.level], null]))
      delete config.presets.currency.review
      config.presets.currency.line = 7
      scopes.splice(0).forEach(s => { s.stop() })
      const next = make(() => config)
      await next.load()
      await flush()
      // Your other change is still unsaved; without it nothing is.
      expect(next.userDirty()).toBe(true)
      next.discardUnsaved()
      await flush()
      expect(config.presets.currency.line).toBe(6)
      expect(config.presets.currency.review).toBeUndefined()
      expect(next.userDirty()).toBe(false)
    })

    it('a filter saved before this, with the choice counted in, reads as saved', async () => {
      const { store, config } = await start()
      // As saves were marked: the choice among the presets.
      const hash = (text: string) => { let h = 5381; for (let i = 0; i < text.length; i++) h = ((h << 5) + h + text.charCodeAt(i)) | 0; return (h >>> 0).toString(36) }
      const mark = (mode: boolean) => {
        const p = JSON.parse(JSON.stringify(config.presets))
        Object.assign(p, { look: undefined, clusterPrices: undefined, chancing: undefined })
        if (!mode) delete p.currency.review
        return hash(JSON.stringify([config.edits, 'null', true, [], config.rules, config.sourceName, config.sourceOnline, config.saveMode, p, ['own', config.neversink.level], null]))
      }
      store.setPriceMode('drops')
      await store.save()
      expect(config.savedUserSig).toBe(mark(false))
      config.savedUserSig = mark(true)
      scopes.splice(0).forEach(s => { s.stop() })
      const next = make(() => config)
      await next.load()
      await flush()
      expect(next.userDirty()).toBe(false)
      next.setPriceMode(false)
      await flush()
      expect(next.userDirty()).toBe(false)
      expect(next.dirty.value).toBe(false)
    })
  })
})

describe('an offline copy in a league\'s first days', () => {
  const COPY = 'Loot filter (offline).filter'
  const rules = () => host.files.get(COPY)!.split('\n').filter(l => !l.startsWith('#')).join('\n')
  afterEach(() => { P.startedAt.value = null })

  it('is the Strictness you picked, with no league start loosening', async () => {
    await loadOwnTables()
    P.league.value = 'Allflame'
    P.lookup.value = prices({ 'Orb of Annulment': 500, 'Orb of Transmutation': 0.01 })
    const config = widget({ ownBase: true })
    config.presets.currency.on = true
    config.neversink.level = 4
    const store = make(() => config)
    await store.load()
    await settled()
    await store.save()
    const live = [...host.files.keys()].find(n => n.includes('(woke)'))!
    const settledFile = host.files.get(live)
    await store.exportNoApp(4)
    const wanted = rules()
    expect(host.files.get(COPY)).not.toContain('League start')
    // Day one of the league.
    P.startedAt.value = Date.now() - 86400e3
    await settled()
    await store.save()
    // Your own filter does loosen: held at Semi-strict, all currency shown.
    expect(store.leagueStart.value).toMatchObject({ cap: 2 })
    expect(host.files.get(live)).not.toBe(settledFile)
    const got = await store.exportNoApp(4)
    expect(got).toMatchObject({ level: 4, leagueStart: true })
    expect(rules()).toBe(wanted)
    expect(host.files.get(COPY)).toContain('# Very strict.')
  })
})
