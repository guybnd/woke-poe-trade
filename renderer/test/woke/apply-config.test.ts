// Taking in a config in place: what a page holds of it stays the live one.
/* eslint-disable @typescript-eslint/no-explicit-any */
import { describe, it, expect, vi } from 'vitest'
import { computed, isReactive, nextTick, reactive, toRaw, watch } from 'vue'
import { applyConfig, configTaken, isTakingConfig } from '@/web/woke/shared/apply-config'
import { fillDefaults } from '@/web/woke/shared/fill-defaults'
import { initCraftWidget } from '@/web/woke/craft/widget'
import { initWatchersEyeWidget } from '@/web/woke/watchers-eye/widget'

type Cfg = { widgets: any[], [k: string]: any }
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))
const sample = (): Cfg => ({
  fontSize: 16,
  woke: { off: ['lab'], dock: { x: 10, dismissed: { trade: 5 } } },
  widgets: [
    { wmId: 1, wmType: 'menu', wmFlags: [], anchor: { pos: 'tl', x: 1, y: 2 } },
    { wmId: 2, wmType: 'loot', wmFlags: ['a'], rules: [{ id: 1, on: true }], presets: { look: { size: 40 } } }
  ],
  accountName: ''
})

describe('applyConfig', () => {
  it('keeps the objects: the config, a widget, an object inside one', () => {
    const live = reactive(sample())
    const held = { widgets: live.widgets, woke: live.woke, loot: live.widgets[1], look: live.widgets[1].presets.look }
    const next = sample()
    next.woke.dock.x = 99
    next.widgets[1].presets.look.size = 45
    applyConfig(live, copy(next))
    expect(live).toEqual(next)
    expect(live.widgets).toBe(held.widgets)
    expect(live.woke).toBe(held.woke)
    expect(live.widgets[1]).toBe(held.loot)
    held.look.size = 32
    held.loot.rules.push({ id: 2, on: false })
    expect(copy(live).widgets[1]).toMatchObject({ presets: { look: { size: 32 } }, rules: [{ id: 1 }, { id: 2 }] })
  })

  it('a window filled in since it was added stays filled when it comes back bare', () => {
    const live = reactive(sample())
    const next = sample()
    next.fontSize = 17
    next.widgets[1] = { wmId: 2, wmType: 'loot', wmTitle: '', wmWants: 'show', wmZorder: null, wmFlags: ['uninitialized'] }
    applyConfig(live, copy(next))
    expect(live.fontSize).toBe(17)
    expect(live.widgets[1]).toEqual({ ...sample().widgets[1], wmWants: 'show' })
  })

  it('a widget keeps its object through a reorder; new ones join, missing ones go', () => {
    const live = reactive(sample())
    const [menu, loot] = live.widgets
    const next = sample()
    next.widgets = [next.widgets[1], { wmId: 3, wmType: 'new', wmFlags: [] }, next.widgets[0]]
    applyConfig(live, copy(next))
    expect(live.widgets.map(w => w.wmId)).toEqual([2, 3, 1])
    expect(live.widgets[0]).toBe(loot)
    expect(live.widgets[2]).toBe(menu)
    expect(isReactive(live.widgets[1])).toBe(true)
    applyConfig(live, { ...copy(next), widgets: [copy(next.widgets[2])] })
    expect(live.widgets).toHaveLength(1)
    expect(live.widgets[0]).toBe(menu)
  })

  it("another tool on a removed one's id is not written into it", () => {
    const live = reactive(sample())
    const loot = live.widgets[1]
    const next = sample()
    next.widgets[1] = { wmId: 2, wmType: 'other', wmFlags: [] }
    applyConfig(live, copy(next))
    expect(live.widgets[1]).not.toBe(loot)
    expect(live).toEqual(next)
    expect(loot.wmType).toBe('loot')
  })

  it('an array is replaced only when it differs', () => {
    const live = reactive(sample())
    const { rules, wmFlags } = live.widgets[1]
    const next = sample()
    next.widgets[1].rules[0].on = false
    applyConfig(live, copy(next))
    expect(live.widgets[1].wmFlags).toBe(wmFlags)
    expect(live.widgets[1].rules).not.toBe(rules)
    // Kept by an undo from before: still what it was.
    expect(rules[0].on).toBe(true)
  })

  it('one object used in two places gets both values, not the last one twice', () => {
    const live = reactive(sample())
    const shared = { size: 1 }
    live.widgets[0].look = shared
    live.widgets[1].look = shared
    live.widgets[1].profiles = [{ look: shared }]
    const next = copy(live) as Cfg
    next.widgets[0].look.size = 2
    next.widgets[1].look.size = 3
    applyConfig(live, copy(next))
    expect(copy(live)).toEqual(next)
  })

  it('the text comes out the same, key order and dropped keys too', () => {
    const live = reactive(sample())
    live.woke.gone = undefined
    const { fontSize, ...rest } = sample()
    const next = { ...rest, leagueId: 'Standard', fontSize, woke: { dock: { dismissed: {}, x: 1 }, off: [] } } as Cfg
    applyConfig(live, copy(next))
    expect(JSON.stringify(live)).toBe(JSON.stringify(next))
    expect('gone' in live.woke).toBe(false)
  })

  it('runs watchers of what changed only, and configTaken always, after it is all in', async () => {
    const live = reactive(sample())
    const size = vi.fn()
    const anchor = vi.fn()
    const seen: Array<[number, boolean]> = []
    const during: boolean[] = []
    const stops = [
      watch(() => live.widgets[1].presets.look.size, size),
      watch(() => live.widgets[0].anchor, anchor, { deep: true }),
      watch(() => live.fontSize, () => { during.push(isTakingConfig()) }, { flush: 'sync' }),
      watch(configTaken, () => { seen.push([live.fontSize, isTakingConfig()]) }, { flush: 'sync' })
    ]
    const label = computed(() => `${live.fontSize}/${live.widgets[1].presets.look.size}`)
    expect(label.value).toBe('16/40')
    const next = sample()
    next.fontSize = 18
    next.widgets[1].presets.look.size = 41
    applyConfig(live, copy(next))
    expect(label.value).toBe('18/41')
    applyConfig(live, copy(next))
    await nextTick()
    expect(size).toHaveBeenCalledTimes(1)
    expect(anchor).not.toHaveBeenCalled()
    expect(during).toEqual([true])
    expect(seen).toEqual([[18, false], [18, false]])
    stops.forEach(stop => { stop() })
  })

  it('about 1 MB, unchanged or with one change, stays quick and keeps its lists', () => {
    const big = sample()
    big.widgets.push(...Array.from({ length: 40 }, (_, i) => ({
      wmId: 10 + i,
      wmType: 'w' + i,
      wmFlags: ['invisible-on-blur'],
      looks: Object.fromEntries(Array.from({ length: 60 }, (_, k) => [`tier-${k}`, { size: k, colour: '#ffcc00', on: true }])),
      steps: Array.from({ length: 270 }, (_, k) => ({ id: k, at: 1_760_000_000_000 + k, label: `Step number ${k}`, edits: { from: k, to: 'Hide' } }))
    })))
    const text = JSON.stringify(big)
    expect(text.length).toBeGreaterThan(1_000_000)
    const live = reactive(copy(big))
    const kept = live.widgets.map(w => toRaw(w.steps))
    const next = Array.from({ length: 20 }, (_, i) => { const n = JSON.parse(text) as Cfg; n.widgets[20].looks['tier-5'].size = i; return n })
    const times = next.map(n => { const t = performance.now(); applyConfig(live, n); return performance.now() - t }).sort((a, b) => a - b)
    expect(live.widgets.map(w => toRaw(w.steps)).every((s, i) => s === kept[i])).toBe(true)
    // Loose, for a busy machine: 14-23 ms measured, as long as the JSON copy updateConfig makes anyway.
    expect(times[10]).toBeLessThan(150)
  })
})

describe('fillDefaults', () => {
  it('fills what is missing; a fresh one gets its title and flags', () => {
    const w = { wmId: 7, wmType: 'woke-watchers-eye', wmTitle: '', wmWants: 'show', wmZorder: 5, wmFlags: ['uninitialized'], auras: ['Grace'], saved: null } as any
    fillDefaults(w, initWatchersEyeWidget)
    expect(w).toMatchObject({ wmId: 7, wmTitle: "Watcher's Eye finder", wmWants: 'show', wmZorder: 5, wmFlags: ['invisible-on-blur'], auras: ['Grace'], saved: [], picks: [] })
  })
  it('Craft: a cleared key stays cleared, a missing one gets the default', () => {
    const { hotkey, ...rest } = initCraftWidget(1)
    expect(hotkey).not.toBeNull()
    const cleared = { ...rest, hotkey: null } as any
    fillDefaults(cleared, initCraftWidget, { nullIsSet: true })
    expect(cleared.hotkey).toBeNull()
    const missing = { ...rest } as any
    fillDefaults(missing, initCraftWidget, { nullIsSet: true })
    expect(missing.hotkey).toBe(hotkey)
  })
})
