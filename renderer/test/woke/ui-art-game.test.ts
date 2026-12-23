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

  it('a pick in one game leaves the other alone, in both directions', async () => {
    let m = await fresh()
    m.artGame.value = 'poe2'
    m.uiArt.value = 'poe1'
    await nextTick()
    expect(store.get('woke.uiArt.poe2')).toBe('poe1')
    m.artGame.value = 'poe1'
    expect(m.uiArt.value).toBe('poe1')
    expect(store.has('woke.uiArt')).toBe(false)

    store.clear()
    m = await fresh()
    m.uiArt.value = 'poe2'
    await nextTick()
    expect(store.get('woke.uiArt')).toBe('poe2')
    m.uiArt.value = 'poe1'
    await nextTick()
    m = await fresh()
    m.artGame.value = 'poe2'
    expect(m.uiArt.value).toBe('poe2')
  })

  // What each game shows after an update from saved settings of 1.330.46.
  async function afterUpdate (saved: Record<string, string>) {
    store.clear()
    for (const [k, v] of Object.entries(saved)) store.set(k, v)
    const { uiArt, artGame } = await fresh()
    const poe1 = uiArt.value
    artGame.value = 'poe2'
    return [poe1, uiArt.value]
  }

  it('an update keeps the PoE 1 and PoE 2 looks as they were', async () => {
    // Never picked: 1.330.46 saved PoE 2's art on its first start.
    expect(await afterUpdate({ 'woke.uiArt.poe2': 'poe2' })).toEqual(['poe1', 'poe2'])
    expect(await afterUpdate({ 'woke.theme': 'hybrid', 'woke.uiArt': 'poe1', 'woke.uiArt.poe2': 'poe2' })).toEqual(['poe1', 'poe2'])
    // Each game on the other's art, by hand.
    expect(await afterUpdate({ 'woke.theme': 'hybrid', 'woke.uiArt': 'poe2', 'woke.uiArt.poe2': 'poe1' })).toEqual(['poe2', 'poe1'])
  })

  it("Hybrid (the game look without art) becomes each game's own look, only where it was picked", async () => {
    expect(await afterUpdate({ 'woke.theme': 'hybrid', 'woke.uiArt': 'simple', 'woke.uiArt.poe2': 'simple' })).toEqual(['poe1', 'poe2'])
    expect(await afterUpdate({ 'woke.uiArt': 'poe2', 'woke.uiArt.poe2': 'simple' })).toEqual(['poe2', 'poe2'])
    expect([...store.keys()]).toEqual(['woke.uiArt'])
  })

  it.each(['native', 'modern', 'classic'])("%s becomes each game's own look, whatever art was picked before it", async (theme) => {
    expect(await afterUpdate({ 'woke.theme': theme, 'woke.uiArt': 'poe2', 'woke.uiArt.poe2': 'poe1' })).toEqual(['poe1', 'poe2'])
    expect(await afterUpdate({ 'woke.theme': theme, 'woke.uiArt': 'simple', 'woke.uiArt.poe2': 'simple' })).toEqual(['poe1', 'poe2'])
    // Nothing of the old pick stays behind to undo a new one.
    expect(store.size).toBe(0)
  })
})
