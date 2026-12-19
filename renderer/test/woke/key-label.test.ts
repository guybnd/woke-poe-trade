import { describe, expect, it } from 'vitest'
import { hotkeyParts, hotkeyText, keyCap, keyCapName, keyLabel } from '@/web/woke/ui/key-label'

describe('key labels', () => {
  it('prints brackets as the keys people press', () => {
    expect(hotkeyText('Alt + BracketLeft')).toBe('Alt+[')
    expect(hotkeyText('Alt + BracketRight')).toBe('Alt+]')
    expect(hotkeyParts('Ctrl + Shift + Slash')).toEqual(['Ctrl', 'Shift', '/'])
  })

  it('leaves letters, F keys and empty values alone', () => {
    expect(hotkeyText('Alt + Shift + F')).toBe('Alt+Shift+F')
    expect(keyLabel('F5')).toBe('F5')
    expect(hotkeyText(null)).toBe('')
    expect(hotkeyParts('')).toEqual([])
  })

  it('draws the arrow keys as arrows on key caps, and only whole arrow keys', () => {
    expect(hotkeyParts('Ctrl + Left + Right').map(keyCap)).toEqual(['Ctrl', '←', '→'])
    expect(['Up', 'Down', 'ArrowUp'].map(keyCap)).toEqual(['↑', '↓', '↑'])
    expect(keyCap('Right-click')).toBe('Right-click')
    expect(keyCap('PageUp')).toBe('PageUp')
    expect(keyCapName('Up')).toBe('Up arrow')
    expect(keyCapName('Enter')).toBeUndefined()
    // Written text keeps the word.
    expect(hotkeyText('Alt + Up')).toBe('Alt+Up')
  })
})
