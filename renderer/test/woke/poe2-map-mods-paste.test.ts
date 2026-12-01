// The Map mods paste hotkey types the search of the game being played. One
// shared text pasted PoE 1's map regex into PoE 2's stash (and back) after a
// game switch, until the window was opened in the new game.
import { describe, it, expect, vi } from 'vitest'
import { mapModsPasteText, normalizeMapModsWidget } from '@/web/woke/map-mods/widget'
import type { MapModsWidget } from '@/web/woke/map-mods/widget'
import { defaultPoe2State } from '@/web/woke/map-mods/poe2/state'

const game = vi.hoisted(() => ({ poe2: false }))
vi.mock('@/assets/data', async (orig) => ({ ...await orig<object>(), isPoe2Data: () => game.poe2 }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [] }), pushHostConfig: () => {} }))

const { wokeShortcutsFor } = await import('@/web/woke/shortcuts')

function widget (): MapModsWidget {
  const poe2 = defaultPoe2State()
  poe2.regexText = { waystone: '"rare m"|"ck 1"', tablet: '"irit"' }
  return { wmId: 1, wmType: 'woke-map-mods', regexHotkey: 'Ctrl + F2', hotkey: null, regexText: '"ef"|"ele"', poe2 } as unknown as MapModsWidget
}

function pasted (w: MapModsWidget, poe2: boolean): string | undefined {
  game.poe2 = poe2
  const a = wokeShortcutsFor(w, { widgets: [w] }).find(x => x.action.type === 'stash-search')
  return a?.action.type === 'stash-search' ? a.action.text : undefined
}

describe('Map mods paste hotkey per game', () => {
  it("pastes PoE 1's map regex in PoE 1 and PoE 2's open kind in PoE 2", () => {
    const w = widget()
    expect(pasted(w, false)).toBe('"ef"|"ele"')
    expect(pasted(w, true)).toBe('"rare m"|"ck 1"')
    w.poe2!.kind = 'tablet'
    expect(pasted(w, true)).toBe('"irit"')
    expect(pasted(w, false)).toBe('"ef"|"ele"')
  })

  it('registers no paste in PoE 2 before a PoE 2 search exists', () => {
    const w = widget()
    w.poe2 = undefined
    expect(mapModsPasteText(w, true)).toBe('')
    expect(pasted(w, true)).toBeUndefined()
    expect(pasted(w, false)).toBe('"ef"|"ele"')
  })

  it("clears a PoE 2 search left in PoE 1's text by older builds", () => {
    const w = widget()
    w.regexText = '"irit"'
    normalizeMapModsWidget(w)
    expect(w.regexText).toBe('')
    const kept = widget()
    normalizeMapModsWidget(kept)
    expect(kept.regexText).toBe('"ef"|"ele"')
  })
})
