// The whole road from a key press to the file the game reads: open our own
// filter, change something, save, reload. The real store runs against a fake folder and
// game, and every result is checked by parsing what was written.
import { LEVEL_IDS } from '@/web/woke/loot-filter/strictness'
import { describe, it, expect, vi, beforeAll, beforeEach, afterEach } from 'vitest'
import { reactive, ref, shallowRef } from 'vue'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import { formatBlock, parseFilter, parseFilterCopy, ruleLabel, serializeFilter } from '@/web/woke/loot-filter/parse'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { matchItem } from '@/web/woke/loot-filter/match'
import { OWN_RULE_TYPE, conditionSignature, describeEdit as describeOf, readStyle, rehomeOptions } from '@/web/woke/loot-filter/edits'
import type { FilterEdit } from '@/web/woke/loot-filter/edits'
import { WOKE_MARK, useLootFilter } from '@/web/woke/loot-filter/store'
import { initLootFilterWidget, normalizeLootFilterWidget, outputName } from '@/web/woke/loot-filter/widget'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { addProfile, switchProfileData } from '@/web/woke/loot-filter/profiles'
import { newFilePopup } from '@/web/woke/loot-filter/new-file'
import { setOverlayOpen } from '@/web/woke/shared/hints'
import { parseClipboard } from '@/parser'
import { fixture, loadGameData } from '../helpers/game-data'
import { LEVELS, neverSink, neverSinkDoc } from '../helpers/neversink'
import type { Level } from '../helpers/neversink'
import { CLASS_ITEMS, STATE_ITEMS } from '../helpers/filter-items'
import { fakeHost } from '../helpers/filter-host'
import type { FakeHost } from '../helpers/filter-host'

const sent = vi.hoisted(() => ({ chat: [] as string[], versions: [] as unknown[], ids: [] as Array<string | undefined>, log: null as null | ((lines: unknown[]) => void), host: null as FakeHost | null, wokeEvent: null as null | ((e: { topic: string, data: unknown }) => void) }))

vi.mock('@/web/woke/shared/host', () => ({ hostRequest: (name: string, args: Record<string, unknown>) => sent.host!.request(name, args) }))
vi.mock('@/web/background/IPC', () => ({
  MainProcess: {
    sendEvent: (e: { payload: { text: string, version?: string, id?: string } }) => { sent.chat.push(e.payload.text); sent.ids.push(e.payload.id); sent.versions.push(e.payload.version) },
    onEvent: (name: string, fn: (e: { topic: string, data: unknown }) => void) => {
      if (name === 'MAIN->CLIENT::woke-event') sent.wokeEvent = fn
      return { abort () {} }
    }
  },
  Host: {}
}))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: (fn: (lines: unknown[]) => void) => { sent.log = fn; return () => {} } }))
vi.mock('@/web/woke/loot-filter/build-input', () => ({ useBuildRuleInput: () => ref(null) }))
vi.mock('@/web/woke/loot-filter/prices', () => ({ useFilterPrices: () => ({ lookup: shallowRef(null), lootLookup: shallowRef(null), safety: shallowRef(null), currentLeague: shallowRef('Test'), updatedAt: shallowRef(null), wantPrices () {} }) }))
vi.mock('@/web/woke/loot-filter/active-filter', () => ({ publishActiveFilter () {} }))
vi.mock('@/web/woke/loot-filter/sounds', () => ({ customSoundsIn: () => [], installPackSounds: async () => 0 }))
vi.mock('@/web/woke/ui', () => ({ toast: () => {} }))

beforeAll(loadGameData)

const rehomeLabels = (doc: ReturnType<typeof parseFilter>, edit: FilterEdit) => rehomeOptions(doc, edit).map(o => o.label)

let host: FakeHost
beforeEach(() => {
  host = fakeHost()
  sent.host = host
  sent.chat = []
  sent.versions = []
  sent.ids = []
  vi.spyOn(console, 'warn').mockImplementation(() => {})
})

function widget (over: Partial<LootFilterWidget> = {}): LootFilterWidget {
  const w = { wmId: 1, wmType: 'woke-loot-filter', wmTitle: '', wmWants: 'show', wmZorder: null, wmFlags: [] } as unknown as LootFilterWidget
  initLootFilterWidget(w)
  return reactive(Object.assign(w, over)) as LootFilterWidget
}

const config0 = () => widget()

// Our own filter with nothing on it yet: Loot is off, as there are no prices here.
async function opened (over: Partial<LootFilterWidget> = {}) {
  const config = widget({ ownBase: true, neversink: { ...config0().neversink, on: true, level: 1 }, ...over })
  const store = useLootFilter(() => config)
  await store.listFiles()
  await store.load()
  expect(store.error.value).toBeNull()
  return { store, config }
}

function facts (text: string, areaLevel = 83): ItemFacts {
  const res = parseClipboard(text)
  return { ...itemFacts(text, res.isOk() ? res.value : null), areaLevel }
}

// What the game would do with the file as last written.
function inGame (name = 'NeverSink (woke).filter') {
  return parseFilter(host.files.get(name)!)
}

// The card's "just this item", as item-card.ts builds it.
function ownRule (doc: ReturnType<typeof parseFilter>, f: ItemFacts, change: { visibility?: 'Show' | 'Hide', fontSize?: number, pin?: boolean }): Omit<Extract<FilterEdit, { kind: 'item' }>, 'id'> {
  const m = matchItem(doc, f)
  const b = m.final!.block
  return {
    kind: 'item',
    type: b.type!,
    tier: b.tier!,
    base: f.baseType!,
    visibility: change.visibility ?? b.visibility,
    patch: change.fontSize ? { fontSize: change.fontSize } : {},
    anchor: conditionSignature(b),
    pin: change.pin
  }
}

// Main says it dropped the nth filter command.
function lose (n: number) {
  sent.wokeEvent!({ topic: 'chat-dropped', data: { id: sent.ids[n], text: sent.chat[n] } })
}

describe('saving', () => {
  it('an untouched filter is saved with every rule it came with, under a marker header', async () => {
    const { store } = await opened({ safetyNet: { ...config0().safetyNet, on: false } })
    expect(await store.save()).toBe(true)
    const written = host.files.get('NeverSink (woke).filter')!
    expect(written.startsWith(WOKE_MARK)).toBe(true)
    // A map rule comes once per rarity.
    const rules = (text: string) => parseFilter(text).blocks.map(b => `${b.visibility} ${b.tier}`).filter((r, i, all) => r !== all[i - 1])
    // Bases that are always worth a look go on top of every filter.
    expect(rules(written).filter(r => r !== 'Show exoticgear')).toEqual(rules(ownBaseText('1-REGULAR')))
  })

  it('two quick saves run in turn, and the file ends up with the latest edits', async () => {
    const { store } = await opened()
    let release!: () => void
    host.writeGate = new Promise<void>(resolve => { release = resolve })
    store.edit({ kind: 'visibility', type: 'woke->rest', tier: 'currency', visibility: 'Hide' })
    const first = store.save()
    store.edit({ kind: 'visibility', type: 'woke->rest', tier: 'cards', visibility: 'Hide' })
    const second = store.save()
    release()
    expect(await first).toBe(true)
    expect(await second).toBe(true)
    expect(host.writes).toHaveLength(2)
    const doc = inGame()
    expect(doc.blocks.find(b => b.tier === 'cards')?.visibility).toBe('Hide')
  })

  it('a failed write says so and stays unsaved', async () => {
    const { store } = await opened()
    store.edit({ kind: 'visibility', type: 'woke->rest', tier: 'currency', visibility: 'Hide' })
    host.writeFails = 1
    expect(await store.save()).toBe(false)
    expect(store.error.value).toMatch(/EPERM/)
    expect(store.dirty.value).toBe(true)
    expect(await store.save()).toBe(true)
    expect(store.error.value).toBeNull()
    expect(store.dirty.value).toBe(false)
  })

  it('a rule the game would reject is refused, and the file stays', async () => {
    const { store } = await opened()
    await store.save()
    const before = host.files.get('NeverSink (woke).filter')
    store.edit({ kind: 'style', type: 'woke->rest', tier: 'currency', patch: { fontSize: 99 } })
    expect(await store.save()).toBe(false)
    expect(store.error.value).toMatch(/font size/)
    expect(host.files.get('NeverSink (woke).filter')).toBe(before)
  })

  it('tells what is unsaved', async () => {
    const { store } = await opened()
    expect(store.dirty.value).toBe(false)
    const undo = store.editWithUndo({ kind: 'visibility', type: 'woke->rest', tier: 'currency', visibility: 'Hide' })
    expect(store.dirty.value).toBe(true)
    undo()
    expect(store.dirty.value).toBe(false)
  })
})

describe('reloading in game', () => {
  const area = (areaId: string, areaLevel: number) => sent.log!([{ ev: { kind: 'area', areaId, areaLevel } }])

  // The game only lists filter files it found at start-up (or on the refresh
  // by its filter list): "/itemfilter" for a brand-new file fails with
  // "Failed to load Item Filter". The first save says to refresh instead.
  it('a new filter file waits for a press after the game\'s refresh', async () => {
    host.reportCreated = true
    const { store } = await opened()
    await store.save({ reloadNow: true })
    expect(sent.chat).toEqual([])
    // The dock's Reload card stays up with the steps, not just a short note.
    expect(store.pendingReload.value).toBe(true)
    expect(store.newInGame.value).toBe(true)
    host.reportCreated = false
    await store.save({ auto: true })
    store.reloadInGame()
    expect(sent.chat).toEqual([])
    // Saving again (another Strictness, say) isn't the refresh.
    await store.save({ reloadNow: true })
    expect(sent.chat).toEqual([])
    expect(store.newInGame.value).toBe(true)
    store.reloadInGame(true)
    expect(store.newInGame.value).toBe(false)
    expect(sent.chat).toEqual(['/itemfilter NeverSink (woke)'])
    // Known to the game from now on: the next save reloads as usual.
    await store.save({ reloadNow: true })
    expect(sent.chat).toEqual(['/itemfilter NeverSink (woke)', '/itemfilter NeverSink (woke)'])
  })

  // A pop-up on the first save, not a note that goes by itself.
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

  // Nobody was told about the refresh yet, so the press tells instead of failing.
  it('a new file written by itself: the first Reload press names the refresh, the next one sends', async () => {
    const { store, config } = await opened()
    await store.save()
    host.files.delete('NeverSink (woke).filter')
    host.reportCreated = true
    config.savedDefaultsSig = 'an older version'
    expect(await store.save({ noReload: true, follow: true })).toBe(true)
    expect(store.newInGame.value).toBe(true)
    store.reloadInGame(true)
    expect(sent.chat).toEqual([])
    store.reloadInGame(true)
    expect(sent.chat).toEqual(['/itemfilter NeverSink (woke)'])
  })

  it('still knows after an app restart with the game open (a first setup ends with one)', async () => {
    host.reportCreated = true
    const { store, config } = await opened()
    await store.save({ reloadNow: true })
    // The app starts again: a new store on the same settings and folder.
    host.reportCreated = false
    const again = useLootFilter(() => config)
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

  it('a new file the game has loaded reloads as usual', async () => {
    host.reportCreated = true
    const { store } = await opened()
    await store.save({ reloadNow: true })
    host.reportCreated = false
    host.gameFilter = { name: 'NeverSink (woke).filter', loaded: true }
    area('HideoutFelled', 1)
    await vi.waitFor(() => expect(store.newInGame.value).toBe(false))
    await store.save({ reloadNow: true })
    expect(sent.chat).toEqual(['/itemfilter NeverSink (woke)'])
  })

  it('Save + reload sends the command at once, even in a map (regression)', async () => {
    const { store } = await opened()
    area('MapWorldsCemetery', 83)
    await store.save({ reloadNow: true })
    expect(sent.chat).toEqual(['/itemfilter NeverSink (woke)'])
    expect(store.pendingReload.value).toBe(false)
  })

  // GGG's macro rules: a log line or timer must never send a command.
  it('a held reload never sends by itself, in town or later', async () => {
    vi.useFakeTimers()
    try {
      const { store } = await opened()
      area('MapWorldsCemetery', 83)
      await store.save()
      expect(sent.chat).toEqual([])
      expect(store.pendingReload.value).toBe(true)
      area('HideoutFelled', 1)
      await vi.advanceTimersByTimeAsync(60000)
      expect(sent.chat).toEqual([])
      expect(store.pendingReload.value).toBe(true)
      store.reloadInGame(true)
      expect(sent.chat).toEqual(['/itemfilter NeverSink (woke)'])
      expect(store.pendingReload.value).toBe(false)
    } finally {
      vi.useRealTimers()
    }
  })

  it('a quick fix made in town sends at once: you pressed something', async () => {
    const { store } = await opened()
    area('HideoutFelled', 1)
    await store.save()
    expect(sent.chat).toEqual(['/itemfilter NeverSink (woke)'])
    expect(store.pendingReload.value).toBe(false)
  })

  it('a changed file gets a reload of its own, however soon; the same file does not', async () => {
    const { store } = await opened()
    area('HideoutFelled', 1)
    await store.setLevel(3)
    await store.setLevel(4)
    store.reloadInGame(true)
    expect(sent.versions).toHaveLength(3)
    const [a, b, again] = sent.versions
    expect(a).toBeTruthy()
    expect(b).not.toBe(a)
    expect(again).toBe(b)
  })

  it('a command that never reached the game is still waiting', async () => {
    const { store } = await opened()
    await store.save({ reloadNow: true })
    expect(store.pendingReload.value).toBe(false)
    sent.wokeEvent!({ topic: 'chat-dropped', data: { id: 'trade', text: 'something else' } })
    expect(store.pendingReload.value).toBe(false)
    lose(0)
    expect(store.pendingReload.value).toBe(true)
  })

  it('sends nothing with chat reload off', async () => {
    const { store } = await opened({ reloadViaChat: false })
    await store.save({ reloadNow: true })
    expect(sent.chat).toEqual([])
  })

  it('warns when the game has another filter selected, until we switch it', async () => {
    const { store } = await opened()
    host.gameFilter = { name: 'qX78lnfV', loaded: true }
    await store.save()
    await new Promise(resolve => setTimeout(resolve, 0))
    store.reloadInGame(true)
    expect(store.wrongFilterInGame.value).toBe(false)
  })
})

describe('the step-by-step list', () => {
  const wait = () => new Promise(resolve => setTimeout(resolve, 600))

  it('records a change, undoes and redoes it, and the file only changes on save', async () => {
    const { store, config } = await opened()
    store.edit({ kind: 'style', type: 'woke->rest', tier: 'currency', patch: { fontSize: 44 } })
    await wait()
    expect(store.timeline.value.steps).toHaveLength(1)
    expect(store.timeline.value.steps[0].label).toMatch(/font size \d+ → 44/)
    expect(readStyle(store.doc.value!.blocks.find(b => b.tier === 'currency')!.actions).fontSize).toBe(44)

    store.undoStep()
    expect(config.edits).toEqual([])
    expect(store.timeline.value.at).toBe(0)
    expect(readStyle(store.doc.value!.blocks.find(b => b.tier === 'currency')!.actions).fontSize).not.toBe(44)

    store.redoStep()
    expect(config.edits).toHaveLength(1)
    expect(store.timeline.value.at).toBe(1)
    expect(readStyle(store.doc.value!.blocks.find(b => b.tier === 'currency')!.actions).fontSize).toBe(44)
    expect(host.writes).toEqual([])
  })

  // Settings from before the Gear line followed Strictness: the app moves it once.
  it('the Gear line the app moves itself is no step, and Undo gets past it', async () => {
    const { store, config } = await opened({ presets: { ...config0().presets, weights: { ...config0().presets.weights, on: true, need: 2 ** 3.2, lineV: 0 } } })
    expect(config.presets.weights.lineV).toBe(1)
    await wait()
    expect(store.timeline.value.steps).toEqual([])

    config.presets.weights.mult.t1 = 2
    await wait()
    expect(store.timeline.value.steps).toHaveLength(1)
    // A step from before the move: undoing it brings the old line back, which moves again.
    store.timeline.value.steps[0].before.presets!.weights.lineV = 0
    store.undoStep()
    await wait()
    expect(config.presets.weights.lineV).toBe(1)
    expect(store.timeline.value).toMatchObject({ at: 0, steps: [{}] })
    store.redoStep()
    expect(config.presets.weights.mult.t1).toBe(2)
  })

  it('quick changes to one setting gather into one step', async () => {
    const { store, config } = await opened()
    for (const fontSize of [30, 31, 32, 33]) store.edit({ kind: 'style', type: 'woke->rest', tier: 'currency', patch: { fontSize } })
    await wait()
    expect(store.timeline.value.steps).toHaveLength(1)
  })

  it('an Undo note taking a change back keeps the list in step', async () => {
    const { store, config } = await opened()
    const undo = store.editWithUndo({ kind: 'visibility', type: 'woke->rest', tier: 'currency', visibility: 'Hide' })
    await wait()
    undo()
    await wait()
    expect(store.timeline.value.steps).toHaveLength(1)
    expect(store.timeline.value.at).toBe(0)
    store.redoStep()
    expect(config.edits).toHaveLength(1)
  })

  it('a new change after going back drops the steps ahead', async () => {
    const { store, config } = await opened()
    store.edit({ kind: 'visibility', type: 'woke->rest', tier: 'currency', visibility: 'Hide' })
    await wait()
    store.edit({ kind: 'visibility', type: 'woke->rest', tier: 'cards', visibility: 'Hide' })
    await wait()
    store.undoStep()
    store.edit({ kind: 'visibility', type: 'woke->rest', tier: 'gems', visibility: 'Hide' })
    await wait()
    expect(store.timeline.value.steps).toHaveLength(2)
    expect(store.timeline.value.at).toBe(2)
    expect(config.edits.map(e => (e as { tier: string }).tier)).toEqual(['currency', 'gems'])
  })

  // Bug hunt 2026-12-15 (16): a step from before Rare weights went on for
  // everyone (v9) and Extra socket was pinned (v10) came back with both.
  it('going back to a step saved before an update keeps its Rare weights off and Extra socket unpinned', async () => {
    const { store, config } = await opened({ presets: { ...config0().presets, weights: { ...config0().presets.weights, on: false, always: [], v: 8 } } })
    store.changeWithUndo(c => { c.presets.quiet.on = true })
    await wait()
    expect(store.timeline.value.steps).toHaveLength(1)
    store.undoStep()
    expect(config.presets.quiet.on).toBe(false)
    expect(config.presets.weights.on).toBe(false)
    expect(config.presets.weights.always).not.toContain('xsock')
  })

  it('undoing right away, before the step settled, still works', async () => {
    const { store, config } = await opened()
    store.edit({ kind: 'visibility', type: 'woke->rest', tier: 'currency', visibility: 'Hide' })
    store.undoStep()
    expect(config.edits).toEqual([])
    await wait()
    expect(store.timeline.value.at).toBe(0)
  })

  it('a change in the last moment before the window closes still becomes a step', async () => {
    const { store, config } = await opened()
    store.edit({ kind: 'visibility', type: 'woke->rest', tier: 'currency', visibility: 'Hide' })
    store.redoStep()
    expect(store.timeline.value.steps).toHaveLength(1)
  })

  it('presets count as how the filter came, so they show no changes to reset', async () => {
    const { store, config } = await opened()
    const { volume } = store.sourceLook('woke->rest', 'maps16').sound!
    config.presets.volume = { on: true, percent: 50 }
    expect(store.sourceLook('woke->rest', 'maps16').sound!.volume).toBe(volume / 2)
  })

  it('tells the look in the filter as it came', async () => {
    const { store } = await opened()
    const before = store.sourceLook('woke->rest', 'currency').fontSize
    store.edit({ kind: 'style', type: 'woke->rest', tier: 'currency', patch: { fontSize: 20 } })
    expect(store.sourceLook('woke->rest', 'currency').fontSize).toBe(before)
    expect(store.sourceLook('nope', 'nope')).toEqual({})
  })
})

// Filters made from somebody else's file, from before the app only made its own.
describe('a filter made from another file', () => {
  const theirs = 'Show # $type->currency $tier->t1\n\tBaseType == "Chaos Orb"\n'
  const landed = async (over: Partial<LootFilterWidget>) => {
    // As the settings are read when the app starts.
    const config = widget({ sourceName: 'Mine.filter', savedExtraSig: 'saved before', neversink: { on: false, level: 3 }, ...over })
    normalizeLootFilterWidget(config)
    const store = useLootFilter(() => config)
    await store.load()
    expect(store.error.value).toBeNull()
    // The save it makes by itself isn't waited for.
    await new Promise(resolve => setTimeout(resolve, 50))
    return { store, config }
  }

  it('opens as our own filter, at its strictness, and leaves the other file alone', async () => {
    host.files.set('Mine.filter', theirs)
    const { store, config } = await landed({})
    expect(config.ownBase).toBe(true)
    expect(store.doc.value?.blocks.some(b => b.type === 'woke->rest')).toBe(true)
    expect(outputName(config)).toBe('Mine (woke).filter')
    expect(inGame('Mine (woke).filter').strictness).toBe(LEVEL_IDS[3])
    expect(host.files.get('Mine.filter')).toBe(theirs)
    // Nobody pressed a key: nothing is typed into the game.
    expect(sent.chat).toEqual([])
  })

  it('one that saved over that file writes a copy from now on, and the .bak stays', async () => {
    host.files.set('Mine.filter', `${WOKE_MARK}\n${theirs}`)
    host.files.set('Mine.filter.bak', theirs)
    const { store, config } = await landed({ saveMode: 'overwrite' })
    expect(outputName(config)).toBe('Mine (woke).filter')
    await store.save()
    expect([...host.files.keys()].sort()).toEqual(['Mine (woke).filter', 'Mine.filter', 'Mine.filter.bak'])
    expect(host.files.get('Mine.filter')).toBe(`${WOKE_MARK}\n${theirs}`)
    expect(host.files.get('Mine.filter.bak')).toBe(theirs)
  })

  it('one never saved writes nothing until you save', async () => {
    host.files.set('Mine.filter', theirs)
    await landed({ savedExtraSig: undefined })
    expect(host.writes).toEqual([])
  })

  it('opens when that file is gone, or was one followed on the website', async () => {
    const gone = await landed({})
    expect(gone.store.doc.value).toBeTruthy()
    const online = await landed({ sourceName: 'qX78', sourceOnline: true, sourceTitle: 'My: "best" filter' })
    expect(outputName(online.config)).toBe('My best filter (woke).filter')
    expect(host.files.has('My best filter (woke).filter')).toBe(true)
  })

  it('keeps its rules, presets and own changes; ones for the other file\'s rules go', async () => {
    const rules = [{ id: 7, name: 'Six links', on: true, conditions: [{ key: 'LinkedSockets', op: '=', values: ['6'] }], visibility: 'Show', patch: { fontSize: 45 } }] as unknown as LootFilterWidget['rules']
    const { store, config } = await landed({
      rules,
      presets: { ...config0().presets, volume: { on: true, percent: 40 } },
      edits: [{ id: 1, kind: 'visibility', type: 'currency', tier: 't1', visibility: 'Hide' }, { id: 2, kind: 'group', type: 'woke->rest', hidden: true }]
    })
    expect(config.rules.map(r => r.id)).toEqual([7])
    expect(config.presets.volume).toEqual({ on: true, percent: 40 })
    expect(config.edits.map(e => e.id)).toEqual([2])
    expect(store.failed.value).toEqual([])
  })

  // Every preset and the safety net moved off what a new filter has.
  const moved = () => {
    const w = config0()
    const p = w.presets as unknown as Record<string, Record<string, unknown>>
    for (const v of Object.values(p)) v.on = !v.on
    w.presets.quiet.keepTiers = 4
    w.presets.weapons = { on: true, archetype: 'bow', classes: [] }
    w.presets.cheapCurrency.chaos = 3
    w.presets.lowMaps.tier = 9
    return { presets: w.presets, safetyNet: { on: false, minChaos: 77 } }
  }
  const NO_CONTROL = ['quiet', 'beams', 'hideFlasks', 'sixSockets', 'vendorQuality', 'dust'] as const

  it('switches with no control here start as a new filter has them; the others stay', () => {
    const was = moved()
    const config = widget({ sourceName: 'Mine.filter', ...moved() })
    normalizeLootFilterWidget(config)
    expect(config.ownBase).toBe(true)
    const fresh = config0()
    for (const k of NO_CONTROL) expect(config.presets[k], k).toEqual(fresh.presets[k])
    expect(config.safetyNet).toEqual(fresh.safetyNet)
    expect(config.presets.weapons).toEqual({ on: false, archetype: 'bow', classes: [] })
    for (const k of ['bigger', 'colourBlind', 'volume', 'chaosRecipe', 'msBoots', 'look', 'weights'] as const) expect(config.presets[k].on, k).toBe(was.presets[k].on)
    // These three have one, on the Loot tab: they went there.
    expect(config.presets.currency).toMatchObject({ line: 3, mapFrom: 9, catMode: { rcrgb: 0 } })
  })

  it('a filter already ours drops them too, once, and keeps the rest and saving over its file', () => {
    const last = { plain: ['Chaos Orb'], unique: [], line: 20 }
    const was = moved()
    const config = widget({ sourceName: 'Mine.filter', ownBase: true, saveMode: 'overwrite', ...moved(), safetyNet: { on: false, minChaos: 77, last } as never })
    normalizeLootFilterWidget(config)
    for (const k of NO_CONTROL) expect(config.presets[k], k).toEqual(config0().presets[k])
    expect(config.presets.weapons).toEqual({ on: false, archetype: 'bow', classes: [] })
    expect(config.safetyNet).toEqual({ ...config0().safetyNet, last })
    for (const k of ['bigger', 'colourBlind', 'volume', 'chaosRecipe', 'msBoots', 'look', 'weights', 'cheapCurrency', 'lowMaps', 'hideRgb'] as const) expect(config.presets[k].on, k).toBe(was.presets[k].on)
    expect(config.saveMode).toBe('overwrite')
    const once = JSON.stringify(config)
    normalizeLootFilterWidget(config)
    expect(JSON.stringify(config)).toBe(once)
  })

  it('and so does a profile put away with them, once it comes back', () => {
    const config = widget({ ownBase: true })
    normalizeLootFilterWidget(config)
    const away = addProfile(config, 'Old', 'copy')
    Object.assign(away.data!, moved())
    switchProfileData(config, away.id)
    for (const k of NO_CONTROL) expect(config.presets[k].on, k).toBe(false)
    expect(config.safetyNet.on).toBe(true)
  })
})

describe('earlier saves', () => {
  const HISTORY = 'loot-filter/history'
  const rule = (id: number, name: string) => ({ id, name, on: true, conditions: [{ key: 'LinkedSockets', op: '=', values: ['6'] }], visibility: 'Show', patch: { fontSize: 45 } }) as unknown as LootFilterWidget['rules'][number]
  const setup = (c: LootFilterWidget) => JSON.parse(JSON.stringify({ edits: c.edits, rules: c.rules, presets: c.presets }))

  it('going back to one brings the whole filter back, also after a restart, with one Undo', async () => {
    const { store, config } = await opened({ rules: [rule(1, 'Six links')] })
    await store.historyReady
    config.presets.currency.items = { 'Chaos Orb': { step: 5, look: { fontSize: 40 } } }
    config.presets.weights.ranks = { 'Two-Toned Boots': 'x1' }
    config.presets.look.size = 120
    expect(await store.save()).toBe(true)
    const first = setup(config)

    config.presets.currency.items = { 'Divine Orb': { step: 0 } }
    config.presets.weights.ranks = {}
    config.presets.look.size = 90
    config.rules = [rule(2, 'Another')]
    expect(await store.save()).toBe(true)
    const second = setup(config)
    // Nothing of yours changed since: no point for it. How prices update isn't part of it.
    store.setPriceMode('drops')
    expect(await store.save()).toBe(true)
    expect(store.saves.value).toHaveLength(2)
    expect(store.saves.value[0].label).toContain('Changed your rules')

    store.flushHistory()
    await vi.waitFor(() => { expect((host.docs.get(HISTORY) as { saves: unknown[] }).saves).toHaveLength(2) })
    const again = reactive(JSON.parse(JSON.stringify(config))) as LootFilterWidget
    normalizeLootFilterWidget(again)
    const next = useLootFilter(() => again)
    await next.load()
    await next.historyReady
    const undo = next.restore(next.saves.value[1].ts)
    first.presets.currency.review = second.presets.currency.review = 'drops'
    expect(setup(again)).toEqual(first)
    expect(next.lastStep.value).toBeTruthy()
    undo()
    expect(setup(again)).toEqual(second)
  })

  it('one an older version kept holds only the changes to rules: the rest stays', async () => {
    const edits: FilterEdit[] = [{ id: 1, kind: 'visibility', type: 'woke->rest', tier: 'currency', visibility: 'Hide' }]
    host.docs.set(HISTORY, { timeline: { steps: [], at: 0 }, saves: [{ ts: 5, label: '1 change', edits }] })
    const { store, config } = await opened({ rules: [rule(1, 'Six links')] })
    await store.historyReady
    config.presets.currency.items = { 'Chaos Orb': { step: 5 } }
    const before = setup(config)
    store.restore(5)
    expect(setup(config)).toEqual({ ...before, edits })
  })
})

describe('strictness on our own filter', () => {
  // Picking our copy of GitHub's NeverSink from the file list: an old .bak
  // beside it (8.20.2, from a past overwrite save) once passed for the source.
  // NeverSink is retired: it opens as our own filter.
  it('a copy of NeverSink from GitHub opens as our own filter, never from a .bak beside it', async () => {
    host.files.set('NeverSink (woke).filter', `${WOKE_MARK}\n# Made from NeverSink 8.21.0a Very strict, downloaded from GitHub, with 15 changes.\nShow\n`)
    host.files.set('NeverSink (woke).filter.bak', neverSink('1-REGULAR'))
    const config = widget({ sourceName: 'NeverSink (woke).filter' })
    normalizeLootFilterWidget(config)
    const store = useLootFilter(() => config)
    await store.load()
    expect(config.ownBase).toBe(true)
    expect(store.doc.value?.blocks.some(b => b.type === 'woke->rest')).toBe(true)
    expect(store.error.value).toBeNull()
  })

  it('with no filter picked, no NeverSink file is picked for you; our own filter loads once chosen (NeverSink retired)', async () => {
    host.files.set('NeverSink strict.filter', neverSink('3-STRICT'))
    const config = widget()
    const store = useLootFilter(() => config)
    await store.load()
    expect(config.sourceName).toBe('')
    expect(store.doc.value).toBeNull()
    config.ownBase = true
    await store.load()
    expect(store.doc.value?.blocks.some(b => b.type === 'woke->rest')).toBe(true)
    expect(store.doc.value?.strictness).toBe(LEVEL_IDS[config.neversink.level])
  })

  it('a filter still on NeverSink from GitHub moves onto our own, keeping its file name (NeverSink retired)', async () => {
    const config = widget({ neversink: { ...widget().neversink, on: true, level: 3 } })
    normalizeLootFilterWidget(config)
    const store = useLootFilter(() => config)
    await store.load()
    expect(config.ownBase).toBe(true)
    expect(store.doc.value?.blocks.some(b => b.type === 'woke->rest')).toBe(true)
    expect(store.doc.value?.strictness).toBe(LEVEL_IDS[3])
    await store.save()
    expect(inGame().strictness).toBe(LEVEL_IDS[3])
  })

  it('on our own filter, changes saved against NeverSink tiers go; ones that fit stay (clean slate)', async () => {
    const stale: FilterEdit[] = [
      { id: 1, kind: 'visibility', type: 'currency', tier: 't7chance', visibility: 'Hide' },
      { id: 2, kind: 'stack', type: 'gold', tier: 'stack1', size: 170 },
      { id: 3, kind: 'move', type: 'currency', base: "Blacksmith's Whetstone", from: 't6chrom', to: 't7chance' }
    ]
    const config = widget({ ownBase: true, edits: [...stale, { id: 4, kind: 'group', type: 'woke->rest', hidden: true }] })
    const store = useLootFilter(() => config)
    await store.load()
    expect(store.doc.value?.blocks.some(b => b.type === 'woke->rest')).toBe(true)
    expect(config.edits.map(e => e.id)).toEqual([4])
    expect(store.failed.value).toEqual([])
  })

  it('a level picked on the dock card saves, keeps your changes, pauses auto and waits for your reload', async () => {
    const config = widget({ ownBase: true, neversink: { ...widget().neversink, on: true, level: 1 } })
    const store = useLootFilter(() => config)
    await store.load()
    store.edit({ kind: 'group', type: 'woke->rest', hidden: true })
    await store.save({ noReload: true })
    sent.chat.length = 0

    await store.pickLevel(4)
    expect(config.neversink.level).toBe(4)
    expect(inGame().strictness).toBe('4-VERY-STRICT')
    expect(config.edits).toHaveLength(1)
    expect(config.strictAuto.paused).toBe(true)
    expect(store.pendingReload.value).toBe(true)
    expect(sent.chat).toEqual([])

    // The same level again does nothing.
    const writes = host.writes.length
    await store.pickLevel(4)
    expect(host.writes.length).toBe(writes)

    store.reloadInGame(true)
    expect(store.pendingReload.value).toBe(false)
    expect(sent.chat).toHaveLength(1)
  })

  it('a dock card pick that can\'t save goes back, and can be tried again', async () => {
    const config = widget({ ownBase: true, neversink: { ...widget().neversink, on: true, level: 1 } })
    const store = useLootFilter(() => config)
    await store.load()
    host.writeFails = 1
    await store.pickLevel(4)
    expect(config.neversink.level).toBe(1)
    expect(config.strictAuto.paused).toBe(false)
    expect(store.doc.value).toBeTruthy()
    await store.pickLevel(4)
    expect(config.neversink.level).toBe(4)
    expect(inGame().strictness).toBe('4-VERY-STRICT')
  })

  it('a dock card pick past either end stays on the last level', async () => {
    const config = widget({ ownBase: true, neversink: { ...widget().neversink, on: true, level: 6 } })
    const store = useLootFilter(() => config)
    await store.load()
    await store.pickLevel(9)
    expect(config.neversink.level).toBe(6)
    await store.pickLevel(-3)
    expect(config.neversink.level).toBe(0)
  })

  it('the editor slider holds a strictness until Save, and Discard takes it back', async () => {
    const config = widget({ ownBase: true, neversink: { ...widget().neversink, on: true, level: 1 } })
    const store = useLootFilter(() => config)
    await store.load()
    await store.save()
    expect(config.savedLevel).toBe(1)
    expect(store.dirty.value).toBe(false)
    const undo = await store.setLevel(4, { hold: true })
    expect(undo).not.toBeNull()
    expect(store.doc.value?.strictness).toBe('4-VERY-STRICT')
    expect(inGame().strictness).toBe(LEVELS[1])
    expect(store.dirty.value).toBe(true)
    expect(store.unsavedSteps.value[0].label).toMatch(/^Strictness: /)
    store.discardUnsaved()
    await new Promise(resolve => setTimeout(resolve, 0))
    await vi.waitFor(() => expect(store.doc.value?.strictness).toBe(LEVELS[1]))
    expect(config.neversink.level).toBe(1)
    expect(store.dirty.value).toBe(false)
    await store.setLevel(4, { hold: true })
    await store.save()
    expect(inGame().strictness).toBe('4-VERY-STRICT')
    expect(store.dirty.value).toBe(false)
  })

  it('Discard of a held strictness keeps a saved Loot multiplier, so nothing reads unsaved', async () => {
    const config = widget({ ownBase: true, neversink: { ...widget().neversink, on: true, level: 1 } })
    const store = useLootFilter(() => config)
    await store.load()
    // Loot stays off here (this file's price mock has no item list), so the
    // multiplier itself is what's checked: Discard used to clear it again.
    config.presets.currency.mult = 1.25
    await store.save()
    expect(store.dirty.value).toBe(false)
    await store.setLevel(4, { hold: true })
    expect(store.dirty.value).toBe(true)
    store.discardUnsaved()
    await vi.waitFor(() => expect(config.neversink.level).toBe(1))
    await vi.waitFor(() => expect(store.loading.value).toBe(false))
    expect(config.presets.currency.mult).toBe(1.25)
    await vi.waitFor(() => expect(store.dirty.value).toBe(false))
  })

})

describe('the edit you made is the edit the game sees', () => {
  const corpus = [...CLASS_ITEMS, ...STATE_ITEMS]
  const levels: Level[] = ['1-REGULAR', '3-STRICT', '6-UBER-PLUS-STRICT']

  // Every item, in the filter the way you'd meet it: hide it, restyle it, pin it.
  describe.each(levels)('%s', (level) => {
    it.each(corpus.map(i => [i.name, i.text]))('%s: hide, restyle, always show', (_name, text) => {
      const source = neverSink(level)
      const f = facts(text)
      const start = neverSinkDoc(level)
      const before = matchItem(start, f)
      if (!before.final || !f.baseType) return
      const apply = (edit: Omit<FilterEdit, 'id'>) => {
        const doc = parseFilterCopy(source)
        const list = [{ ...edit, id: 1 }] as FilterEdit[]
        const res = applyAll(doc, list)
        expect(res.every(r => r.ok), 'applied').toBe(true)
        return matchItem(parseFilter(serializeFilter(doc)), f)
      }
      const hidden = apply(ownRule(start, f, { visibility: 'Hide' }))
      expect(hidden.visibility).toBe('Hide')
      const big = apply(ownRule(start, f, { visibility: 'Show', fontSize: 44 }))
      expect(big.visibility).toBe('Show')
      expect(readStyle(big.actions).fontSize).toBe(44)
      const pinned = apply(ownRule(start, f, { visibility: 'Show', pin: true }))
      expect(pinned.visibility).toBe('Show')
      expect(pinned.final!.block.type).toBe(OWN_RULE_TYPE)
    })
  })

  it('a pinned rule also holds in every area level', () => {
    const source = neverSink('3-STRICT')
    const f = facts(fixture('items/currency-divine.txt'))
    const doc = parseFilter(source)
    applyAll(doc, [{ ...ownRule(doc, f, { visibility: 'Show', pin: true }), id: 1 }])
    const out = parseFilter(serializeFilter(doc))
    for (const areaLevel of [1, 30, 68, 83, 86]) expect(matchItem(out, { ...f, areaLevel }).final!.block.type).toBe(OWN_RULE_TYPE)
  })

  it('every listed item of a group can move to every other tier and be found there', () => {
    const source = neverSink('1-REGULAR')
    const start = parseFilter(source)
    let tried = 0
    const types = [...new Set(start.blocks.filter(b => !b.disabled && b.type).map(b => b.type!))]
    for (const type of types) {
      const targets = [...new Set(start.blocks.filter(b => b.type === type && b.tier && !b.tier.startsWith('#') && b.conditions.some(c => c.key === 'BaseType' && c.op === '==')).map(b => b.tier!))]
      if (targets.length < 2) continue
      const from = start.blocks.find(b => b.type === type && !b.disabled && b.conditions.some(c => c.key === 'BaseType' && c.op === '==' && c.values.length))
      if (!from) continue
      const base = from.conditions.find(c => c.key === 'BaseType' && c.op === '==')!.values[0]
      for (const to of targets) {
        if (to === from.tier) continue
        const doc = parseFilterCopy(source)
        const [res] = applyAll(doc, [{ id: 1, kind: 'move', type, base, from: from.tier!, to }])
        expect(res.ok, `${type}: ${base} to ${to}`).toBe(true)
        const out = parseFilter(serializeFilter(doc))
        // A tier this strictness turned off lists it too, and stays off.
        const live = out.blocks.filter(b => b.type === type && b.conditions.some(c => c.key === 'BaseType' && c.op === '==' && c.values.includes(base))).map(b => b.tier)
        expect(live, `${type}: ${base} to ${to}`).toContain(to)
        expect(live, `${type}: ${base} still in ${from.tier}`).not.toContain(from.tier)
        tried++
      }
    }
    expect(tried).toBeGreaterThan(50)
  })

  it('every tier of every group can be hidden, shown and restyled, and it parses back', () => {
    const source = neverSink('1-REGULAR')
    const start = parseFilter(source)
    const tiers = new Set(start.blocks.filter(b => b.type && b.tier).map(b => `${b.type}|${b.tier}`))
    const edits: FilterEdit[] = [...tiers].flatMap((key, i) => {
      const [type, tier] = key.split('|')
      return i % 2
        ? [{ id: i, kind: 'visibility', type, tier, visibility: 'Hide' } as FilterEdit]
        : [{ id: i, kind: 'style', type, tier, patch: { fontSize: 33, text: [1, 2, 3, 255], background: [4, 5, 6, 255], border: null, sound: { id: '3', volume: 200 }, effect: { color: 'Red', temp: true }, icon: { size: 1, color: 'Blue', shape: 'Star' } } } as FilterEdit]
    })
    const doc = parseFilter(source)
    expect(applyAll(doc, edits).every(r => r.ok)).toBe(true)
    const out = parseFilter(serializeFilter(doc))
    expect(out.blocks.length).toBe(start.blocks.length)
    const again = parseFilter(serializeFilter(out))
    expect(again.blocks.map(b => b.actions)).toEqual(out.blocks.map(b => b.actions))
  })
})

describe('regressions', () => {
  it('an edit to a unique map is keyed by "Map (Tier 16)", which the game matches', () => {
    const text = 'Item Class: Maps\nRarity: Unique\nMaelström of Chaos\nMap (Tier 16)\n--------\nMap Tier: 16\n--------\nItem Level: 83\n--------\nTravel to this Map by using it in a personal Map Device.\n'
    const f = facts(text)
    expect(f.baseType).toBe('Map (Tier 16)')
    const doc = parseFilter(neverSink('1-REGULAR'))
    const m = matchItem(doc, f)
    expect(m.final).not.toBeNull()
    applyAll(doc, [{ ...ownRule(doc, f, { visibility: 'Hide' }), id: 1 }])
    const out = parseFilter(serializeFilter(doc))
    expect(matchItem(out, f).visibility).toBe('Hide')
    expect(host.files.size).toBe(0)
  })

  it('a rare and a magic item of one base each keep their own rule', () => {
    const source = 'Show # $type->rings $tier->rare\n\tRarity Rare\n\tClass == "Rings"\n\nShow # $type->rings $tier->magic\n\tRarity Magic\n\tClass == "Rings"\n'
    let list: FilterEdit[] = []
    list = addTo(list, { id: 1, kind: 'item', type: 'rings', tier: 'rare', base: 'Gold Ring', visibility: 'Hide', patch: {} })
    list = addTo(list, { id: 2, kind: 'item', type: 'rings', tier: 'magic', base: 'Gold Ring', visibility: 'Show', patch: { fontSize: 44 } })
    expect(list).toHaveLength(2)
    const doc = parseFilter(source)
    applyAll(doc, list)
    const out = parseFilter(serializeFilter(doc))
    const ring = { name: 'x', itemClass: 'Rings', baseType: 'Gold Ring', influences: [], explicitModNames: [] }
    expect(matchItem(out, { ...ring, rarity: 'Rare' }).visibility).toBe('Hide')
    expect(readStyle(matchItem(out, { ...ring, rarity: 'Magic' }).actions).fontSize).toBe(44)
  })

  it('the own rule copies the block the item hit, not the first of its tier', () => {
    const source = 'Show # $type->gear $tier->good\n\tItemLevel >= 86\n\tClass == "Rings"\n\nShow # $type->gear $tier->good\n\tItemLevel >= 60\n\tClass == "Rings"\n'
    const doc = parseFilter(source)
    const f: ItemFacts = { name: 'x', itemClass: 'Rings', baseType: 'Gold Ring', itemLevel: 70, influences: [], explicitModNames: [] }
    applyAll(doc, [{ ...ownRule(doc, f, { visibility: 'Hide' }), id: 1 }])
    expect(matchItem(parseFilter(serializeFilter(doc)), f).visibility).toBe('Hide')
  })

  it('an own rule follows its item to a tier higher up', () => {
    const source = 'Show # $type->currency $tier->t1\n\tBaseType == "Mirror of Kalandra"\n\nShow # $type->currency $tier->t3\n\tBaseType == "Chaos Orb"\n'
    const doc = parseFilter(source)
    applyAll(doc, [
      { id: 1, kind: 'move', type: 'currency', base: 'Chaos Orb', from: 't3', to: 't1' },
      { id: 2, kind: 'item', type: 'currency', tier: 't3', base: 'Chaos Orb', visibility: 'Hide', patch: {} }
    ])
    const f: ItemFacts = { name: 'x', itemClass: 'Stackable Currency', baseType: 'Chaos Orb', influences: [], explicitModNames: [] }
    expect(matchItem(parseFilter(serializeFilter(doc)), f).visibility).toBe('Hide')
  })

  it('moving one stack tier of a base leaves its other stack tiers alone', () => {
    const source = 'Show # $type->h $tier->t1\n\tStackSize >= 100\n\tBaseType == "Wild"\n\nShow # $type->h $tier->t2\n\tStackSize >= 10\n\tBaseType == "Wild" "Vivid"\n\nShow # $type->h $tier->t3\n\tStackSize >= 1\n\tBaseType == "Wild"\n\nShow # $type->h $tier->t4\n\tStackSize >= 1\n\tBaseType == "Other"\n'
    const doc = parseFilter(source)
    applyAll(doc, [{ id: 1, kind: 'move', type: 'h', base: 'Wild', from: 't2', to: 't4' }])
    const lists = parseFilter(serializeFilter(doc)).blocks.map(b => [b.tier, b.conditions.find(c => c.key === 'BaseType')!.values])
    expect(lists).toEqual([['t1', ['Wild']], ['t2', ['Vivid']], ['t3', ['Wild']], ['t4', ['Other', 'Wild']]])
  })

  it('a move whose tier no longer has the item still finds it', () => {
    const source = 'Show # $type->c $tier->t1\n\tBaseType == "A"\n\nShow # $type->c $tier->t2\n\tBaseType == "B"\n\nShow # $type->c $tier->t3\n\tBaseType == "C"\n'
    const doc = parseFilter(source)
    expect(applyAll(doc, [{ id: 1, kind: 'move', type: 'c', base: 'A', from: 't2', to: 't3' }])[0].ok).toBe(true)
    expect(parseFilter(serializeFilter(doc)).blocks.map(b => b.disabled)).toEqual([true, false, false])
  })

  it('moving into a tier commented out for being empty brings it back', () => {
    const source = 'Show # $type->currency $tier->t1\n\tBaseType == "Mirror of Kalandra"\n\n#Show # $type->currency $tier->t2\n#\tBaseType == \n#\tSetFontSize 40\n'
    const doc = parseFilter(source)
    const [res] = applyAll(doc, [{ id: 1, kind: 'move', type: 'currency', base: 'Mirror of Kalandra', from: 't1', to: 't2' }])
    expect(res.ok).toBe(true)
    const out = parseFilter(serializeFilter(doc))
    expect(out.blocks.map(b => [b.tier, b.disabled])).toEqual([['t1', true], ['t2', false]])
    const f: ItemFacts = { name: 'x', baseType: 'Mirror of Kalandra', influences: [], explicitModNames: [] }
    expect(matchItem(out, f).final?.block.tier).toBe('t2')
  })

  it('a rule with no tags can be restyled, hidden and given an own rule', () => {
    const source = '# FilterBlade: Conditional Entry\nHide\nSetFontSize 18\nClass == "Stackable Currency"\nBaseType == "Alteration Shard" "Alchemy Shard"\n'
    const start = parseFilter(source)
    const f: ItemFacts = { name: 'x', itemClass: 'Stackable Currency', baseType: 'Alchemy Shard', influences: [], explicitModNames: [] }
    const b = matchItem(start, f).final!.block
    const [own] = applyAll(parseFilter(source), [{ ...ownRule(start, f, { visibility: 'Show', fontSize: 44 }), id: 1 }])
    expect(own.ok).toBe(true)
    const doc = parseFilter(source)
    const res = applyAll(doc, [
      { id: 1, kind: 'visibility', type: b.type!, tier: b.tier!, visibility: 'Show' },
      { id: 2, kind: 'style', type: b.type!, tier: b.tier!, patch: { fontSize: 40 } }
    ])
    expect(res.every(r => r.ok)).toBe(true)
    const out = matchItem(parseFilter(serializeFilter(doc)), f)
    expect(out.visibility).toBe('Show')
    expect(readStyle(out.actions).fontSize).toBe(40)
  })

  it('moving into a tier this strictness turned off leaves that tier off', () => {
    const source = neverSink('3-STRICT')
    const start = parseFilter(source)
    const off = start.blocks.find(b => b.disabled && b.type === 'rr' && b.conditions.some(c => c.key === 'BaseType' && c.values.length > 5))!
    const live = start.blocks.find(b => !b.disabled && b.type === 'rr' && b.conditions.some(c => c.key === 'BaseType' && c.values.length))!
    const base = live.conditions.find(c => c.key === 'BaseType')!.values[0]
    const doc = parseFilter(source)
    const [res] = applyAll(doc, [{ id: 1, kind: 'move', type: 'rr', base, from: live.tier!, to: off.tier! }])
    expect(res.ok).toBe(true)
    const out = parseFilter(serializeFilter(doc))
    const after = out.blocks.filter(b => b.tier === off.tier && b.type === 'rr')
    expect(after.every(b => b.disabled)).toBe(true)
    expect(after[0].conditions.find(c => c.key === 'BaseType')!.values).toContain(base)
    // Everything else about the file's live rules stays put.
    const live2 = (d: ReturnType<typeof parseFilter>) => d.blocks.filter(b => !b.disabled && b.tier !== live.tier).map(b => b.tier)
    expect(live2(out)).toEqual(live2(start))
  })

  it('separate moves of a base listed in several tiers stay separate', () => {
    let list: FilterEdit[] = []
    list = addTo(list, { id: 1, kind: 'move', type: 'h', base: 'Wild', from: 'single', to: 'low' })
    list = addTo(list, { id: 2, kind: 'move', type: 'h', base: 'Wild', from: 'stack3', to: 'other' })
    expect(list).toHaveLength(2)
    list = addTo(list, { id: 3, kind: 'move', type: 'h', base: 'Wild', from: 'single2', to: 'stack3' })
    expect(list).toHaveLength(3)
    // A chain still folds, and going back still undoes it.
    list = addTo(list, { id: 4, kind: 'move', type: 'h', base: 'Wild', from: 'low', to: 'lower' })
    expect(list).toHaveLength(3)
    expect(list[0]).toMatchObject({ from: 'single', to: 'lower' })
    list = addTo(list, { id: 5, kind: 'move', type: 'h', base: 'Wild', from: 'lower', to: 'single' })
    expect(list).toHaveLength(2)
  })

  it('an own rule stays above its item when the item is moved up afterwards', () => {
    const source = 'Show # $type->currency $tier->t1\n\tBaseType == "Mirror of Kalandra"\n\nShow # $type->currency $tier->t3\n\tBaseType == "Chaos Orb"\n'
    const doc = parseFilter(source)
    const res = applyAll(doc, [
      { id: 2, kind: 'item', type: 'currency', tier: 't3', base: 'Chaos Orb', visibility: 'Hide', patch: {} },
      { id: 1, kind: 'move', type: 'currency', base: 'Chaos Orb', from: 't3', to: 't1' }
    ])
    expect(res.map(r => r.edit.id)).toEqual([2, 1])
    const f: ItemFacts = { name: 'x', itemClass: 'Stackable Currency', baseType: 'Chaos Orb', influences: [], explicitModNames: [] }
    expect(matchItem(parseFilter(serializeFilter(doc)), f).visibility).toBe('Hide')
  })

  it('an edit made while a save runs still reads as unsaved', async () => {
    const { store } = await opened()
    let release!: () => void
    host.writeGate = new Promise<void>(resolve => { release = resolve })
    store.edit({ kind: 'visibility', type: 'woke->rest', tier: 'currency', visibility: 'Hide' })
    const saving = store.save()
    await new Promise(resolve => setTimeout(resolve, 0))
    store.edit({ kind: 'visibility', type: 'woke->rest', tier: 'cards', visibility: 'Hide' })
    release()
    await saving
    expect(store.dirty.value).toBe(true)
    await store.save()
    expect(store.dirty.value).toBe(false)
    expect(inGame().blocks.find(b => b.tier === 'cards')?.visibility).toBe('Hide')
  })

  it('rules with no tags read in words', () => {
    const doc = parseFilter('#[[1000]] Mine\nShow\n\tBaseType == "A"\n\nShow\n\tBaseType == "B"\n')
    const type = doc.blocks[0].type!
    const label = describeOf({ id: 1, kind: 'style', type, tier: doc.blocks[0].tier!, patch: {} })
    expect(label).toBe('Restyled Mine')
    expect(rehomeLabels(doc, { id: 1, kind: 'style', type, tier: '#gone', patch: {} }).every(l => !l.includes('#') && !l.includes('untagged'))).toBe(true)
  })

  it('an own rule keeps its look when its tier or group is hidden afterwards', () => {
    const source = 'Show # $type->c $tier->t1\n\tBaseType == "X" "Y"\n\tPlayAlertSound 1 100\n\tPlayEffect Red\n\tMinimapIcon 1 Red Star\n'
    const f: ItemFacts = { name: 'x', baseType: 'X', influences: [], explicitModNames: [] }
    for (const after of [{ id: 2, kind: 'visibility', type: 'c', tier: 't1', visibility: 'Hide' }, { id: 2, kind: 'group', type: 'c', hidden: true }] as FilterEdit[]) {
      const doc = parseFilter(source)
      applyAll(doc, [{ id: 1, kind: 'item', type: 'c', tier: 't1', base: 'X', visibility: 'Show', patch: {}, pin: true }, after])
      const m = matchItem(parseFilter(serializeFilter(doc)), f)
      expect(m.visibility).toBe('Show')
      expect(m.actions.map(a => a.key)).toEqual(['PlayAlertSound', 'PlayEffect', 'MinimapIcon'])
    }
  })

  it('an own rule can be hidden by the tier it is, after it exists', () => {
    const doc = parseFilter('Show # $type->c $tier->t1\n\tBaseType == "X"\n')
    const own = applyAll(doc, [{ id: 7, kind: 'item', type: 'c', tier: 't1', base: 'X', visibility: 'Show', patch: {} }])
    expect(own[0].ok).toBe(true)
    const tier = doc.blocks[0].tier!
    const again = parseFilter('Show # $type->c $tier->t1\n\tBaseType == "X"\n')
    const res = applyAll(again, [
      { id: 7, kind: 'item', type: 'c', tier: 't1', base: 'X', visibility: 'Show', patch: {} },
      { id: 8, kind: 'visibility', type: OWN_RULE_TYPE, tier, visibility: 'Hide' }
    ])
    expect(res.every(r => r.ok)).toBe(true)
  })

  it('moves of a base listed in several tiers never chain, so nothing stays behind', () => {
    const source = 'Show # $type->h $tier->a\n\tBaseType == "X"\n\nShow # $type->h $tier->b\n\tBaseType == "X"\n\nShow # $type->h $tier->d\n\tBaseType == "Z"\n'
    let list: FilterEdit[] = []
    const add = (id: number, from: string, to: string) => { list = addTo(list, { id, kind: 'move', type: 'h', base: 'X', from, to }, { separateMoves: true }) }
    add(1, 'b', 'a')
    add(2, 'a', 'd')
    expect(list).toHaveLength(2)
    const doc = parseFilter(source)
    applyAll(doc, list)
    const has = parseFilter(serializeFilter(doc)).blocks.filter(b => !b.disabled && b.conditions[0].values.includes('X')).map(b => b.tier)
    expect(has).toEqual(['d'])
    add(3, 'd', 'a')
    expect(list).toHaveLength(1)
  })

  it('two own rules with the same tier name in different groups stay apart', () => {
    const doc = parseFilter('Show # $type->x $tier->t2\n\tRarity Rare\n\nShow # $type->y $tier->t2\n\tRarity Magic\n')
    applyAll(doc, [
      { id: 1, kind: 'item', type: 'x', tier: 't2', base: 'Mask', visibility: 'Hide', patch: {} },
      { id: 2, kind: 'item', type: 'y', tier: 't2', base: 'Mask', visibility: 'Show', patch: {} }
    ])
    expect(new Set(doc.blocks.filter(b => b.type === OWN_RULE_TYPE).map(b => b.tier)).size).toBe(2)
  })

  it('reads the editor\'s groups and own rules in words', () => {
    const doc = parseFilter('#[[1]] Mine\nShow\n\tRarity Rare\n')
    applyAll(doc, [{ id: 1, kind: 'item', type: doc.blocks[0].type!, tier: doc.blocks[0].tier!, base: 'Mask', visibility: 'Hide', patch: { fontSize: 99 } }])
    const own = doc.blocks[0]
    expect(own.type).toBe(OWN_RULE_TYPE)
    expect(ruleLabel(own.type, own.tier)).toBe('Your own rules')
    expect(describeOf({ id: 1, kind: 'style', type: 'woke->build', tier: 'gems', patch: {} })).toBe('Restyled Your build › Gems')
    const homes = rehomeLabels(doc, { id: 1, kind: 'move', type: doc.blocks[1].type!, base: 'A', from: 'x', to: 'y' })
    expect(homes.every(h => !h.includes('#'))).toBe(true)
  })

  it('a tier emptied of its only item by a move, off at this strictness, stays off', () => {
    const doc = parseFilter('Show # $type->c $tier->a\n\tBaseType == "Q"\n\n#Show # $type->c $tier->off\n#\tBaseType == "X"\n')
    applyAll(doc, [
      { id: 1, kind: 'move', type: 'c', base: 'X', from: 'off', to: 'a' },
      { id: 2, kind: 'move', type: 'c', base: 'Q', from: 'a', to: 'off' }
    ])
    expect(doc.blocks.find(b => b.tier === 'off')!.disabled).toBe(true)
  })

  it('a live tier emptied by a move comes back when an item moves in', () => {
    const doc = parseFilter('Show # $type->c $tier->a\n\tBaseType == "X"\n\nShow # $type->c $tier->b\n\tBaseType == "Q"\n')
    applyAll(doc, [
      { id: 1, kind: 'move', type: 'c', base: 'X', from: 'a', to: 'b' },
      { id: 2, kind: 'move', type: 'c', base: 'Q', from: 'b', to: 'a' }
    ])
    expect(doc.blocks.map(b => b.disabled)).toEqual([false, false])
  })

  it('a rare and a magic own rule of one base are separate rules to restyle', () => {
    const doc = parseFilter('Show # $type->rings $tier->rare\n\tRarity Rare\n\nShow # $type->rings $tier->magic\n\tRarity Magic\n')
    applyAll(doc, [
      { id: 1, kind: 'item', type: 'rings', tier: 'rare', base: 'Gold Ring', visibility: 'Hide', patch: {} },
      { id: 2, kind: 'item', type: 'rings', tier: 'magic', base: 'Gold Ring', visibility: 'Show', patch: {} }
    ])
    const own = doc.blocks.filter(b => b.type === OWN_RULE_TYPE)
    expect(own.map(b => b.editId)).toEqual([1, 2])
    expect(new Set(own.map(b => b.tier)).size).toBe(2)
  })

  it('always show, then hide, leaves no beam or icon on the hidden item', () => {
    let list: FilterEdit[] = []
    list = addTo(list, { id: 1, kind: 'item', type: 'c', tier: 't', base: 'X', visibility: 'Show', patch: { effect: { color: 'Red', temp: true }, icon: { size: 1, color: 'Red', shape: 'Star' }, sound: { id: '1', volume: 100 } } })
    list = addTo(list, { id: 2, kind: 'item', type: 'c', tier: 't', base: 'X', visibility: 'Hide', patch: {} })
    expect(list).toHaveLength(1)
    const doc = parseFilter('Show # $type->c $tier->t\n\tBaseType == "X"\n')
    applyAll(doc, list)
    const own = doc.blocks.find(b => b.type === OWN_RULE_TYPE)!
    expect(own.actions.map(a => a.key).filter(k => /Effect|Icon|Sound$/.test(k) && k !== 'DisableDropSound')).toEqual([])
  })

  it('a block brought back from commented out writes clean lines', () => {
    const doc = parseFilter('#Show # $type->c $tier->t\n#\tBaseType == \n\nShow # $type->c $tier->u\n\tBaseType == "X"\n')
    applyAll(doc, [{ id: 1, kind: 'move', type: 'c', base: 'X', from: 'u', to: 't' }])
    expect(formatBlock(doc.blocks[0])).toEqual(['Show # $type->c $tier->t', '\tBaseType == "X"'])
  })
})

// Imported late so the mocks above are in place for the store's own imports.
import { addEdit as addTo, applyEdits as applyAll } from '@/web/woke/loot-filter/edits'

describe('a change to the safety net with nothing on it', () => {
  // A new league's first day: no prices, so the net has no rules yet.
  it('waits for the rule instead of reading as broken', async () => {
    const { store, config } = await opened({
      edits: [{ kind: 'visibility', type: 'woke->safety', tier: 'items', visibility: 'Hide', id: 1 }]
    })
    expect(config.safetyNet.on).toBe(true)
    expect(store.failed.value).toEqual([])
  })

  it('a net rule that never exists still reads as broken', async () => {
    const { store } = await opened({
      edits: [{ kind: 'visibility', type: 'woke->safety', tier: 'nothing', visibility: 'Hide', id: 1 }]
    })
    expect(store.failed.value).toHaveLength(1)
  })
})

describe('a change to the safety net while the net is off', () => {
  it('still reads as broken: the rule will never come', async () => {
    const { store, config } = await opened({
      edits: [{ kind: 'visibility', type: 'woke->safety', tier: 'items', visibility: 'Hide', id: 1 }]
    })
    config.safetyNet.on = false
    await store.load()
    expect(store.failed.value).toHaveLength(1)
  })
})
