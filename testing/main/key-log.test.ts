// main/src/shortcuts/key-log.ts: what a player types can't be read in the log.
import { describe, it, expect } from 'vitest'
import { UiohookKey } from '../../main/native/uiohook/keys'
import { KeyLog } from '../../main/src/shortcuts/key-log'

type Name = `${keyof typeof UiohookKey}`

/** Presses the keys in turn and lets go in reverse. What the log says of the last one, down and up. */
function last (keys: Name[], hotkeys: string[] = [], log = new KeyLog()) {
  const held = new Set<Name>()
  const event = (name: Name) => {
    const has = (mod: 'Ctrl' | 'Shift' | 'Alt') => held.has(mod) || held.has(`${mod}Right`)
    return { keycode: UiohookKey[name], ctrlKey: has('Ctrl'), shiftKey: has('Shift'), altKey: has('Alt') }
  }
  const down = keys.map(key => { held.add(key); return log.keydown(event(key), hotkeys) }).at(-1)
  const up = [...keys].reverse().map(key => { held.delete(key); return log.keyup(event(key)) })[0]
  return [down, up]
}
const HIDDEN = ['a key', 'a key']

describe('KeyLog', () => {
  it('never names a key that types', () => {
    const typing = ['A', 'Z', '0', '9', 'Space', 'Semicolon', 'Quote', 'Minus', 'Backslash', 'Numpad0', 'Numpad9', 'NumpadAdd', 'NumpadDecimal'] as Name[]
    for (const key of typing) {
      expect(last([key])).toEqual(HIDDEN)
      expect(last(['Shift', key])).toEqual(HIDDEN)
      expect(last(['ShiftRight', key])).toEqual(HIDDEN)
      // AltGr, as Windows says it and by itself.
      expect(last(['Ctrl', 'AltRight', key])).toEqual(HIDDEN)
      expect(last(['AltRight', key])).toEqual(HIDDEN)
    }
    // A sign typed by its number, Num Lock on and off.
    expect(last(['Alt', 'Numpad6'])).toEqual(HIDDEN)
    expect(last(['Alt', 'NumpadEnd'])).toEqual(HIDDEN)
  })

  it('leaves nothing of a password', () => {
    const log = new KeyLog()
    const lines = [...'HUNTER2'].flatMap(key => last([key as Name], ['Ctrl + H'], log))
    expect(new Set(lines)).toEqual(new Set(['a key']))
  })

  it('names what types nothing', () => {
    for (const key of ['F5', 'Escape', 'Enter', 'ArrowLeft', 'Delete', 'Ctrl', 'ShiftRight', 'AltRight', 'NumpadEnter'] as Name[]) {
      expect(last([key])).toEqual([key, key])
    }
    expect(last(['Ctrl', 'D'])).toEqual(['Ctrl + D', 'D'])
    expect(last(['Alt', 'F'])).toEqual(['Alt + F', 'F'])
    expect(last(['Ctrl', 'Shift', 'D'])).toEqual(['Ctrl + Shift + D', 'D'])
    expect(last(['Shift', 'F5'])).toEqual(['Shift + F5', 'F5'])
  })

  it('names a hotkey as itself only', () => {
    expect(last(['Backquote'], ['Backquote'])).toEqual(['Backquote', 'Backquote'])
    expect(last(['Shift', 'Backquote'], ['Backquote'])).toEqual(HIDDEN)
    expect(last(['D'], ['Ctrl + D'])).toEqual(HIDDEN)
    expect(last(['Shift', 'Space'], ['Shift + Space'])).toEqual(['Shift + Space', 'Space'])
    expect(last(['Ctrl', 'Alt', 'F'], ['Ctrl + Alt + F'])).toEqual(['Ctrl + Alt + F', 'F'])
    expect(last(['Ctrl', 'Alt', 'G'], ['Ctrl + Alt + F'])).toEqual(HIDDEN)
  })

  it('keeps a typed key unnamed when Ctrl goes down before it is up', () => {
    const log = new KeyLog()
    const D = { keycode: UiohookKey.D, ctrlKey: false, shiftKey: false, altKey: false }
    expect(log.keydown(D, [])).toBe('a key')
    expect(log.keydown({ ...D, ctrlKey: true }, [])).toBe('a key')
    expect(log.keyup({ ...D, ctrlKey: true })).toBe('a key')
    expect(log.keydown({ ...D, ctrlKey: true }, [])).toBe('Ctrl + D')
  })

  it('says nothing of a key first heard as it comes up', () => {
    expect(new KeyLog().keyup({ keycode: UiohookKey.D, ctrlKey: true, shiftKey: false, altKey: false })).toBe('a key')
  })
})
