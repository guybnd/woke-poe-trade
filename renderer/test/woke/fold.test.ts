// Folds stay as left: one shared state per key, saved in storage.
import { beforeAll, describe, expect, it } from 'vitest'
import { createSSRApp, effectScope, getCurrentInstance, nextTick } from 'vue'
import { renderToString } from 'vue/server-renderer'

const store = new Map<string, string>()
beforeAll(() => {
  (globalThis as Record<string, unknown>).localStorage = {
    getItem: (k: string) => store.get(k) ?? null,
    setItem: (k: string, v: string) => { store.set(k, v) }
  }
})

describe('useFold', () => {
  it('starts as asked, is one state per key, and saves a change', async () => {
    const { useFold } = await import('@/web/woke/ui/fold')
    const a = useFold('t.one')
    expect(a.value).toBe(false)
    expect(useFold('t.one')).toBe(a)
    a.value = true
    await nextTick()
    expect(store.get('woke.fold.t.one')).toBe('1')
  })

  it('reads a saved state over the default', async () => {
    store.set('woke.fold.t.saved', '0')
    const { useFold } = await import('@/web/woke/ui/fold')
    expect(useFold('t.saved', true).value).toBe(false)
  })

  it('keeps which one of several is open', async () => {
    const { useOneOpen } = await import('@/web/woke/ui/fold')
    const o = useOneOpen<'a' | 'b'>('t.acc')
    expect(o.value).toBeNull()
    o.value = 'b'
    await nextTick()
    expect(store.get('woke.fold.one.t.acc')).toBe('b')
    o.value = null
    await nextTick()
    expect(store.get('woke.fold.one.t.acc')).toBe('')
  })

  it('keeps saving after the first component to ask is gone', async () => {
    const { useFold } = await import('@/web/woke/ui/fold')
    const first = effectScope()
    const a = first.run(() => useFold('t.scope'))!
    first.stop()
    a.value = true
    await nextTick()
    expect(store.get('woke.fold.t.scope')).toBe('1')
  })

  // Vue's watch keeps the component it was made in, with all it drew: 440 nodes of the
  // price check's first item stayed for good. An effect made in one holds nothing of it.
  it('holds on to nothing of the component that asked first', async () => {
    const { useFold } = await import('@/web/woke/ui/fold')
    let gone: unknown
    let made: { value: boolean } | undefined
    await renderToString(createSSRApp({ setup () { gone = getCurrentInstance(); made = useFold('t.held'); return () => null } }))
    expect(gone).toBeTruthy()
    // Saved at once, by the effect itself: a watch would go through that component's queue.
    made!.value = true
    expect(store.get('woke.fold.t.held')).toBe('1')
  })
})
