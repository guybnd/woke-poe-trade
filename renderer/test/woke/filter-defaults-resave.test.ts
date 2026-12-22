// An update that ships new defaults (base ranks, tuning: defaults-stamp.ts)
// writes the filter again by itself, keeping what you set (Guy 2026-12-17:
// "update all that stuff EXCEPT stuff the user set manually"). A saved
// stamp other than today's stands for a file written by an older version.
// Same harness as filter-price-flows-poe2.test.ts, in both games.
import { describe, it, expect, vi, beforeAll, afterAll, beforeEach, afterEach } from 'vitest'
import { effectScope, nextTick, reactive, ref, shallowRef } from 'vue'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { useLootFilter } from '@/web/woke/loot-filter/store'
import { initLootFilterWidget } from '@/web/woke/loot-filter/widget'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import type { PriceLookup } from '@/web/woke/loot-filter/economy'
import type { NetList } from '@/web/woke/loot-filter/safety'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { activeGame } from '@/web/woke/game'
import { ownTables } from '@/web/woke/loot-filter/own-lists'
import { DEFAULTS_V, defaultsStamp } from '@/web/woke/loot-filter/defaults-stamp'
import { loadGameData } from '../helpers/game-data'
import { fakeHost } from '../helpers/filter-host'
import type { FakeHost } from '../helpers/filter-host'
import { poe2, setupPoe2Filter } from '../helpers/poe2/poe2-filter'

const sent = vi.hoisted(() => ({ chat: [] as string[], host: null as FakeHost | null, toasts: [] as string[], version: { value: '1.330.46' } }))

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
const SOURCE = [
  'Show # $type->divination $tier->t1',
  '\tClass == "Divination Cards"',
  '\tBaseType == "House of Mirrors" "The Doctor"',
  '\tSetFontSize 45',
  ''
].join('\n')

let host: FakeHost
beforeAll(loadGameData)
beforeEach(() => {
  host = fakeHost()
  sent.host = host
  sent.chat = []
  sent.toasts = []
  sent.version.value = '1.330.46'
  P.lookup.value = (_, base) => ({ 'House of Mirrors': 1000, 'The Doctor': 900 } as Record<string, number>)[base] != null ? { chaos: 900, thin: false } : null
  P.updatedAt.value = Date.now()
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
  host.files.set('NeverSink.filter', SOURCE)
  const config = widget({ sourceName: 'NeverSink.filter' })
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

function cases () {
  it('writes the file again by itself when the shipped defaults changed', async () => {
    const { config, wrote } = await savedThenReopened('older-version')
    expect(wrote.length).toBe(1)
    expect(config.savedDefaultsSig).not.toBe('older-version')
  })

  it('an app update writes the file once by itself, then leaves it', async () => {
    host.files.set('NeverSink.filter', SOURCE)
    const config = widget({ sourceName: 'NeverSink.filter' })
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
    host.files.set('NeverSink.filter', SOURCE)
    const config = widget({ sourceName: 'NeverSink.filter' })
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
    host.files.set('NeverSink.filter', SOURCE)
    const config = widget({ sourceName: 'NeverSink.filter' })
    const first = make(() => config)
    await first.listFiles()
    await first.load()
    await first.save()
    await settled()
    // Restarted after an update, with cluster prices that moved meanwhile.
    config.savedDefaultsSig = 'older-version'
    config.savedClusterSig = 'older-cluster-prices'
    const store = make(() => config)
    await store.listFiles()
    await store.load()
    await settled()
    expect(store.netWaitsForReload.value).toBe(true)
    expect([...store.autoWhy.value].sort()).toEqual(['cluster', 'update'])
  })

  it('the update note\'s Save + reload writes your changes and the update together', async () => {
    host.files.set('NeverSink.filter', SOURCE)
    const config = widget({ sourceName: 'NeverSink.filter' })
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
    host.files.set('NeverSink.filter', SOURCE)
    const config = widget({ sourceName: 'NeverSink.filter' })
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
    host.files.set('NeverSink.filter', SOURCE)
    const config = widget({ sourceName: 'NeverSink.filter' })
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
    host.files.set('NeverSink.filter', SOURCE)
    const config = widget({ sourceName: 'NeverSink.filter' })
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
    // The dock says so (Guy's pick N1) until the change goes.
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

describe('new shipped defaults reach the file by themselves: PoE 1', () => {
  cases()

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
  cases()
})
