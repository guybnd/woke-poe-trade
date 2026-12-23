// A save in Settings replaces the whole config. The Watcher's Eye finder and
// the Scrying window kept the one they opened with, so everything picked after
// that was lost: they start again on the new one.
import { afterEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, nextTick, reactive, shallowReactive } from 'vue'
import type { Component } from 'vue'
import { mountMini } from '../helpers/mini-dom'
import WidgetScrying from '@/web/woke/scrying/WidgetScrying.vue'
import WidgetWatchersEye from '@/web/woke/watchers-eye/WidgetWatchersEye.vue'

const seen = vi.hoisted(() => ({ writes: [] as Array<(v: string) => void> }))
// Holds its config the way the real windows do: read once, when it starts.
const holder = vi.hoisted(() => (field: string) => ({
  props: ['config'],
  setup (props: { config: Record<string, unknown> }) {
    const config = props.config
    seen.writes.push(v => { config[field] = v })
    return () => null
  }
}))
vi.mock('@/web/overlay/Widget.vue', () => ({ __esModule: true, default: { setup: (_p: unknown, { slots }: { slots: { default: () => unknown } }) => () => slots.default() } }))
vi.mock('@/web/woke/scrying/ScryingWindow.vue', () => ({ __esModule: true, default: holder('selected') }))
vi.mock('@/web/woke/watchers-eye/WatchersEyeWindow.vue', () => ({ __esModule: true, default: holder('focus') }))
vi.mock('@/web/woke/shared/saved-open', () => ({ onSavedOpen: () => {} }))

let stop = () => {}
afterEach(() => { stop(); stop = () => {}; seen.writes = [] })

describe.each([
  { name: 'Scrying', field: 'selected', type: 'woke-scrying', Tool: WidgetScrying as Component },
  { name: "Watcher's Eye finder", field: 'focus', type: 'woke-watchers-eye', Tool: WidgetWatchersEye as Component }
])('$name after a save in Settings', ({ field, type, Tool }) => {
  const saved = () => reactive<Record<string, unknown>>({ wmId: 7, wmType: type, wmTitle: '', wmWants: 'show', wmZorder: 1, wmFlags: [] })

  it('writes what is picked to the settings in use now', async () => {
    const at = shallowReactive({ config: saved() })
    const { app } = mountMini(defineComponent({ render: () => h(Tool, { config: at.config }) }), {})
    stop = () => app.unmount()
    await vi.waitFor(() => { expect(seen.writes).toHaveLength(1) })

    const before = at.config
    at.config = saved()
    await nextTick()
    seen.writes.at(-1)!('picked')
    expect(at.config[field]).toBe('picked')
    expect(before[field]).not.toBe('picked')
  })

  it('closed, it waits: it starts once, on the new settings, when opened again', async () => {
    const at = shallowReactive({ config: saved() })
    const { app } = mountMini(defineComponent({ render: () => h(Tool, { config: at.config }) }), {})
    stop = () => app.unmount()
    await vi.waitFor(() => { expect(seen.writes).toHaveLength(1) })
    at.config.wmWants = 'hide'
    await nextTick()
    at.config = Object.assign(saved(), { wmWants: 'hide' })
    await nextTick()
    at.config = Object.assign(saved(), { wmWants: 'hide' })
    await nextTick()
    expect(seen.writes).toHaveLength(1)
    at.config.wmWants = 'show'
    await nextTick()
    expect(seen.writes).toHaveLength(2)
    seen.writes.at(-1)!('picked')
    expect(at.config[field]).toBe('picked')
  })

  it('stays as it is while its own settings change', async () => {
    const at = shallowReactive({ config: saved() })
    const { app } = mountMini(defineComponent({ render: () => h(Tool, { config: at.config }) }), {})
    stop = () => app.unmount()
    await vi.waitFor(() => { expect(seen.writes).toHaveLength(1) })
    at.config[field] = 'mine'
    await nextTick()
    expect(seen.writes).toHaveLength(1)
  })
})
