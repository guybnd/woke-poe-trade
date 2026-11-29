import { describe, it, expect } from 'vitest'
import { effectScope, nextTick, ref } from 'vue'
import { useCardUndo } from '@/web/woke/loot-filter/card-undo'
import type { LootFilterStore } from '@/web/woke/loot-filter/store'
import { defaultPresets } from '@/web/woke/loot-filter/presets'
import type { Settings, Timeline } from '@/web/woke/loot-filter/timeline'
import { observe } from '@/web/woke/loot-filter/timeline'

// A store with just what the card's Undo uses: settings that change, and the
// editor's list of steps observing them as the real store does.
function fakeStore (items: Record<string, object> = {}) {
  const presets = defaultPresets()
  presets.currency.items = items as typeof presets.currency.items
  let cur: Settings = { edits: [], rules: [], presets, moves: [], locks: [] }
  const copy = (s: Settings): Settings => JSON.parse(JSON.stringify(s))
  // Yesterday's step is already on the list.
  const timeline = ref<Timeline>({ steps: [{ ts: 1, label: 'Changed rare weights', before: { locks: [] }, after: { locks: ['x'] } }], at: 1 })
  cur.locks = ['x']
  let settled = copy(cur)
  const settle = () => { timeline.value = observe(timeline.value, settled, cur, 'step'); settled = copy(cur) }
  const store = {
    timeline,
    settleSteps: () => {},
    settingsNow: () => copy(cur),
    restoreSettings: (s: Settings) => { cur = copy(s); settle() },
    describeChange: () => 'a change'
  } as unknown as LootFilterStore
  const set = (name: string, e?: object) => {
    const next = copy(cur)
    const rest = Object.fromEntries(Object.entries(next.presets.currency.items).filter(([n]) => n !== name))
    if (e) rest[name] = e as never
    next.presets.currency.items = rest
    cur = next
    settle()
  }
  return { store, set, timeline, now: () => cur }
}

describe('Alt+F card Undo', () => {
  it('switching Show it away and back leaves nothing to undo', async () => {
    const f = fakeStore()
    const scope = effectScope()
    const u = scope.run(() => useCardUndo(f.store, () => 'omen'))!
    f.set('Omen', { supply: 1 })
    await nextTick()
    expect(u.canUndo.value).toBe(true)
    f.set('Omen')
    await nextTick()
    expect(u.canUndo.value).toBe(false)
    // Yesterday's step is still in effect.
    expect(f.timeline.value.at).toBe(1)
    u.undo()
    expect(f.now().locks).toEqual(['x'])
    scope.stop()
  })

  it('takes back a card change that itself undid an older step, and redoes it', async () => {
    const f = fakeStore({ A: { step: 0 }, B: { supply: 1 } })
    const scope = effectScope()
    const u = scope.run(() => useCardUndo(f.store, () => 'b'))!
    f.set('B')
    await nextTick()
    expect(u.canUndo.value).toBe(true)
    u.undo()
    expect(f.now().presets.currency.items.B).toEqual({ supply: 1 })
    expect(u.canUndo.value).toBe(false)
    expect(u.canRedo.value).toBe(true)
    u.redo()
    expect(f.now().presets.currency.items.B).toBeUndefined()
    // Never past what the card changed.
    u.undo()
    u.undo()
    expect(f.now().locks).toEqual(['x'])
    expect(f.now().presets.currency.items.A).toEqual({ step: 0 })
    scope.stop()
  })

  it('starts over for another item', async () => {
    const f = fakeStore()
    const item = ref('a')
    const scope = effectScope()
    const u = scope.run(() => useCardUndo(f.store, () => item.value))!
    f.set('A', { step: 0 })
    await nextTick()
    item.value = 'b'
    await nextTick()
    expect(u.canUndo.value).toBe(false)
    scope.stop()
  })
})
