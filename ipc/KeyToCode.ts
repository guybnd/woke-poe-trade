// The keys a hotkey can hold, and how one is written down.
//
// A key's name is the browser's KeyboardEvent.code without its "Key" or "Digit"
// in front. The input hook (main/native/uiohook/keys.ts) uses the same names,
// so a key read in the page can be pressed in the game by name.

// Windows' virtual key codes, which the game's config file also uses.
export const KeyToCode = {
  Ctrl: 17, Shift: 16, Alt: 18,

  A: 65, B: 66, C: 67, D: 68, E: 69, F: 70, G: 71, H: 72, I: 73, J: 74, K: 75, L: 76, M: 77,
  N: 78, O: 79, P: 80, Q: 81, R: 82, S: 83, T: 84, U: 85, V: 86, W: 87, X: 88, Y: 89, Z: 90,
  0: 48, 1: 49, 2: 50, 3: 51, 4: 52, 5: 53, 6: 54, 7: 55, 8: 56, 9: 57,

  F1: 112, F2: 113, F3: 114, F4: 115, F5: 116, F6: 117, F7: 118, F8: 119,
  F9: 120, F10: 121, F11: 122, F12: 123, F13: 124, F14: 125, F15: 126, F16: 127,
  F17: 128, F18: 129, F19: 130, F20: 131, F21: 132, F22: 133, F23: 134, F24: 135,

  Escape: 27, Tab: 9, CapsLock: 20, Space: 32, Enter: 13, Backspace: 8,
  Insert: 45, Delete: 46, Home: 36, End: 35, PageUp: 33, PageDown: 34,
  ArrowUp: 38, ArrowDown: 40, ArrowLeft: 37, ArrowRight: 39,

  // By their place on a US keyboard.
  Backquote: 192, Minus: 189, Equal: 187, BracketLeft: 219, BracketRight: 221, Backslash: 220,
  Semicolon: 186, Quote: 222, Comma: 188, Period: 190, Slash: 191,

  Numpad0: 96, Numpad1: 97, Numpad2: 98, Numpad3: 99, Numpad4: 100,
  Numpad5: 101, Numpad6: 102, Numpad7: 103, Numpad8: 104, Numpad9: 105,
  NumpadMultiply: 106, NumpadAdd: 107, NumpadSubtract: 109, NumpadDecimal: 110, NumpadDivide: 111
}

export type KeyName = keyof typeof KeyToCode

// The tables below are made by functions marked pure, so the page's bundle
// drops the ones it doesn't use.
const keyNames = () => Object.keys(KeyToCode) as unknown as KeyName[]

function byCode (): Record<string, string> {
  return Object.fromEntries(keyNames().map(name => [KeyToCode[name], String(name)]))
}

export const CodeToKey = /* @__PURE__ */ byCode()

// Where Electron's accelerators use another name than ours. Ctrl isn't one of
// them: as Electron's "CmdOrCtrl", hotkeys often don't work on a Mac.
const ELECTRON_NAMES: Partial<Record<KeyName, string>> = {
  ArrowUp: 'Up', ArrowDown: 'Down', ArrowLeft: 'Left', ArrowRight: 'Right',

  Backquote: '`', Minus: '-', Equal: '=', BracketLeft: '[', BracketRight: ']', Backslash: '\\',
  Semicolon: ';', Quote: '\'', Comma: ',', Period: '.', Slash: '/',

  Numpad0: 'num0', Numpad1: 'num1', Numpad2: 'num2', Numpad3: 'num3', Numpad4: 'num4',
  Numpad5: 'num5', Numpad6: 'num6', Numpad7: 'num7', Numpad8: 'num8', Numpad9: 'num9',
  NumpadMultiply: 'nummult', NumpadAdd: 'numadd', NumpadSubtract: 'numsub', NumpadDecimal: 'numdec', NumpadDivide: 'numdiv'
}

function forElectron (): Record<KeyName, string> {
  return Object.fromEntries(keyNames().map(name => [name, ELECTRON_NAMES[name] ?? String(name)])) as Record<KeyName, string>
}

export const KeyToElectron = /* @__PURE__ */ forElectron()

// In the order they are written.
const MODIFIERS = ['Ctrl', 'Shift', 'Alt']

export function isModKey (key: string): boolean {
  return MODIFIERS.includes(key)
}

// "Ctrl + Shift + F": saved settings hold this text, so it can't change. The
// held keys may come as flags (a browser's key event), among `keys`, or both.
export function hotkeyToString (keys: string[], ctrl = false, shift = false, alt = false): string {
  const flags = [ctrl, shift, alt]
  const held = MODIFIERS.filter((key, i) => flags[i] || keys.includes(key))
  return [...held, ...keys.filter(key => !isModKey(key))].join(' + ')
}

// One hotkey with the keys of both, each once.
export function mergeTwoHotkeys (a: string, b: string): string {
  return hotkeyToString([...new Set(`${a} + ${b}`.split(' + '))])
}

// Always on, whatever the settings: gives every click back to the game
// if the overlay ever keeps them (main/src/windowing/OverlayWindow.ts).
export const RESCUE_HOTKEY = 'Ctrl + Shift + Alt + Space'

// Keys the game uses itself: a hotkey on one of these is never registered.
export const RESERVED_SHORTCUTS: readonly string[] = [
  'Ctrl + C', 'Ctrl + V', 'Ctrl + A',
  'Ctrl + F',
  'Ctrl + Enter',
  'Home', 'Delete', 'Enter',
  'ArrowUp', 'ArrowRight', 'ArrowLeft'
]
