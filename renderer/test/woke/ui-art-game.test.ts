// The game look's art: each game starts on its own game's windows and keeps its
// own pick (PoE 2 opens in PoE 2's look, PoE 1 stays on PoE 1's).
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'

const store = new Map<string, string>()
;(globalThis as Record<string, unknown>).localStorage = {
  getItem: (k: string) => store.get(k) ?? null,
  setItem: (k: string, v: string) => { store.set(k, v) },
  removeItem: (k: string) => { store.delete(k) }
}

async function fresh () {
  vi.resetModules()
  return await import('@/web/woke/ui/ui-art')
}

describe('ui art per game', () => {
  beforeEach(() => store.clear())

  it('PoE 1 starts on PoE 1 art, PoE 2 on PoE 2 art', async () => {
    const { uiArt, artGame } = await fresh()
    expect(uiArt.value).toBe('poe1')
    artGame.value = 'poe2'
    expect(uiArt.value).toBe('poe2')
  })

  it('a pick in one game leaves the other alone', async () => {
    const { uiArt, artGame } = await fresh()
    artGame.value = 'poe2'
    uiArt.value = 'simple'
    await nextTick()
    expect(store.get('woke.uiArt.poe2')).toBe('simple')
    artGame.value = 'poe1'
    expect(uiArt.value).toBe('poe1')
    expect(store.has('woke.uiArt')).toBe(false)
  })

  it('PoE 2 keeps an older non-default pick, but not the old PoE 1 default', async () => {
    store.set('woke.uiArt', 'simple')
    let m = await fresh()
    m.artGame.value = 'poe2'
    expect(m.uiArt.value).toBe('simple')
    store.clear()
    store.set('woke.uiArt', 'poe1')
    m = await fresh()
    m.artGame.value = 'poe2'
    expect(m.uiArt.value).toBe('poe2')
    m.artGame.value = 'poe1'
    expect(m.uiArt.value).toBe('poe1')
  })

  it('a later PoE 1 pick does not leak into PoE 2', async () => {
    let m = await fresh()
    m.uiArt.value = 'simple'
    await nextTick()
    expect(store.get('woke.uiArt')).toBe('simple')
    m = await fresh()
    m.artGame.value = 'poe2'
    expect(m.uiArt.value).toBe('poe2')
  })
})
