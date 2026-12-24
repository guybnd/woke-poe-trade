// An update that ships new defaults (base ranks, tuning: defaults-stamp.ts)
// writes the filter again by itself, keeping what you set ("update all that
// stuff EXCEPT stuff the user set manually"). A saved stamp other than
// today's stands for a file written by an older version. Same harness as
// filter-price-flows-poe2.test.ts, in both games.
import fs from 'fs'
import path from 'path'
import { describe, it, expect, vi, beforeAll, afterAll, beforeEach, afterEach } from 'vitest'
import { effectScope, nextTick, reactive, ref, shallowRef } from 'vue'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { useLootFilter } from '@/web/woke/loot-filter/store'
import { initLootFilterWidget, normalizeLootFilterWidget } from '@/web/woke/loot-filter/widget'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import type { PriceLookup } from '@/web/woke/loot-filter/economy'
import type { NetList } from '@/web/woke/loot-filter/safety'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { activeGame } from '@/web/woke/game'
import { loadOwnTables, ownTables } from '@/web/woke/loot-filter/own-lists'
import { DEFAULTS_V, defaultsStamp } from '@/web/woke/loot-filter/defaults-stamp'
import { WEIGHTS_V, normalizeWeights } from '@/web/woke/loot-filter/weight-settings'
import { resetRanks } from '@/web/woke/loot-filter/weight-rank'
import { loadGameData } from '../helpers/game-data'
import { fakeHost } from '../helpers/filter-host'
import type { FakeHost } from '../helpers/filter-host'
import { poe2, setupPoe2Filter } from '../helpers/poe2/poe2-filter'

const sent = vi.hoisted(() => ({ chat: [] as string[], host: null as FakeHost | null, toasts: [] as string[], version: { value: '1.330.46' }, noPresetRules: false, countsReview: false }))

vi.mock('@/web/woke/loot-filter/timeline', async (original) => {
  const real = await original<typeof import('@/web/woke/loot-filter/timeline')>()
  return { ...real, withoutPriceMode: (p: Parameters<typeof real.withoutPriceMode>[0]) => sent.countsReview ? p : real.withoutPriceMode(p) }
})

vi.mock('@/web/woke/loot-filter/compose', async (original) => {
  const real = await original<typeof import('@/web/woke/loot-filter/compose')>()
  return {
    ...real,
    composeFilter: (...args: Parameters<typeof real.composeFilter>) => {
      const out = real.composeFilter(...args)
      return sent.noPresetRules ? { ...out, presetSig: '[]' } : out
    }
  }
})

vi.mock('@/web/woke/shared/host', () => ({ hostRequest: (name: string, args: Record<string, unknown>) => sent.host!.request(name, args) }))
vi.mock('@/web/background/IPC', () => ({
  MainProcess: {
    sendEvent: (e: { payload: { text: string } }) => { sent.chat.push(e.payload.text) },
    onEvent: () => ({ abort () {} }),
    // The running app's version (IPC.ts): an update changes it.
    version: sent.version
  },
  Host: {}
}))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: () => () => {} }))
vi.mock('@/web/woke/loot-filter/build-input', () => ({ useBuildRuleInput: () => ref(null) }))
vi.mock('@/web/woke/loot-filter/prices', () => ({ useFilterPrices: () => P }))
vi.mock('@/web/woke/loot-filter/active-filter', () => ({ publishActiveFilter () {} }))
vi.mock('@/web/woke/loot-filter/sounds', () => ({ customSoundsIn: () => [], installPackSounds: async () => 0 }))
vi.mock('@/web/woke/ui', () => ({ toast: (text: string) => { sent.toasts.push(text) } }))

const P = {
  lookup: shallowRef<PriceLookup | null>(null),
  get lootLookup () { return P.lookup },
  safety: shallowRef<PriceLookup | null>(null),
  net2: shallowRef<((doc: FilterDoc) => NetList) | null>(null),
  currentLeague: shallowRef<string | null>('Keepers'),
  league: shallowRef<string | null>(null),
  items: shallowRef<never[]>([]),
  breakdown: shallowRef(null),
  pricedTypes: shallowRef(null),
  updatedAt: shallowRef<number | null>(null),
  wantPrices () {}
}

const OUTPUT = 'NeverSink (woke).filter'
let host: FakeHost
beforeAll(loadGameData)
beforeEach(() => {
  host = fakeHost()
  sent.host = host
  sent.chat = []
  sent.toasts = []
  sent.noPresetRules = false
  sent.countsReview = false
  sent.version.value = '1.330.46'
  P.lookup.value = (_, base) => ({ 'House of Mirrors': 1000, 'The Doctor': 900 } as Record<string, number>)[base] != null ? { chaos: 900, thin: false } : null
  P.updatedAt.value = Date.now()
  P.league.value = null
})
afterEach(() => { scopes.splice(0).forEach(s => { s.stop() }) })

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

const settled = async () => { for (let i = 0; i < 4; i++) { await nextTick(); await new Promise(resolve => setTimeout(resolve, 0)) } }

// A filter saved once, then the app opened again as after an update: a
// second store on the same config, as a restart has.
async function savedThenReopened (stamp: string | undefined, mine: (s: ReturnType<typeof useLootFilter>) => void = () => {}) {
  const config = widget({ ownBase: true, sourceName: OUTPUT })
  const first = make(() => config)
  await first.listFiles()
  await first.load()
  mine(first)
  await first.save()
  await settled()
  expect(config.savedDefaultsSig).toBeTruthy()
  if (stamp === undefined) delete config.savedDefaultsSig
  else config.savedDefaultsSig = stamp
  const writes = host.writes.length
  const store = make(() => config)
  await store.listFiles()
  await store.load()
  await settled()
  return { store, config, wrote: host.writes.slice(writes).filter(w => w.name === OUTPUT) }
}

// A change of yours: the first shown rule of woke's own file, hidden.
type Edit = { kind: 'visibility', type: string, tier: string, visibility: 'Hide' }
function pickEdit (s: ReturnType<typeof useLootFilter>): Edit {
  const b = s.doc.value!.blocks.find(x => x.type && x.tier && x.visibility === 'Show' && !x.disabled)!
  return { kind: 'visibility', type: b.type!, tier: b.tier!, visibility: 'Hide' }
}

// Settings as 1.330.47 itself saved them (its own code, both games), each with
// what a player could set there.
const SAVED = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../testing/fixtures/loot-filter-saves/1.330.47.json'), 'utf8')) as Record<'poe1' | 'poe2', Record<string, LootFilterWidget>>

function cases (game: 'poe1' | 'poe2') {
  async function updated (name: string, file = true) {
    sent.version.value = '1.330.48'
    P.league.value = 'Keepers'
    P.safety.value = game === 'poe1' ? P.lookup.value : null
    if (!ownTables.value) await loadOwnTables()
    if (file) host.files.set(OUTPUT, 'Show\n')
    const config = reactive(JSON.parse(JSON.stringify(SAVED[game][name]))) as LootFilterWidget
    normalizeLootFilterWidget(config)
    const store = make(() => config)
    await store.listFiles()
    await store.load()
    await settled()
    return { config, store, wrote: () => host.writes.filter(w => w.name === OUTPUT).length }
  }
  it.each(Object.keys(SAVED[game]))('saved by 1.330.47 and opened by today\'s: not unsaved, and written by itself (%s)', async (name) => {
    const { config, store, wrote } = await updated(name)
    expect(store.failed.value).toEqual([])
    expect(store.userDirty()).toBe(false)
    expect(store.dirty.value).toBe(false)
    expect(wrote()).toBe(1)
    // The next start has nothing left to do.
    scopes.splice(0).forEach(s => { s.stop() })
    normalizeLootFilterWidget(config)
    const again = make(() => config)
    await again.listFiles()
    await again.load()
    await settled()
    expect(again.dirty.value).toBe(false)
    expect(wrote()).toBe(1)
  })

  it('a build type changed before the update\'s own write still reads as unsaved', async () => {
    const { config, store } = await updated('switches with no control now', false)
    expect(store.userDirty()).toBe(false)
    const { weapons } = config.presets
    config.presets.weapons = { ...weapons, archetype: 'bow', classes: [] }
    await settled()
    expect(store.userDirty()).toBe(true)
    config.presets.weapons = weapons
    await settled()
    expect(store.userDirty()).toBe(false)
  })

  it('a base in Never since 1.330.47: Reset ranks is a change of yours, and Discard takes it back', async () => {
    // No file to write over: the last save keeps the old shape.
    const { config, store, wrote } = await updated('a base in Never', false)
    expect(wrote()).toBe(0)
    expect(store.userDirty()).toBe(false)
    const never = { ...config.presets.weights.bases }
    expect(Object.values(never)).toEqual(['never'])
    resetRanks(config)
    await settled()
    expect(config.presets.weights.bases).toEqual({})
    expect(store.userDirty()).toBe(true)
    store.discardUnsaved()
    await settled()
    expect(config.presets.weights.bases).toEqual(never)
    expect(store.userDirty()).toBe(false)
    expect(store.dirty.value).toBe(false)
  })

  it('writes the file again by itself when the shipped defaults changed', async () => {
    const { config, wrote } = await savedThenReopened('older-version')
    expect(wrote.length).toBe(1)
    expect(config.savedDefaultsSig).not.toBe('older-version')
  })

  it('an app update writes the file once by itself, then leaves it', async () => {
    const config = widget({ ownBase: true, sourceName: OUTPUT })
    const first = make(() => config)
    await first.listFiles()
    await first.load()
    await first.save()
    await settled()
    const before = config.savedDefaultsSig
    // Restarted on the next release: same defaults, new version.
    sent.version.value = '1.330.47'
    const reopen = async () => {
      const writes = host.writes.length
      const store = make(() => config)
      await store.listFiles()
      await store.load()
      await settled()
      return host.writes.slice(writes).filter(w => w.name === OUTPUT)
    }
    expect((await reopen()).length).toBe(1)
    expect(config.savedDefaultsSig).not.toBe(before)
    expect(await reopen()).toEqual([])
  })

  it('an app update never writes while you have unsaved changes', async () => {
    const config = widget({ ownBase: true, sourceName: OUTPUT })
    const first = make(() => config)
    await first.listFiles()
    await first.load()
    await first.save()
    await settled()
    const saved = host.files.get(OUTPUT)
    first.edit(pickEdit(first))
    expect(first.dirty.value).toBe(true)
    sent.version.value = '1.330.47'
    const writes = host.writes.length
    // Restarted on the new release with the change still unsaved.
    const store = make(() => config)
    await store.listFiles()
    await store.load()
    await settled()
    expect(store.userDirty()).toBe(true)
    expect(host.writes.slice(writes).filter(w => w.name === OUTPUT)).toEqual([])
    expect(host.files.get(OUTPUT)).toBe(saved)
  })

  // Saved by a release with an older WEIGHTS_V, then opened by this one, which
  // moves the weights on load (normalizeLootFilterWidget).
  async function savedWithOlderWeights () {
    const config = widget({ ownBase: true, sourceName: OUTPUT })
    config.presets.weights.on = true
    const first = make(() => config)
    await first.listFiles()
    await first.load()
    config.presets.weights.v = WEIGHTS_V - 1
    await first.save()
    await settled()
    expect(first.dirty.value).toBe(false)
    scopes.splice(0).forEach(s => { s.stop() })
    sent.version.value = '1.330.47'
    config.presets.weights = normalizeWeights(config.presets.weights)
    expect(config.presets.weights.v).toBe(WEIGHTS_V)
    const writes = host.writes.length
    return { config, wrote: () => host.writes.slice(writes).filter(w => w.name === OUTPUT) }
  }
  const reopen = async (config: LootFilterWidget) => {
    const store = make(() => config)
    await store.listFiles()
    await store.load()
    await settled()
    return store
  }

  it.each([
    ['quiet mode and fewer beams', (c: LootFilterWidget) => { c.presets.quiet.on = c.presets.beams.on = true }],
    ['a preset with rules of its own', (c: LootFilterWidget) => { c.presets.sixSockets.on = c.presets.vendorQuality.on = true }],
    ['no safety net', (c: LootFilterWidget) => { c.safetyNet.on = false }]
  ])('an update that drops switches with no control isn\'t a change of yours: %s', async (_name, old) => {
    const config = widget({ ownBase: true, sourceName: OUTPUT })
    old(config)
    const first = make(() => config)
    await first.listFiles()
    await first.load()
    await first.save()
    await settled()
    scopes.splice(0).forEach(s => { s.stop() })
    const writes = host.writes.length
    sent.version.value = '1.330.47'
    normalizeLootFilterWidget(config)
    const store = await reopen(config)
    expect(store.userDirty()).toBe(false)
    expect(store.dirty.value).toBe(false)
    expect(host.writes.slice(writes).filter(w => w.name === OUTPUT).length).toBe(1)
  })

  it('an update that moves the gear weights isn\'t a change of yours: written once, not unsaved', async () => {
    const { config, wrote } = await savedWithOlderWeights()
    const store = await reopen(config)
    expect(store.userDirty()).toBe(false)
    expect(store.dirty.value).toBe(false)
    expect(wrote().length).toBe(1)
    await reopen(config)
    expect(wrote().length).toBe(1)
  })

  it('a gear weight changed and not saved before such an update still reads as unsaved', async () => {
    const { config, wrote } = await savedWithOlderWeights()
    const r2 = config.presets.weights.mult.r2
    config.presets.weights.mult.r2 = r2 + 3
    const store = await reopen(config)
    expect(store.userDirty()).toBe(true)
    expect(store.dirty.value).toBe(true)
    expect(wrote()).toEqual([])
    // Put back, it's as saved again, and the update's own write goes ahead.
    config.presets.weights.mult.r2 = r2
    await settled()
    expect(store.dirty.value).toBe(false)
    expect(wrote().length).toBe(1)
  })

  it('any other change not saved before such an update still reads as unsaved', async () => {
    const { config, wrote } = await savedWithOlderWeights()
    const look = await reopen(reactive(JSON.parse(JSON.stringify(config))) as LootFilterWidget)
    const edit = pickEdit(look)
    scopes.splice(0).forEach(s => { s.stop() })
    const before = wrote().length
    config.edits = [{ ...edit, id: 1 }]
    const store = await reopen(config)
    expect(store.userDirty()).toBe(true)
    expect(wrote().length).toBe(before)
  })

  it('the safety net turned off and not saved before an update still reads as unsaved', async () => {
    const { config, wrote } = await savedWithOlderWeights()
    config.safetyNet.on = false
    config.savedExtraSig = 'saved-with-the-net-on'
    const store = await reopen(config)
    expect(store.dirty.value).toBe(true)
    expect(wrote()).toEqual([])
  })

  it('the version IPC shows before the main process answers counts as none', async () => {
    sent.version.value = '0.0.00000'
    const { wrote } = await savedThenReopened(undefined).then(async ({ config }) => {
      const writes = host.writes.length
      const store = make(() => config)
      await store.listFiles()
      await store.load()
      await settled()
      return { wrote: host.writes.slice(writes).filter(w => w.name === OUTPUT) }
    })
    expect(wrote).toEqual([])
  })

  it('a config from before the stamp existed takes today\'s defaults once', async () => {
    const { config, wrote } = await savedThenReopened(undefined)
    expect(wrote.length).toBe(1)
    expect(config.savedDefaultsSig).toBeTruthy()
  })

  it('leaves the file alone when the defaults are the same', async () => {
    const { wrote } = await savedThenReopened(undefined).then(async ({ config }) => {
      const writes = host.writes.length
      const store = make(() => config)
      await store.listFiles()
      await store.load()
      await settled()
      return { wrote: host.writes.slice(writes).filter(w => w.name === OUTPUT) }
    })
    expect(wrote).toEqual([])
  })

  it('keeps what you set: your own change is still in the rewritten file', async () => {
    let edit: Edit | null = null
    const { store, wrote } = await savedThenReopened('older-version', s => { edit = pickEdit(s); s.edit(edit) })
    expect(wrote.length).toBe(1)
    if (!edit) throw new Error('no edit')
    const e: Edit = edit
    const block = parseFilter(wrote[0].text).blocks.find(b => b.type === e.type && b.tier === e.tier)
    expect(block?.visibility).toBe('Hide')
    expect(store.dirty.value).toBe(false)
  })

  it('the Reload note names everything one write brought, not only who asked', async () => {
    if (!ownTables.value) await loadOwnTables()
    const config = widget({ ownBase: true, sourceName: OUTPUT })
    config.presets.currency.on = true
    P.league.value = 'Keepers'
    const first = make(() => config)
    await first.listFiles()
    await first.load()
    await first.save()
    await settled()
    // Restarted after an update, with prices that moved meanwhile.
    config.savedDefaultsSig = 'older-version'
    config.savedLootSig = 'older-prices'
    const store = make(() => config)
    await store.listFiles()
    await store.load()
    await settled()
    expect(store.netWaitsForReload.value).toBe(true)
    expect([...store.autoWhy.value].sort()).toEqual(['prices', 'update'])
  })

  it('the update note\'s Save + reload writes your changes and the update together', async () => {
    const config = widget({ ownBase: true, sourceName: OUTPUT })
    const first = make(() => config)
    await first.listFiles()
    await first.load()
    await first.save()
    await settled()
    first.edit(pickEdit(first))
    config.savedDefaultsSig = 'older-version'
    await first.load()
    await settled()
    expect(first.updateWaits.value).toBe(true)
    const writes = host.writes.length
    // What the note's button does.
    await first.save({ reloadNow: true })
    await settled()
    expect(host.writes.slice(writes).filter(w => w.name === OUTPUT).length).toBe(1)
    expect(first.updateWaits.value).toBe(false)
    expect(first.dirty.value).toBe(false)
    expect(config.savedDefaultsSig).not.toBe('older-version')
  })

  it('no update note without an update, or without changes of yours', async () => {
    const config = widget({ ownBase: true, sourceName: OUTPUT })
    const first = make(() => config)
    await first.listFiles()
    await first.load()
    await first.save()
    await settled()
    expect(first.updateWaits.value).toBe(false)
    first.edit(pickEdit(first))
    await settled()
    // An unsaved change alone: no update is waiting.
    expect(first.updateWaits.value).toBe(false)
  })

  it('waits while you have unsaved changes', async () => {
    const config = widget({ ownBase: true, sourceName: OUTPUT })
    const first = make(() => config)
    await first.listFiles()
    await first.load()
    await first.save()
    await settled()
    config.savedDefaultsSig = 'older-version'
    const writes = host.writes.length
    first.edit(pickEdit(first))
    expect(first.dirty.value).toBe(true)
    // The app reloads the filter (a strictness step, say): not written.
    await first.load()
    await settled()
    expect(host.writes.slice(writes).filter(w => w.name === OUTPUT)).toEqual([])
  })

  it('writes once you undo your unsaved changes', async () => {
    const config = widget({ ownBase: true, sourceName: OUTPUT })
    const first = make(() => config)
    await first.listFiles()
    await first.load()
    await first.save()
    await settled()
    first.edit(pickEdit(first))
    await settled()
    expect(first.dirty.value).toBe(true)
    // An update lands while the change is unsaved: nothing written yet.
    config.savedDefaultsSig = 'older-version'
    const writes = host.writes.length
    await first.load()
    await settled()
    expect(host.writes.slice(writes).filter(w => w.name === OUTPUT)).toEqual([])
    // The dock says so until the change goes.
    expect(first.updateWaits.value).toBe(true)
    first.undoStep()
    await settled()
    expect(first.dirty.value).toBe(false)
    expect(host.writes.slice(writes).filter(w => w.name === OUTPUT).length).toBe(1)
    expect(config.savedDefaultsSig).not.toBe('older-version')
    expect(first.updateWaits.value).toBe(false)
    // The Reload note names why the file changed.
    expect(first.netWaitsForReload.value).toBe(true)
    expect(first.autoWhy.value).toEqual(['update'])
  })
}

// Up to 1.330.46 PoE 2 left out the boots switch's rule (`noPresetRules`).
async function savedWithBootsLeftOut (review?: true) {
  const config = widget({ ownBase: true, sourceName: OUTPUT })
  config.safetyNet.on = false
  config.presets.msBoots.on = true
  sent.noPresetRules = true
  // How prices update counted as a change then too.
  if (review) config.presets.currency.review = review
  sent.countsReview = review != null
  const first = make(() => config)
  await first.listFiles()
  await first.load()
  await first.save()
  await settled()
  expect(first.dirty.value).toBe(false)
  scopes.splice(0).forEach(s => { s.stop() })
  sent.noPresetRules = false
  sent.countsReview = false
  if (review) expect(config.savedSettings?.presets?.currency.review).toBe(review)
  sent.version.value = '1.330.47'
  const writes = host.writes.length
  const reopen = async () => {
    const store = make(() => config)
    await store.listFiles()
    await store.load()
    await settled()
    return store
  }
  return { config, reopen, wrote: () => host.writes.slice(writes).filter(w => w.name === OUTPUT) }
}

function bootsCases () {
  it('the boots rule an update brings is written once by itself', async () => {
    const { reopen, wrote } = await savedWithBootsLeftOut()
    const store = await reopen()
    expect(wrote().length).toBe(1)
    expect(wrote()[0].text).toContain('msboots')
    expect(store.dirty.value).toBe(false)
    await reopen()
    expect(wrote().length).toBe(1)
  })

  it('also with Ask about every move on when it was saved', async () => {
    const { reopen, wrote } = await savedWithBootsLeftOut(true)
    const store = await reopen()
    expect(wrote().length).toBe(1)
    expect(store.dirty.value).toBe(false)
  })

  it('it waits while a preset, the net or the Strictness is changed and not saved', async () => {
    for (const change of [
      (c: LootFilterWidget) => { c.presets.bigger.on = !c.presets.bigger.on },
      (c: LootFilterWidget) => { c.safetyNet.on = true },
      (c: LootFilterWidget) => { c.savedLevel = c.neversink.level + 1; c.ownBase = true }
    ]) {
      const { config, reopen, wrote } = await savedWithBootsLeftOut()
      change(config)
      await reopen()
      expect(wrote()).toEqual([])
      scopes.splice(0).forEach(s => { s.stop() })
    }
  })
}

// Saved while a Wombgift was one Loot tab row (up to 1.330.48), opened by
// today's, which has one per item level.
const OLD_GIFT = 'Ancient Wombgift'
const giftRows = (c: LootFilterWidget) => Object.keys(c.presets.currency.items).filter(n => n.includes('Wombgift'))
async function savedWithOneGiftRow () {
  P.league.value = 'Keepers'
  P.safety.value = P.lookup.value
  if (!ownTables.value) await loadOwnTables()
  const config = widget({ ownBase: true, sourceName: OUTPUT })
  config.presets.currency.on = true
  const first = make(() => config)
  await first.listFiles()
  await first.load()
  for (const [name, step] of [[OLD_GIFT, 0], ['Divine Orb', 4], ['Chaos Orb', 3]] as const) {
    config.presets.currency.items = { ...config.presets.currency.items, [name]: { step } }
    // Its own undo step: the store gathers changes for half a second.
    await new Promise(resolve => setTimeout(resolve, 600))
  }
  await first.save()
  await settled()
  expect(first.dirty.value).toBe(false)
  expect(giftRows(config)).toEqual([OLD_GIFT])
  expect(Object.keys(config.savedSettings!.presets!.currency.items)).toContain(OLD_GIFT)
  first.flushHistory()
  await settled()
  scopes.splice(0).forEach(s => { s.stop() })
  sent.version.value = '1.330.47'
  const writes = host.writes.length
  normalizeLootFilterWidget(config)
  const store = make(() => config)
  await store.listFiles()
  await store.load()
  await settled()
  return { config, store, wrote: () => host.writes.slice(writes).filter(w => w.name === OUTPUT).length }
}

describe('new shipped defaults reach the file by themselves: PoE 1', () => {
  cases('poe1')

  it('a Wombgift set while it was one row: not unsaved after the update, written once', async () => {
    const { config, store, wrote } = await savedWithOneGiftRow()
    expect(giftRows(config)).toHaveLength(4)
    expect(store.userDirty()).toBe(false)
    expect(store.dirty.value).toBe(false)
    expect(wrote()).toBe(1)
  })

  it('and Undo still walks all the way back, Redo all the way forward', async () => {
    const { config, store } = await savedWithOneGiftRow()
    const now = JSON.stringify(config.presets.currency.items)
    const seen: string[][] = []
    for (let i = 0; i < 3; i++) {
      store.undoStep()
      await settled()
      seen.push(Object.keys(config.presets.currency.items))
    }
    expect(seen.map(k => [k.length, k.includes('Divine Orb')])).toEqual([[5, true], [4, false], [0, false]])
    for (let i = 0; i < 3; i++) { store.redoStep(); await settled() }
    expect(Object.keys(config.presets.currency.items).sort()).toEqual(Object.keys(JSON.parse(now)).sort())
    expect(store.dirty.value).toBe(false)
  })

  it('and Discard takes back a change made since, nothing more', async () => {
    const { config, store } = await savedWithOneGiftRow()
    config.presets.currency.items = { ...config.presets.currency.items, 'Exalted Orb': { step: 1 } }
    await settled()
    expect(store.userDirty()).toBe(true)
    store.discardUnsaved()
    await settled()
    expect(giftRows(config)).toHaveLength(4)
    expect(config.presets.currency.items['Exalted Orb']).toBeUndefined()
    expect(store.dirty.value).toBe(false)
  })

  it('the stamp follows the base rank table and DEFAULTS_V', () => {
    const h = (s: string) => String(s.length) + s.slice(0, 40)
    const t = { x1: ['Ring'], x2: [], r1: ['Gold Ring'], r2: [], r3: [] }
    const a = defaultsStamp(t, h)
    expect(defaultsStamp({ ...t, r1: [], r2: ['Gold Ring'] }, h)).not.toBe(a)
    expect(defaultsStamp(t, h)).toBe(a)
    const id = (x: string) => x
    expect(defaultsStamp(t, id, '1.330.47')).not.toBe(defaultsStamp(t, id, '1.330.46'))
    expect(defaultsStamp(t, h, '')).toBe(a)
    expect(DEFAULTS_V).toBeGreaterThan(0)
  })
})

describe('new shipped defaults reach the file by themselves: PoE 2', () => {
  beforeAll(async () => { await setupPoe2Filter(); ownTables.value = poe2.own; lootGame.value = 'poe2'; activeGame.value = 'poe2' })
  afterAll(() => { lootGame.value = 'poe1'; activeGame.value = 'poe1'; ownTables.value = null })
  cases('poe2')
  bootsCases()
})
