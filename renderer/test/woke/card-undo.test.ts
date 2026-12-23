import { describe, it, expect } from 'vitest'
import { effectScope, nextTick, ref } from 'vue'
import { useCardUndo } from '@/web/woke/loot-filter/card-undo'
import type { LootFilterStore } from '@/web/woke/loot-filter/store'
import { defaultPresets } from '@/web/woke/loot-filter/presets'
import type { Settings, Timeline } from '@/web/woke/loot-filter/timeline'
import { observe } from '@/web/woke/loot-filter/timeline'
import { newRule } from '@/web/woke/loot-filter/rules'

const mine = newRule(1, 1)

// A store with just what the card's Undo uses: settings that change, and the
// editor's list of steps observing them as the real store does.
function fakeStore (items: Record<string, object> = {}) {
  const presets = defaultPresets()
  presets.currency.items = items as typeof presets.currency.items
  let cur: Settings = { edits: [], rules: [], presets }
  const copy = (s: Settings): Settings => JSON.parse(JSON.stringify(s))
  // Yesterday's step is already on the list.
  const timeline = ref<Timeline>({ steps: [{ ts: 1, label: 'New rule: My rule 1', before: { rules: [] }, after: { rules: [mine] } }], at: 1 })
  cur.rules = [mine]
  let settled = copy(cur)
  const settle = () => { timeline.value = observe(timeline.value, settled, cur, 'step'); settled = copy(cur) }
  let pending = false
  // Every change, settled or still gathered, as the real store counts them.
  const settingsRev = ref(0)
  const store = {
    timeline,
    settingsRev,
    settleSteps: () => { if (pending) { pending = false; settle() } },
    settingsNow: () => copy(cur),
    restoreSettings: (s: Settings) => { cur = copy(s); settingsRev.value++; settle() },
    describeChange: () => 'a change'
  } as unknown as LootFilterStore
  const set = (name: string, e?: object, wait = false) => {
    const next = copy(cur)
    const rest = Object.fromEntries(Object.entries(next.presets.currency.items).filter(([n]) => n !== name))
    if (e) rest[name] = e as never
    next.presets.currency.items = rest
    cur = next
    settingsRev.value++
    if (wait) pending = true
    else settle()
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
    expect(f.now().rules).toEqual([mine])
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
    expect(f.now().rules).toEqual([mine])
    expect(f.now().presets.currency.items.A).toEqual({ step: 0 })
    scope.stop()
  })

  it('a key pressed before the change settles takes back that change, not the one before', () => {
    const f = fakeStore()
    const scope = effectScope()
    const u = scope.run(() => useCardUndo(f.store, () => 'x'))!
    f.set('X', { step: 0 })
    f.set('X', { supply: 1 }, true)
    u.undo()
    expect(f.now().presets.currency.items.X).toEqual({ step: 0 })
    u.redo()
    expect(f.now().presets.currency.items.X).toEqual({ supply: 1 })
    u.undo()
    u.undo()
    expect(f.now().presets.currency.items.X).toBeUndefined()
    expect(u.canUndo.value).toBe(false)
    scope.stop()
  })

  // CI on a slow runner (2026-12-02): a bias reset and a typed price within
  // the editor's half second of gathering made one step, so the reset never
  // cancelled the bias and the card read "Unsaved · 3 changes" for one.
  it('a change put back just before the next one still cancels out', async () => {
    const f = fakeStore()
    const scope = effectScope()
    const u = scope.run(() => useCardUndo(f.store, () => 'chaos'))!
    f.set('Chaos Orb', { mult: 3 })
    await nextTick()
    expect(u.steps.value).toHaveLength(1)
    // The reset, still being gathered when the next change comes.
    f.set('Chaos Orb', undefined, true)
    await nextTick()
    f.set('Chaos Orb', { price: 500 }, true)
    f.store.settleSteps()
    await nextTick()
    expect(u.steps.value).toHaveLength(1)
    f.set('Chaos Orb', undefined, true)
    await nextTick()
    f.set('Chaos Orb', { step: 0 }, true)
    f.store.settleSteps()
    await nextTick()
    expect(u.steps.value).toHaveLength(1)
    // Undo takes back just the Always hide, to how it was before the card.
    u.undo()
    expect(f.now().presets.currency.items['Chaos Orb']).toBeUndefined()
    expect(u.canUndo.value).toBe(false)
    expect(f.now().rules).toEqual([mine])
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
