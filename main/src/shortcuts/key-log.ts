import { UiohookKey } from '../../native/uiohook/keys'

type Name = `${keyof typeof UiohookKey}`
interface KeyEvent { keycode: number, ctrlKey: boolean, altKey: boolean, shiftKey: boolean }

const NAMES = new Map<number, Name>(Object.entries(UiohookKey).map(([name, code]) => [code, name as Name]))
const MOD_KEYS: Name[] = ['Ctrl', 'CtrlRight', 'Shift', 'ShiftRight', 'Alt', 'AltRight']
// Keys that never type a character. Any other might, a new one too.
const NEVER_TYPE = new Set<Name>([
  ...MOD_KEYS, 'Meta', 'MetaRight', 'Escape', 'Backspace', 'Tab', 'Enter', 'NumpadEnter',
  'CapsLock', 'NumLock', 'ScrollLock', 'PrintScreen', 'Insert', 'Delete', 'Home', 'End', 'PageUp', 'PageDown',
  'ArrowUp', 'ArrowLeft', 'ArrowRight', 'ArrowDown',
  'F1', 'F2', 'F3', 'F4', 'F5', 'F6', 'F7', 'F8', 'F9', 'F10', 'F11', 'F12',
  'F13', 'F14', 'F15', 'F16', 'F17', 'F18', 'F19', 'F20', 'F21', 'F22', 'F23', 'F24',
  // The number pad with Num Lock off.
  'NumpadInsert', 'NumpadDelete', 'NumpadEnd', 'NumpadArrowDown', 'NumpadPageDown', 'NumpadArrowLeft',
  'NumpadArrowRight', 'NumpadHome', 'NumpadArrowUp', 'NumpadPageUp'
])

const sameKeys = (shortcut: string) => shortcut.split(' + ').sort().join(' + ')

/**
 * What "Record all key presses" writes of a key. The log goes to a file and into issue
 * reports, so what a player types (a password, a chat message) must not be readable in it:
 * a key that types is only "a key". It's named with Ctrl or Alt held, as that types
 * nothing, and as exactly one of the player's own hotkeys.
 */
export class KeyLog {
  // AltGr types signs on many keyboards. Windows calls it Ctrl + Alt.
  private rightAlt = false
  // Keys that are down, and whether each was named as it went down.
  private readonly down = new Map<number, boolean>()

  /** Forgets the keys held, for when keys went by unheard. */
  reset () {
    this.rightAlt = false
    this.down.clear()
  }

  keydown (e: KeyEvent, hotkeys: Iterable<string>): string {
    const name = NAMES.get(e.keycode)
    if (!name) return 'not_supported_key'
    if (name === 'AltRight') this.rightAlt = true

    const pressed = [e.ctrlKey && 'Ctrl', e.shiftKey && 'Shift', e.altKey && 'Alt', name].filter(Boolean).join(' + ')
    // One that was typed stays unnamed while it's held, also when Ctrl goes down after it.
    const named = this.mayName(name, e, pressed, hotkeys) && this.down.get(e.keycode) !== false
    this.down.set(e.keycode, named)
    if (!named) return 'a key'
    return MOD_KEYS.includes(name) ? name : pressed
  }

  keyup (e: KeyEvent): string {
    const name = NAMES.get(e.keycode)
    if (!name) return 'not_supported_key'
    if (name === 'AltRight') this.rightAlt = false

    const named = this.down.get(e.keycode) ?? NEVER_TYPE.has(name)
    this.down.delete(e.keycode)
    return named ? name : 'a key'
  }

  private mayName (name: Name, e: KeyEvent, pressed: string, hotkeys: Iterable<string>) {
    // Alt and the number pad type a sign by its number.
    const pad = name.startsWith('Numpad') && name !== 'NumpadEnter'
    const types = (pad && e.altKey) || (!NEVER_TYPE.has(name) && (this.rightAlt || e.ctrlKey === e.altKey))
    if (!types) return true
    const keys = sameKeys(pressed)
    for (const hotkey of hotkeys) if (sameKeys(hotkey) === keys) return true
    return false
  }
}
