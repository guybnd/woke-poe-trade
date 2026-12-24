// Whether a filter reload still waits, when main says it lost one of several
// asked for close together: only what the last one that went out brought counts.
import { describe, it, expect, vi, beforeAll, afterAll, beforeEach } from 'vitest'
import { reactive, ref, shallowRef } from 'vue'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { useLootFilter } from '@/web/woke/loot-filter/store'
import { initLootFilterWidget } from '@/web/woke/loot-filter/widget'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { ownTables } from '@/web/woke/loot-filter/own-lists'
import { activeGame } from '@/web/woke/game'
import { loadGameData } from '../helpers/game-data'
import { poe2, setupPoe2Filter, teardownPoe2Filter } from '../helpers/poe2/poe2-filter'
import { fakeHost } from '../helpers/filter-host'
import type { FakeHost } from '../helpers/filter-host'

const sent = vi.hoisted(() => ({ chat: [] as Array<{ text: string, id?: string }>, log: null as null | ((lines: unknown[]) => void), host: null as FakeHost | null, wokeEvent: null as null | ((e: { topic: string, data: unknown }) => void) }))

vi.mock('@/web/woke/shared/host', () => ({ hostRequest: (name: string, args: Record<string, unknown>) => sent.host!.request(name, args) }))
vi.mock('@/web/background/IPC', () => ({
  MainProcess: {
    sendEvent: (e: { payload: { text: string, id?: string } }) => { sent.chat.push(e.payload) },
    onEvent: (name: string, fn: (e: { topic: string, data: unknown }) => void) => {
      if (name === 'MAIN->CLIENT::woke-event') sent.wokeEvent = fn
      return { abort () {} }
    }
  },
  Host: {}
}))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: (fn: (lines: unknown[]) => void) => { sent.log = fn; return () => {} } }))
vi.mock('@/web/woke/loot-filter/build-input', () => ({ useBuildRuleInput: () => ref(null) }))
vi.mock('@/web/woke/loot-filter/prices', () => ({ useFilterPrices: () => ({ lookup: shallowRef(null), lootLookup: shallowRef(null), safety: shallowRef(null), net2: shallowRef(null), currentLeague: shallowRef('Test'), updatedAt: shallowRef(null), wantPrices () {} }) }))
vi.mock('@/web/woke/loot-filter/active-filter', () => ({ publishActiveFilter () {} }))
vi.mock('@/web/woke/loot-filter/sounds', () => ({ customSoundsIn: () => [], installPackSounds: async () => 0 }))
vi.mock('@/web/woke/ui', () => ({ toast: () => {} }))

let host: FakeHost
beforeEach(() => {
  host = fakeHost()
  sent.host = host
  sent.chat = []
  vi.spyOn(console, 'warn').mockImplementation(() => {})
})

async function opened () {
  const w = { wmId: 1, wmType: 'woke-loot-filter', wmTitle: '', wmWants: 'show', wmZorder: null, wmFlags: [] } as unknown as LootFilterWidget
  initLootFilterWidget(w)
  const config = reactive(Object.assign(w, { ownBase: true })) as LootFilterWidget
  config.neversink.level = 1
  const store = useLootFilter(() => config)
  await store.listFiles()
  await store.load()
  expect(store.error.value).toBeNull()
  return { store, config }
}

// Main says it dropped the nth filter command.
function lose (n: number) {
  sent.wokeEvent!({ topic: 'chat-dropped', data: { id: sent.chat[n].id, text: sent.chat[n].text } })
}

describe.each(['poe1', 'poe2'] as const)('two quick saves, each with its reload (%s)', (game) => {
  beforeAll(async () => {
    if (game === 'poe1') await loadGameData()
    else {
      await setupPoe2Filter()
      ownTables.value = poe2.own
    }
    lootGame.value = activeGame.value = game
  }, 60000)
  afterAll(() => {
    teardownPoe2Filter()
    activeGame.value = 'poe1'
    ownTables.value = null
  })

  async function twoSaves () {
    const { store, config } = await opened()
    sent.log!([{ ev: { kind: 'area', areaId: 'HideoutFelled', areaLevel: 1 } }])
    await store.setLevel(3)
    await store.setLevel(4)
    expect(sent.chat).toHaveLength(2)
    expect(store.pendingReload.value).toBe(false)
    return { store, config }
  }

  it('first lost, second sent: nothing is waiting', async () => {
    const { store } = await twoSaves()
    lose(0)
    expect(store.pendingReload.value).toBe(false)
    expect(sent.chat).toHaveLength(2)
  })

  it('first sent, second lost: still waiting, and nothing is sent by itself', async () => {
    const { store } = await twoSaves()
    lose(1)
    expect(store.pendingReload.value).toBe(true)
    expect(sent.chat).toHaveLength(2)
  })

  it.each([[0, 1], [1, 0]])('both lost: still waiting (%i first)', async (a, b) => {
    const { store } = await twoSaves()
    lose(a)
    lose(b)
    expect(store.pendingReload.value).toBe(true)
    expect(sent.chat).toHaveLength(2)
  })

  it('the same file reloaded twice and one lost: nothing is waiting, until the other is lost too', async () => {
    const { store } = await twoSaves()
    store.reloadInGame(true)
    lose(2)
    expect(store.pendingReload.value).toBe(false)
    lose(1)
    expect(store.pendingReload.value).toBe(true)
  })

  it('another filter went out in between: still waiting', async () => {
    const { store } = await twoSaves()
    store.useFilter('Other.filter')
    store.reloadInGame(true)
    lose(3)
    expect(store.pendingReload.value).toBe(true)
  })

  it('a reload from a while ago says nothing about now', async () => {
    const { store } = await twoSaves()
    const now = Date.now()
    const clock = vi.spyOn(Date, 'now').mockReturnValue(now + 60_000)
    try {
      store.reloadInGame(true)
      lose(2)
      expect(store.pendingReload.value).toBe(true)
    } finally { clock.mockRestore() }
  })

  it('saved once more, held back by itself, before the loss is heard of: still waiting', async () => {
    const { store } = await twoSaves()
    const before = host.writes.at(-1)!.text
    const shown = parseFilter(before).blocks.find(b => b.type === 'woke->rest' && b.tier && b.visibility === 'Show')!
    store.edit({ kind: 'visibility', type: 'woke->rest', tier: shown.tier!, visibility: 'Hide' })
    await store.save({ auto: true })
    expect(host.writes.at(-1)!.text).not.toBe(before)
    expect(sent.chat).toHaveLength(2)
    lose(0)
    expect(store.pendingReload.value).toBe(true)
  })

  it('a second filter asked for after a lost one still counts: waiting', async () => {
    const { store } = await twoSaves()
    store.useFilter('Other.filter')
    store.reloadInGame(true)
    store.useFilter('Other.filter')
    store.reloadInGame(true)
    lose(2)
    lose(5)
    expect(store.pendingReload.value).toBe(true)
  })

  it('an older save went out: the game is on this filter, only behind', async () => {
    host.gameFilter = { name: 'Other.filter', loaded: true }
    const { store } = await twoSaves()
    expect(store.gameFilter.value.name).toBe('Other.filter')
    store.reloadInGame(true)
    await store.setLevel(2)
    expect(store.wrongFilterInGame.value).toBe(false)
    lose(3)
    expect(store.pendingReload.value).toBe(true)
    expect(store.wrongFilterInGame.value).toBe(false)
  })

  it('another filter folder picked meanwhile: its filter is not marked', async () => {
    const { store, config } = await twoSaves()
    config.folder = 'C:\\another folder'
    lose(1)
    expect(store.pendingReload.value).toBe(false)
  })
})
