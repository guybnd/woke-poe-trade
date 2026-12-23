// ipc/KeyToCode.ts: the key tables and how a hotkey is spelled. Saved settings
// hold these spellings, and the game's config holds the codes.
import { describe, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { CodeToKey, hotkeyToString, isModKey, KeyToCode, KeyToElectron, mergeTwoHotkeys, RESCUE_HOTKEY, RESERVED_SHORTCUTS } from '../../../ipc/KeyToCode'
import keys from '../../fixtures/own-main/uiohook-keys.json'
import { expect } from 'vitest'
import { pin } from './pin'

describe('key names', () => {
  it('the tables', () => {
    pin('key-tables', { KeyToCode, CodeToKey, KeyToElectron, RESCUE_HOTKEY, RESERVED_SHORTCUTS })
  })

  it('every key a hotkey can hold has a code to press it with', () => {
    expect(Object.keys(KeyToElectron).filter(k => !(k in keys))).toEqual([])
    // Meta and the like are never offered.
    expect(Object.keys(KeyToCode).filter(k => !(k in KeyToElectron))).toEqual([])
  })

  it('the hook\'s own table is the one the other pinned tests use', () => {
    const file = path.resolve(__dirname, '../../../main/node_modules/uiohook-napi/dist/index.js')
    const table = /exports\.UiohookKey = (\{[\s\S]*?\n\});/.exec(fs.readFileSync(file, 'utf8'))![1]
    // eslint-disable-next-line no-new-func
    expect(new Function(`return ${table}`)()).toEqual(keys)
  })

  it('spells hotkeys', () => {
    const out: Record<string, string> = {}
    const lists = [[], ['F'], ['Ctrl'], ['Shift', 'Alt'], ['Ctrl', 'F'], ['F', 'Alt'], ['Shift', 'F', 'Ctrl', 'Alt'], ['A', 'B'], ['Ctrl', 'Ctrl', 'F']]
    for (const list of lists) {
      for (let m = 0; m < 8; m++) {
        out[`${list.join(',')} ctrl=${m & 1} shift=${m >> 1 & 1} alt=${m >> 2 & 1}`] = hotkeyToString([...list], !!(m & 1), !!(m & 2), !!(m & 4))
      }
    }
    const merged = Object.fromEntries([['Ctrl + C', 'Ctrl'], ['Ctrl + C', 'Alt'], ['Ctrl + C', 'Shift + Alt'], ['C', 'D'], ['F', 'F']].map(([a, b]) => [`${a} & ${b}`, mergeTwoHotkeys(a, b)]))
    pin('key-spelling', { out, merged, mods: ['Ctrl', 'Shift', 'Alt', 'Meta', 'ctrl', 'C', ''].map(k => [k, isModKey(k)]) })
  })
})
