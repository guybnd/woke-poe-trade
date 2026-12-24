// The PoE 2 price check key as Sessions names it under a death with no mods.
import { describe, expect, it } from 'vitest'
import { priceCheckKey } from '@/web/woke/death-recap/price-check-key'

describe('priceCheckKey (PoE 2 cue)', () => {
  it('hold key plus key, as set', () => {
    expect(priceCheckKey({ hotkey: 'D', hotkeyHold: 'Ctrl' })).toBe('Ctrl + D')
    expect(priceCheckKey({ hotkey: 'F', hotkeyHold: 'Alt' })).toBe('Alt + F')
  })
  it('no key: none to show', () => {
    expect(priceCheckKey({ hotkey: null, hotkeyHold: 'Ctrl' })).toBeNull()
    expect(priceCheckKey(undefined)).toBeNull()
  })
  it('only the key that stays open (the default): that one', () => {
    expect(priceCheckKey({ hotkey: null, hotkeyHold: 'Ctrl', hotkeyLocked: 'Ctrl + D' })).toBe('Ctrl + D')
  })
})
