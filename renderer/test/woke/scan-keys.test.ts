// Alt + C is the crafter, Alt + V the screen scans (Guy, 2026-12-17): fresh
// installs get them, keys you set stay.
import { describe, it, expect } from 'vitest'
import { initCraftWidget, moveCraftKey } from '@/web/woke/craft/widget'
import { addEssenceScanWidget } from '@/web/woke/essence-scan/widget'
import { addRuneshapeScanWidget } from '@/web/woke/runeshape/widget'
import { SCAN_KEY, keysTakenOutsideScans } from '@/web/woke/shared/scan-key'

describe('the crafter on Alt + C', () => {
  it('is Alt + C on a fresh install', () => {
    expect(initCraftWidget(1).hotkey).toBe('Alt + C')
  })

  it('moves off the old Alt + V once, taking Alt + C from Craft of Exile', () => {
    const craft = { ...initCraftWidget(1), hotkey: 'Alt + V' }
    const itemCheck = { craftOfExileKey: 'Alt + C' as string | null }
    moveCraftKey(craft, itemCheck, ['Alt + C'])
    expect(craft.hotkey).toBe('Alt + C')
    expect(itemCheck.craftOfExileKey).toBeNull()
    // Once only: setting it back to Alt + V later stays.
    craft.hotkey = 'Alt + V'
    moveCraftKey(craft, itemCheck, [])
    expect(craft.hotkey).toBe('Alt + V')
  })

  it('stays on Alt + V when another tool already uses Alt + C', () => {
    const craft = { ...initCraftWidget(1), hotkey: 'Alt + V' }
    moveCraftKey(craft, { craftOfExileKey: null }, ['Alt + C'])
    expect(craft.hotkey).toBe('Alt + V')
  })

  it('a Craft just added to an old profile: takes Alt + C from Craft of Exile, never from another tool', () => {
    const craft = initCraftWidget(1)
    const itemCheck = { craftOfExileKey: 'Alt + C' as string | null }
    moveCraftKey(craft, itemCheck, ['Alt + C'])
    expect([craft.hotkey, itemCheck.craftOfExileKey]).toEqual(['Alt + C', null])
    // Craft of Exile and another tool both on Alt + C: neither loses it.
    const both = initCraftWidget(3)
    const coe = { craftOfExileKey: 'Alt + C' as string | null }
    moveCraftKey(both, coe, ['Alt + C', 'Alt + C'])
    expect([both.hotkey, coe.craftOfExileKey]).toEqual([null, 'Alt + C'])
    const other = initCraftWidget(2)
    moveCraftKey(other, { craftOfExileKey: null }, ['Alt + C'])
    expect(other.hotkey).toBeNull()
  })

  it('leaves a key you chose', () => {
    const craft = { ...initCraftWidget(1), hotkey: 'Ctrl + K' }
    moveCraftKey(craft, { craftOfExileKey: null }, [])
    expect(craft.hotkey).toBe('Ctrl + K')
  })
})

describe('the scans on Alt + V', () => {
  it('Expedition Solver: Alt + Q reads once, the mode has no key; Essence scan Alt + V', () => {
    const config = { widgets: [{ wmId: 1, wmType: 'woke-craft', hotkey: 'Alt + C' }] as object[] }
    addEssenceScanWidget(config, 'Ctrl + D')
    addRuneshapeScanWidget(config, 'Ctrl + D')
    const keys = (config.widgets as Array<{ wmType: string, hotkey: string | null, scanHotkey?: string | null }>).map(w => [w.wmType, w.hotkey, w.scanHotkey])
    expect(keys).toEqual([['woke-craft', 'Alt + C', undefined], ['woke-essence-scan', SCAN_KEY, undefined], ['woke-runeshape-scan', null, 'Alt + Q']])
  })

  it('a fresh scan skips Alt + Q when another tool uses it', () => {
    const config = { widgets: [{ wmId: 1, wmType: 'woke-craft', hotkey: 'Alt + Q' }] as object[] }
    addRuneshapeScanWidget(config, null)
    expect((config.widgets[1] as { scanHotkey: string | null }).scanHotkey).toBeNull()
  })

  it('counts every key but the scans\' own as taken', () => {
    const config = { widgets: [{ wmType: 'woke-essence-scan', hotkey: 'Alt + V' }, { wmType: 'woke-craft', hotkey: 'Alt + C' }] }
    const taken = keysTakenOutsideScans(config, ['Ctrl + D', null])
    expect(taken).toContain('Alt + C')
    expect(taken).toContain('Ctrl + D')
    expect(taken).not.toContain('Alt + V')
  })
})

describe('Expedition Solver scan area', () => {
  it('starts automatic; a saved box stays; a broken one goes back to automatic', async () => {
    const { seedRuneshapeScanWidget, normalizeRuneshapeScanWidget } = await import('@/web/woke/runeshape/widget')
    const w = seedRuneshapeScanWidget(1)
    expect(w.area).toBeNull()
    expect(w.wmTitle).toBe('Expedition Solver')
    w.area = { x: 0.4, y: 0.2, width: 0.3, height: 0.5 }
    normalizeRuneshapeScanWidget(w)
    expect(w.area).toEqual({ x: 0.4, y: 0.2, width: 0.3, height: 0.5 })
    w.area = { x: 'a' } as unknown as typeof w.area
    normalizeRuneshapeScanWidget(w)
    expect(w.area).toBeNull()
  })
})
