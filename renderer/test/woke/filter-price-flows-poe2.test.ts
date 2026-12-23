// PoE 2's safety net follows prices into the file by itself, as PoE 1's does
// (filter-price-flows.test.ts). PoE 2's net reads `net2`, not `safety`: the
// auto-save once waited for `safety`, which PoE 2 never has.
import { describe, it, expect, vi, beforeAll, afterAll, beforeEach, afterEach } from 'vitest'
import { effectScope, nextTick, reactive, ref, shallowRef } from 'vue'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { useLootFilter } from '@/web/woke/loot-filter/store'
import { dayOf } from '@/web/woke/loot-filter/move-log'
import { initLootFilterWidget, normalizeLootFilterWidget } from '@/web/woke/loot-filter/widget'
import { normalizePresets } from '@/web/woke/loot-filter/presets'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { newFilePopup } from '@/web/woke/loot-filter/new-file'
import { setOverlayOpen } from '@/web/woke/shared/hints'
import { SAFETY_RULE_TYPE } from '@/web/woke/loot-filter/safety'
import type { NetList } from '@/web/woke/loot-filter/safety'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { activeGame } from '@/web/woke/game'
import { ECONOMY_GROUPS, applyPriceMoves, mergeMoves, planRetier, priceLookup, priceSwing, swingText } from '@/web/woke/loot-filter/economy'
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
  startedAt: shallowRef<number | null>(null),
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

// How prices update saves by itself (Guy's pick, 2026-12-23): it changes
// nothing in the file, so it never holds price moves back as an unsaved edit.
describe('PoE 2: how prices update saves by itself', () => {
  const flush = async () => { await settled(); await settled() }
  const start = async () => {
    P.league.value = 'Allflame'
    P.lookup.value = prices({ 'Orb of Annulment': 1 })
    const { store, config } = await opened()
    config.presets.currency.on = true
    await flush()
    await store.save()
    await flush()
    return { store, config }
  }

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

  it('Discard on a brand new filter, and a restart, read as saved', async () => {
    const { store, config } = await start()
    config.presets.currency.line = 7
    await flush()
    expect(store.userDirty()).toBe(true)
    store.discardUnsaved()
    await flush()
    expect(config.presets.currency.line).not.toBe(7)
    expect(store.dirty.value).toBe(false)
    await store.save()
    normalizeLootFilterWidget(config)
    await flush()
    expect(store.userDirty()).toBe(false)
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
})

describe('PoE 2: an offline copy in a league\'s first days', () => {
  const COPY = 'NeverSink (offline).filter'
  const rules = () => host.files.get(COPY)!.split('\n').filter(l => !l.startsWith('#')).join('\n')
  afterEach(() => { P.startedAt.value = null })

  it('is the Strictness you picked, with no league start loosening', async () => {
    P.league.value = 'Allflame'
    P.lookup.value = prices({ 'Orb of Annulment': 500, 'Orb of Transmutation': 0.01 })
    const { store, config } = await opened()
    config.presets.currency.on = true
    config.neversink.level = 4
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
    // PoE 2's filter has no league start loosening: yours doesn't change either.
    expect(store.leagueStart.value).toBeNull()
    expect(host.files.get(live)).toBe(settledFile)
    const got = await store.exportNoApp(4)
    expect(got).toMatchObject({ level: 4, leagueStart: false })
    expect(rules()).toBe(wanted)
    expect(host.files.get(COPY)).toContain('# Very strict.')
  })
})

// Guy, 2026-12-23, first save on a new PC with PoE 2 running: Save + reload,
// then again on another Strictness, and the game said "Failed to load Item
// Filter". Its list only has the files it found at start-up or on a refresh.
describe('a filter file the game has not listed yet', () => {
  // Guy, 2026-12-23: a pop-up on the first save, not a note that goes by itself.
  describe('the pop-up, with the overlay open', () => {
    beforeEach(() => { setOverlayOpen(true) })
    afterEach(() => { setOverlayOpen(false); newFilePopup.value = null })
    const popupName = () => newFilePopup.value?.name

    it('shows at each Save + reload until "I\'ve done it", which loads the filter', async () => {
      host.reportCreated = true
      const { store } = await opened()
      await store.save()
      expect(popupName()).toBe('NeverSink (woke)')
      // Later: closed until the next save.
      newFilePopup.value = null
      host.reportCreated = false
      await store.save({ auto: true })
      expect(newFilePopup.value).toBeNull()
      await store.save({ reloadNow: true })
      expect(popupName()).toBe('NeverSink (woke)')
      expect(sent.chat).toEqual([])
      newFilePopup.value!.done()
      expect(newFilePopup.value).toBeNull()
      expect(sent.chat).toEqual(['/itemfilter NeverSink (woke)'])
      expect(store.pendingReload.value).toBe(false)
      await store.save({ reloadNow: true })
      expect(newFilePopup.value).toBeNull()
    })

    it('is not shown again once the game has loaded the file by itself', async () => {
      host.reportCreated = true
      const { store } = await opened()
      await store.save()
      newFilePopup.value = null
      host.reportCreated = false
      // Reloaded and picked in the game's options, without telling us.
      host.gameFilter = { name: 'NeverSink (woke).filter', loaded: true }
      await store.save({ reloadNow: true })
      expect(newFilePopup.value).toBeNull()
      expect(sent.chat).toEqual(['/itemfilter NeverSink (woke)'])
    })

    it('is not shown again after the game started anew, which lists the file', async () => {
      host.reportCreated = true
      const { store } = await opened()
      await store.save({ reloadNow: true })
      newFilePopup.value = null
      host.reportCreated = false
      // What the app answers then: the game is younger than the file.
      host.unlisted.clear()
      await store.save({ reloadNow: true })
      expect(newFilePopup.value).toBeNull()
      expect(sent.chat).toEqual(['/itemfilter NeverSink (woke)'])
    })

    it('goes away when the game turns out to have loaded the file', async () => {
      host.reportCreated = true
      const { store } = await opened()
      await store.save()
      expect(newFilePopup.value).not.toBeNull()
      host.reportCreated = false
      host.gameFilter = { name: 'NeverSink (woke).filter', loaded: true }
      sent.log!([{ ev: { kind: 'area', areaId: 'HideoutFelled', areaLevel: 1 } }])
      await vi.waitFor(() => expect(newFilePopup.value).toBeNull())
      expect(store.newInGame.value).toBe(false)
    })

    it('without the chat command: says the steps, and "I\'ve done it" types nothing', async () => {
      host.reportCreated = true
      const { store, config } = await opened()
      config.reloadViaChat = false
      await store.save()
      expect(newFilePopup.value).not.toBeNull()
      newFilePopup.value!.done()
      expect(store.newInGame.value).toBe(false)
      expect(sent.chat).toEqual([])
      host.reportCreated = false
      await store.save()
      expect(newFilePopup.value).toBeNull()
    })
  })

  it('saving again does not send the command; Reload now, after the refresh, does', async () => {
    host.reportCreated = true
    const { store } = await opened()
    await store.save({ reloadNow: true })
    host.reportCreated = false
    await store.save({ reloadNow: true })
    expect(sent.chat).toEqual([])
    expect(sent.toasts.filter(t => t.includes('press Reload next to Item Filter'))).toHaveLength(2)
    expect(store.pendingReload.value).toBe(true)
    store.reloadInGame(true)
    expect(sent.chat).toEqual(['/itemfilter NeverSink (woke)'])
    expect(store.pendingReload.value).toBe(false)
  })
  it('still knows after an app restart with the game open (a first setup ends with one)', async () => {
    host.reportCreated = true
    const { store, config } = await opened()
    await store.save({ reloadNow: true })
    // The app starts again: a new store on the same settings and folder.
    host.reportCreated = false
    const again = make(() => config)
    await again.load()
    await vi.waitFor(() => expect(again.newInGame.value).toBe(true))
    expect(again.pendingReload.value).toBe(true)
    await again.save({ reloadNow: true })
    expect(sent.chat).toEqual([])
    again.reloadInGame(true)
    expect(sent.chat).toEqual(['/itemfilter NeverSink (woke)'])
    // Listed now, so a third start doesn't ask again.
    expect(host.unlisted.size).toBe(0)
  })
})
