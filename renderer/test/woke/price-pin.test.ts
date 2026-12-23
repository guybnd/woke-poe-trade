// A pinned price check (WOKEPOET-1092): its flags, the reopen-on-miss rule and
// the optional pin key (unset by default, listed on the Hotkeys page).
import { describe, expect, it, vi } from 'vitest'
import { pinFlags, reopensOnMiss } from '@/web/price-check/pin'
import { hotkeyFields } from '@/web/woke/settings/hotkey-fields'
import { PRICE_PIN_TARGET } from '@/web/price-check/pin'
import { filterAptShortcuts } from '@/web/woke/modules'
import type { Config } from '@/web/Config'

vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [] }), saveConfig: () => {}, pushHostConfig: () => {} }))

describe('pinned price check', () => {
  it('a pinned window stops hiding on blur; unpinned it hides again', () => {
    const flags = ['hide-on-blur', 'menu::skip']
    expect(pinFlags(flags, true, false)).toEqual(['menu::skip'])
    expect(pinFlags(['menu::skip'], false, false)).toEqual(['menu::skip', 'hide-on-blur'])
    // Never twice.
    expect(pinFlags(flags, false, false)).toEqual(['menu::skip', 'hide-on-blur'])
  })

  it('beside the built-in trade site it keeps that view\'s own flags', () => {
    expect(pinFlags(['menu::skip', 'invisible-on-blur', 'has-browser'], false, true)).toEqual(['menu::skip', 'invisible-on-blur', 'has-browser'])
  })

  it('the key on empty space reopens only the price check, and only with a check to show', () => {
    expect(reopensOnMiss('price-check', true)).toBe(true)
    expect(reopensOnMiss('price-check', false)).toBe(false)
    expect(reopensOnMiss('item-check', true)).toBe(false)
  })

  it('the pin key is on the Hotkeys page, unset by default', () => {
    const c = {
      overlayKey: 'Shift + Space',
      commands: [],
      woke: { setupDone: true, off: [] },
      widgets: [{ wmId: 1, wmType: 'price-check', wmTitle: '', wmWants: 'hide', wmZorder: 'exclusive', wmFlags: [], hotkey: 'D', hotkeyHold: 'Ctrl', hotkeyLocked: null }]
    } as unknown as Config
    const field = hotkeyFields(c).find(f => f.id === 'pc-pin')!
    expect(field.label).toBe('Price check: pin open / unpin')
    expect(field.get()).toBeNull()
    field.set('Alt + P')
    expect(hotkeyFields(c).find(f => f.id === 'pc-pin')!.get()).toBe('Alt + P')
  })
})

describe('the pin key with Price check switched off', () => {
  const actions = [
    { shortcut: 'Alt + D', action: { type: 'copy-item', target: 'price-check', focusOverlay: true } },
    { shortcut: 'Alt + P', action: { type: 'trigger-event', target: PRICE_PIN_TARGET } }
  ] as unknown as Parameters<typeof filterAptShortcuts>[1]
  const keys = (off: string[]) => filterAptShortcuts({ woke: { setupDone: true, off }, widgets: [] } as unknown as Parameters<typeof filterAptShortcuts>[0], actions).map(a => a.shortcut)

  it('is registered with the module on, and free with it off', () => {
    expect(keys([])).toEqual(['Alt + D', 'Alt + P'])
    expect(keys(['apt-price-check'])).toEqual([])
  })
})

describe('a pinned price check on disk', () => {
  it('is saved as the plain closed window, so a pin never outlives the app', async () => {
    const { configForDisk } = await import('@/web/woke/shared/config-disk')
    const saved = JSON.parse(configForDisk({ widgets: [{ wmType: 'price-check', wmZorder: 7, wmWants: 'show', wmFlags: ['menu::skip'] }] }))
    expect(saved.widgets[0]).toEqual({ wmType: 'price-check', wmZorder: 'exclusive', wmWants: 'hide', wmFlags: ['menu::skip', 'hide-on-blur'] })
  })

  it('leaves other panels as they are', async () => {
    const { configForDisk } = await import('@/web/woke/shared/config-disk')
    const w = { wmType: 'woke-craft', wmZorder: 7, wmWants: 'show', wmFlags: [] }
    expect(JSON.parse(configForDisk({ widgets: [w] })).widgets[0]).toEqual(w)
  })
})
