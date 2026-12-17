// Alt + C is the crafter, Alt + V the screen scans (Guy, 2026-12-17): fresh
// installs get them, old default keys move once, keys you set stay.
import { describe, it, expect } from 'vitest'
import { freeAltCForCraft, initCraftWidget, moveCraftKey } from '@/web/woke/craft/widget'
import { addEssenceScanWidget } from '@/web/woke/essence-scan/widget'
import { addRuneshapeScanWidget, moveRuneshapeKeys } from '@/web/woke/runeshape/widget'
import type { RuneshapeScanWidget } from '@/web/woke/runeshape/widget'
import { SCAN_KEY, keysTakenOutsideScans, moveToScanKey } from '@/web/woke/shared/scan-key'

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

  it('a profile with Expedition Solver\'s new run key on Alt + C: Craft gets Alt + C, the scan Alt + V', () => {
    // Guy's own: the first move stopped there, so Craft stayed on Alt + V and
    // the scan on Alt + U. The move runs again (keysCV) and gets through.
    const craft = { ...initCraftWidget(1), hotkey: 'Alt + V', keyMoved: true }
    const rune = { hotkey: 'Alt + U' as string | null, carryHotkey: 'Alt + G' as string | null, resetHotkey: 'Alt + C' as string | null, keyMoved: true }
    freeAltCForCraft(craft, rune)
    expect(rune.resetHotkey).toBe('Ctrl + Alt + G')
    moveCraftKey(craft, { craftOfExileKey: null }, [rune.carryHotkey!, rune.resetHotkey!])
    expect(craft.hotkey).toBe('Alt + C')
    moveRuneshapeKeys(rune as unknown as RuneshapeScanWidget, ['Alt + C'])
    expect(rune.hotkey).toBe('Alt + Q')
    expect((rune as unknown as RuneshapeScanWidget).scanHotkey).toBe('Alt + V')
  })

  it('leaves a key you chose', () => {
    const craft = { ...initCraftWidget(1), hotkey: 'Ctrl + K' }
    moveCraftKey(craft, { craftOfExileKey: null }, [])
    expect(craft.hotkey).toBe('Ctrl + K')
  })
})

describe('the scans on Alt + V', () => {
  it('Expedition Solver: Alt + Q mode, Alt + V reads now; Essence scan Alt + V: never in the same game', () => {
    const config = { widgets: [{ wmId: 1, wmType: 'woke-craft', hotkey: 'Alt + C' }] as object[] }
    addEssenceScanWidget(config, 'Ctrl + D')
    addRuneshapeScanWidget(config, 'Ctrl + D')
    const keys = (config.widgets as Array<{ wmType: string, hotkey: string | null, scanHotkey?: string | null }>).map(w => [w.wmType, w.hotkey, w.scanHotkey])
    expect(keys).toEqual([['woke-craft', 'Alt + C', undefined], ['woke-essence-scan', SCAN_KEY, undefined], ['woke-runeshape-scan', 'Alt + Q', SCAN_KEY]])
  })

  it('a fresh scan skips Alt + V when another tool uses it', () => {
    const config = { widgets: [{ wmId: 1, wmType: 'woke-craft', hotkey: 'Alt + V' }] as object[] }
    addRuneshapeScanWidget(config, null)
    expect((config.widgets[1] as { scanHotkey: string | null }).scanHotkey).toBeNull()
  })

  it('Expedition Solver moves once: its on/off key to Alt + Q, Alt + V reads now; a chosen key stays', () => {
    const fromU = { hotkey: 'Alt + U' } as unknown as RuneshapeScanWidget
    moveRuneshapeKeys(fromU, [])
    expect([fromU.hotkey, fromU.scanHotkey]).toEqual(['Alt + Q', 'Alt + V'])
    const mine = { hotkey: 'F4' } as unknown as RuneshapeScanWidget
    moveRuneshapeKeys(mine, [])
    expect([mine.hotkey, mine.scanHotkey]).toEqual(['F4', 'Alt + V'])
    // Alt + Q in use: on/off stays on Alt + V, so Alt + V isn't also the read key.
    const busy = { hotkey: 'Alt + V' } as unknown as RuneshapeScanWidget
    moveRuneshapeKeys(busy, ['Alt + Q'])
    expect([busy.hotkey, busy.scanHotkey]).toEqual(['Alt + V', null])
  })

  it('old defaults move once (Essence Alt + E, Runeshape Alt + U); a chosen key stays', () => {
    const essence = { hotkey: 'Alt + E' as string | null }
    const rune = { hotkey: 'Alt + U' as string | null }
    const mine = { hotkey: 'Ctrl + F2' as string | null }
    moveToScanKey(essence, 'Alt + E', [])
    moveToScanKey(rune, 'Alt + U', [])
    moveToScanKey(mine, 'Alt + E', [])
    expect([essence.hotkey, rune.hotkey, mine.hotkey]).toEqual(['Alt + V', 'Alt + V', 'Ctrl + F2'])
    const busy = { hotkey: 'Alt + E' as string | null }
    moveToScanKey(busy, 'Alt + E', ['Alt + V'])
    expect(busy.hotkey).toBe('Alt + E')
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
