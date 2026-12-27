// The settings of a start that has a tool, or searches of its own, from the beginning. No parts.
import { LIB } from './library-window.mjs'

/** PoE 2's saved searches come a moment after its first start: here they are there at once. */
export const library = c => {
  const w = c.widgets.find(w => w.wmType === LIB)
  w.poe2 = { entries: [1, 2, 3].map(id => ({ id, hotkey: null, name: `Test ${id}`, text: `"test ${id}"`, category: 'Test', tags: [], notes: '' })), starters: true }
  Object.assign(w, { poe2Starters: true, poe2StartersMoved: true })
}

/** The keys a tool gives itself as it's added. One in the settings without them has none, and Alt + M, which checks a map without the tool, does nothing then. */
export const KEYS = {
  'woke-map-mods': { hotkey: 'Alt + M' },
  'woke-essence-scan': { hotkey: 'Alt + V' },
  'woke-runeshape-scan': { hotkey: 'Alt + J', scanHotkey: 'Alt + Q', carryHotkey: 'Alt + X', keysJX: true, resetHotkey: 'Ctrl + Alt + G' },
  'woke-loot-filter': { sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', reloadHotkey: 'Ctrl + Alt + F', stricterHotkey: 'Alt + BracketRight', looserHotkey: 'Alt + BracketLeft' }
}
/** A tool with these settings. Where a new player has it nowhere yet it's added as one who has had it for a while: with its own keys, and shut. */
export const wants = (c, type, more) => {
  let w = c.widgets.find(w => w.wmType === type)
  if (!w) c.widgets.push(w = { wmId: Math.max(0, ...c.widgets.map(w => w.wmId)) + 1, wmType: type, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 30, y: 15 }, ...KEYS[type] })
  return Object.assign(w, more)
}
