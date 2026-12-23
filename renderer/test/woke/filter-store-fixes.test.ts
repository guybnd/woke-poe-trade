// The loot filter store against a fake folder and game: strictness switches
// that can't save, and the safety net's remembered stacks without prices.
import { describe, it, expect, vi, beforeAll, beforeEach } from 'vitest'
import { nextTick, reactive, ref, shallowRef } from 'vue'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { migrateLootPresets } from '@/web/woke/loot-filter/loot-presets'
import { useLootFilter } from '@/web/woke/loot-filter/store'
import { initLootFilterWidget } from '@/web/woke/loot-filter/widget'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { SAFETY_RULE_TYPE } from '@/web/woke/loot-filter/safety'
import { loadGameData } from '../helpers/game-data'
import { neverSink } from '../helpers/neversink'
import { fakeHost } from '../helpers/filter-host'
import type { FakeHost } from '../helpers/filter-host'

const sent = vi.hoisted(() => ({ host: null as FakeHost | null, log: null as null | ((lines: unknown[]) => void), toasts: [] as string[] }))

vi.mock('@/web/woke/shared/host', () => ({ hostRequest: (name: string, args: Record<string, unknown>) => sent.host!.request(name, args) }))
vi.mock('@/web/background/IPC', () => ({
  MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) },
  Host: {}
}))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: (fn: (lines: unknown[]) => void) => { sent.log = fn; return () => {} } }))
vi.mock('@/web/woke/loot-filter/build-input', () => ({ useBuildRuleInput: () => ref(null) }))
vi.mock('@/web/woke/loot-filter/prices', () => ({ useFilterPrices: () => ({ lookup: shallowRef(null), lootLookup: shallowRef(null), safety: shallowRef(null), items: shallowRef([]), currentLeague: shallowRef('Test'), updatedAt: shallowRef(null), wantPrices () {} }) }))
vi.mock('@/web/woke/loot-filter/active-filter', () => ({ publishActiveFilter () {} }))
vi.mock('@/web/woke/loot-filter/sounds', () => ({ customSoundsIn: () => [], installPackSounds: async () => 0 }))
vi.mock('@/web/woke/ui', () => ({ toast: (text: string) => { sent.toasts.push(text) } }))

beforeAll(loadGameData)

let host: FakeHost
beforeEach(() => {
  host = fakeHost()
  sent.host = host
  sent.toasts = []
  vi.spyOn(console, 'warn').mockImplementation(() => {})
})

function widget (over: Partial<LootFilterWidget> = {}): LootFilterWidget {
  const w = { wmId: 1, wmType: 'woke-loot-filter', wmTitle: '', wmWants: 'show', wmZorder: null, wmFlags: [] } as unknown as LootFilterWidget
  initLootFilterWidget(w)
  return reactive(Object.assign(w, over)) as LootFilterWidget
}

async function fromGitHub (level = 1) {
  // NeverSink is retired: strictness switches run on our own filter.
  const config = widget({ ownBase: true })
  config.neversink.on = true
  config.neversink.level = level
  const store = useLootFilter(() => config)
  await store.load()
  return { store, config }
}

// NeverSink's text as a filter file: what the safety net and profiles work on.
async function fromFile () {
  host.files.set('NeverSink.filter', neverSink('1-REGULAR'))
  const config = widget({ sourceName: 'NeverSink.filter' })
  const store = useLootFilter(() => config)
  await store.load()
  return { store, config }
}

describe('strictness switches that can\'t save (L3)', () => {
  it('a key press that can\'t save goes back, says why, and can be tried again', async () => {
    const { store, config } = await fromGitHub()
    host.writeFails = 1
    await store.stepLevel(1)
    expect(config.neversink.level).toBe(1)
    expect(config.strictAuto.paused).toBe(false)
    expect(store.doc.value?.strictness).toBe('1-REGULAR')
    expect(sent.toasts.at(-1)).toMatch(/^Couldn't switch to .*EPERM/)
    await store.stepLevel(1)
    expect(config.neversink.level).toBe(2)
    expect(parseFilter(host.writes.at(-1)!.text).strictness).toBe('2-SEMI-STRICT')
  })

  it('the ladder goes back when it can\'t save, and switches in the next town', async () => {
    const { store, config } = await fromGitHub()
    sent.log!([{ ev: { kind: 'area', areaId: 'MapWorldsStrand', areaLevel: 83 } }])
    host.writeFails = 1
    store.resumeLadder()
    await vi.waitFor(() => expect(sent.toasts.at(-1)).toMatch(/^Couldn't switch/))
    await vi.waitFor(() => expect(store.loading.value).toBe(false))
    expect(config.neversink.level).toBe(1)
    expect(store.doc.value?.strictness).toBe('1-REGULAR')
    store.resumeLadder()
    await vi.waitFor(() => expect(parseFilter(host.writes.at(-1)?.text ?? '').strictness).toBe('4-VERY-STRICT'))
    expect(config.neversink.level).toBe(4)
  })
})

describe('the safety net without prices', () => {
  const netStacks = (store: Awaited<ReturnType<typeof fromFile>>['store']) =>
    store.doc.value!.blocks.filter(b => b.type === SAFETY_RULE_TYPE && b.tier?.startsWith('stacks'))

  async function withRemembered (line: number) {
    const { store, config } = await fromFile()
    config.safetyNet = { on: true, minChaos: 20, last: { plain: [], unique: [], line, stacks: { 10: ['Orb of Alchemy', 'Chaos Orb'] } } }
    await store.load()
    return { store, config }
  }

  it('keeps remembered stacks at the line they were worked out for (L8)', async () => {
    const { store } = await withRemembered(20)
    expect(netStacks(store).flatMap(b => b.conditions.find(c => c.key === 'BaseType')!.values)).toEqual(['Orb of Alchemy', 'Chaos Orb'])
  })

  it('drops remembered stacks once the line is raised (L8)', async () => {
    const { store, config } = await withRemembered(20)
    config.safetyNet.minChaos = 50
    await store.load()
    expect(netStacks(store)).toEqual([])
  })

  it('leaves out a remembered stack you said isn\'t for you (L8)', async () => {
    const { store, config } = await withRemembered(20)
    config.netDismissed = { 'currency|Chaos Orb': Date.now() }
    await store.load()
    expect(netStacks(store).flatMap(b => b.conditions.find(c => c.key === 'BaseType')!.values)).toEqual(['Orb of Alchemy'])
  })

  it('the drop sound volume preset turns the net\'s sound down too (M5)', async () => {
    const { store, config } = await withRemembered(20)
    config.presets.volume = { on: true, percent: 50 }
    await store.load()
    const sound = netStacks(store)[0].actions.find(a => a.key === 'PlayAlertSound')
    expect(sound?.args).toEqual(['6', '100'])
  })
})

describe('filter profiles', () => {
  it('switching keeps your unsaved changes in the one you leave, then saves and loads the other in its own file', async () => {
    const { normalizeLootFilterWidget } = await import('@/web/woke/loot-filter/widget')
    const { addProfile } = await import('@/web/woke/loot-filter/profiles')
    const { store, config } = await fromFile()
    normalizeLootFilterWidget(config)
    await store.save()
    const boss = addProfile(config, 'Bossing', 'copy')
    // A change on the first profile, not saved yet.
    store.edit({ kind: 'visibility', type: 'currency', tier: 't1', visibility: 'Hide' } as never)
    const edited = config.edits.length
    const before = host.writes.length
    expect(await store.switchProfile(boss.id)).toBe(true)
    const names = host.writes.slice(before).map(w => w.name)
    // Your unsaved change isn't written to the game's file behind your back.
    expect(names).toEqual(['Bossing (woke).filter'])
    expect(config.activeProfile).toBe(boss.id)
    expect(config.edits.length).toBe(edited - 1)
    expect(store.dirty.value).toBe(false)
    // Its own undo steps: none yet.
    expect(store.timeline.value.steps).toEqual([])

    config.neversink.level = 4
    await store.load()
    expect(await store.switchProfile(1)).toBe(true)
    expect(config.edits.length).toBe(edited)
    expect(config.neversink.level).toBe(1)
    // Coming back is switching to it: its file now has the change.
    expect(host.writes.at(-1)!.name).toBe('NeverSink (woke).filter')
    expect(config.profiles.find(p => p.id === boss.id)?.data?.neversink?.level).toBe(4)
  })

  it('a strictness switch still loading when you switch profiles stays with the one you left', async () => {
    const { normalizeLootFilterWidget } = await import('@/web/woke/loot-filter/widget')
    const { addProfile } = await import('@/web/woke/loot-filter/profiles')
    const { store, config } = await fromGitHub()
    normalizeLootFilterWidget(config)
    await store.save()
    const boss = addProfile(config, 'Bossing', 'copy')
    const step = store.stepLevel(1)
    await store.switchProfile(boss.id)
    await step
    expect(config.activeProfile).toBe(boss.id)
    expect(config.neversink.level).toBe(1)
    const last = host.writes.at(-1)!
    expect(last.name).toBe('Bossing (woke).filter')
    expect(parseFilter(last.text).strictness).toBe('1-REGULAR')
    expect(host.writes.filter(w => w.name === 'Bossing (woke).filter').every(w => parseFilter(w.text).strictness === '1-REGULAR')).toBe(true)
  })
})

describe('the Loot tab opened for the first time after a save', () => {
  it('leaves the filter saved, and puts nothing in History', async () => {
    const { store, config } = await fromGitHub()
    config.presets.currency.on = true
    await nextTick()
    expect(await store.save()).toBeTruthy()
    expect(store.dirty.value).toBe(false)
    // Undo settles a change still on its way into the list.
    store.undoStep()
    store.redoStep()
    expect(store.timeline.value.steps).toHaveLength(1)
    migrateLootPresets(config.presets)
    expect((config.presets.currency.catMode as Record<string, unknown>).rcmig).toBe(2)
    await nextTick()
    store.undoStep()
    store.redoStep()
    expect(store.dirty.value).toBe(false)
    expect(store.timeline.value.steps).toHaveLength(1)
    config.presets.currency.line = 4
    await nextTick()
    expect(store.dirty.value).toBe(true)
  })
  // The review of PR 1870: with an old preset to carry over, a filter without
  // the mark is another filter than the same settings with it.
  it('a carried-over value put back by hand is still unsaved, with a row of its own', async () => {
    const { store, config } = await fromGitHub()
    config.presets.currency.on = true
    config.presets.lowMaps = { ...config.presets.lowMaps, on: true, tier: 14 }
    await nextTick()
    expect(await store.save()).toBeTruthy()
    store.undoStep()
    store.redoStep()
    migrateLootPresets(config.presets)
    expect(config.presets.currency.mapFrom).toBe(14)
    await nextTick()
    expect(store.dirty.value).toBe(true)
    store.undoStep()
    store.redoStep()
    expect(config.presets.currency.mapFrom).toBe(14)
    const steps = store.timeline.value.steps.length
    config.presets.currency.mapFrom = 1
    await nextTick()
    expect(store.dirty.value).toBe(true)
    store.undoStep()
    store.redoStep()
    expect(store.timeline.value.steps).toHaveLength(steps + 1)
    expect(store.timeline.value.at).toBe(steps + 1)
  })

  it('going back past the carry-over is unsaved', async () => {
    const { store, config } = await fromGitHub()
    config.presets.currency.on = true
    config.presets.lowMaps = { ...config.presets.lowMaps, on: true, tier: 14 }
    await nextTick()
    store.undoStep()
    store.redoStep()
    migrateLootPresets(config.presets)
    await nextTick()
    store.undoStep()
    store.redoStep()
    expect(store.timeline.value.steps).toHaveLength(2)
    config.presets.currency.mapFrom = 1
    await nextTick()
    expect(await store.save()).toBeTruthy()
    expect(store.dirty.value).toBe(false)
    store.goToStep(1)
    expect((config.presets.currency.catMode as Record<string, unknown>).rcmig).toBeUndefined()
    expect(config.presets.currency.mapFrom).toBe(1)
    expect(store.dirty.value).toBe(true)
  })
})
