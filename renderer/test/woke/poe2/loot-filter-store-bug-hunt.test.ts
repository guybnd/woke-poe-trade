// The PoE 2 loot filter store against a fake host: a share code's Undo with a
// full History, and the Custom sounds style's sound files on save.
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { reactive } from 'vue'
import { useLoot2 } from '@/web/woke/loot-filter/poe2/store'
import { defaultPoe2Loot, editsSig } from '@/web/woke/loot-filter/poe2/edits'
import { HISTORY2_SIZE } from '@/web/woke/loot-filter/poe2/history2'
import type { Poe2LootState } from '@/web/woke/loot-filter/poe2/edits'

const FILTER = [
  'Show # $type->currency $tier->t1',
  '\tBaseType == "Divine Orb"',
  '\tCustomAlertSound "6veryvaluable.mp3"',
  '',
  'Show # $type->currency $tier->t2',
  '\tBaseType == "Chaos Orb"',
  ''
].join('\n')

const sent = vi.hoisted(() => ({ calls: [] as Array<{ name: string, args: unknown }>, history: null as unknown, sounds: [] as Array<{ ids: string[], dir: string }> }))

vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async (name: string, args: unknown) => {
    sent.calls.push({ name, args })
    switch (name) {
      case 'ns2-download': return { version: 'v1' }
      case 'ns2-latest': return { version: 'v1' }
      case 'ns2-read': return { text: FILTER }
      case 'filter-write': return { path: 'x', created: false }
      case 'doc-get-strict': return sent.history
      default: return null
    }
  }
}))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: {} }))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: () => () => {} }))
vi.mock('@/web/woke/ui/layer', () => ({ toast () {} }))
vi.mock('@/web/woke/loot-filter/sounds', async (orig) => ({
  ...(await orig<typeof import('@/web/woke/loot-filter/sounds')>()),
  installPackSounds: async (ids: string[], dir: string) => { sent.sounds.push({ ids: [...ids], dir }); return 0 }
}))

const tick = () => new Promise(resolve => setTimeout(resolve, 0))

beforeEach(() => {
  sent.calls = []
  sent.sounds = []
  sent.history = null
  vi.spyOn(console, 'warn').mockImplementation(() => {})
})

describe('PoE 2 share code Undo', () => {
  it('puts your edits back with a full History', async () => {
    // 50 steps already: the import's step pushes the oldest out, so History's
    // position stays at 50.
    const steps = Array.from({ length: HISTORY2_SIZE }, (_, i) => ({
      ts: i,
      key: `t${i}`,
      before: { vis: {}, moves: [], rules: [] },
      after: { vis: i % 2 ? {} : { 'currency|t2': 'Hide' }, moves: [], rules: [] }
    }))
    steps[HISTORY2_SIZE - 1].after = { vis: { 'currency|t2': 'Hide' }, moves: [], rules: [] }
    sent.history = { steps, at: HISTORY2_SIZE }
    const state = reactive(defaultPoe2Loot()) as Poe2LootState
    state.vis = { 'currency|t2': 'Hide' }
    const store = useLoot2(() => state)
    await tick()
    const mine = editsSig(state)
    const undo = store.importShared({ vis: { 'currency|t1': 'Hide' } }, new Set(['vis']))
    await tick()
    expect(store.history.value.at).toBe(HISTORY2_SIZE)
    undo()
    await tick()
    expect(editsSig(state)).toBe(mine)
  })

  it('leaves later changes of yours alone', async () => {
    const state = reactive(defaultPoe2Loot()) as Poe2LootState
    const store = useLoot2(() => state)
    await tick()
    const undo = store.importShared({ vis: { 'currency|t1': 'Hide' } }, new Set(['vis']))
    await tick()
    state.vis = { ...state.vis, 'currency|t2': 'Hide' }
    await tick()
    undo()
    await tick()
    expect(state.vis).toEqual({ 'currency|t1': 'Hide', 'currency|t2': 'Hide' })
  })
})

describe('PoE 2 Custom sounds', () => {
  it("copies NeverSink's sounds into the game's folder on save and on the offline copy", async () => {
    const state = reactive(defaultPoe2Loot()) as Poe2LootState
    state.ns.style = 'CUSTOMSOUNDS'
    const store = useLoot2(() => state)
    await store.load()
    await store.save()
    await store.exportNoApp()
    expect(sent.sounds).toEqual([{ ids: ['6veryvaluable.mp3'], dir: '' }, { ids: ['6veryvaluable.mp3'], dir: '' }])
    expect(sent.calls.filter(c => c.name === 'filter-write')).toHaveLength(2)
  })
})
