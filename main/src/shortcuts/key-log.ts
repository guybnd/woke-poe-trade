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

// Windows can lose a Ctrl or Alt coming up (a lock, an admin prompt): the hook then says it's
// held for good. Held alone it repeats, so one heard longer ago than this isn't trusted.
const MOD_TRUST_MS = 3000

const isPad = (name: Name) => name.startsWith('Numpad') && name !== 'NumpadEnter'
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
  // Named keys that came up. A hotkey's keys come up twice: the app lets go of them first.
  private readonly cameUp = new Set<number>()
  private readonly heardAt = { Ctrl: -Infinity, Alt: -Infinity }

  constructor (private readonly now: () => number = () => performance.now()) {}

  /** Forgets the keys held, for when keys went by unheard. */
  reset () {
    this.rightAlt = false
    this.down.clear()
    this.cameUp.clear()
    this.heardAt.Ctrl = this.heardAt.Alt = -Infinity
  }

  keydown (e: KeyEvent, hotkeys: Iterable<string>): string {
    const name = NAMES.get(e.keycode)
    if (!name) return 'a key'
    if (name === 'AltRight') this.rightAlt = true
    if (name === 'Ctrl' || name === 'CtrlRight') this.heardAt.Ctrl = this.now()
    if (name === 'Alt' || name === 'AltRight') this.heardAt.Alt = this.now()

    const pressed = [e.ctrlKey && 'Ctrl', e.shiftKey && 'Shift', e.altKey && 'Alt', name].filter(Boolean).join(' + ')
    // One that was typed stays unnamed while it's held, also when Ctrl goes down after it.
    const named = this.mayName(name, e, pressed, hotkeys) && this.down.get(e.keycode) !== false
    this.down.set(e.keycode, named)
    this.cameUp.delete(e.keycode)
    if (!named) return 'a key'
    return MOD_KEYS.includes(name) ? name : pressed
  }

  keyup (e: KeyEvent): string {
    const name = NAMES.get(e.keycode)
    if (!name) return 'a key'
    if (name === 'AltRight') this.rightAlt = false

    // A number pad digit can come up as an arrow, when Shift went down after it.
    const named = this.down.get(e.keycode) ?? (this.cameUp.delete(e.keycode) || (NEVER_TYPE.has(name) && !isPad(name)))
    if (this.down.delete(e.keycode) && named) this.cameUp.add(e.keycode)
    return named ? name : 'a key'
  }

  private mayName (name: Name, e: KeyEvent, pressed: string, hotkeys: Iterable<string>) {
    // Alt and the number pad type a sign by its number.
    const types = (isPad(name) && e.altKey) || (!NEVER_TYPE.has(name) && (this.rightAlt || e.ctrlKey === e.altKey))
    if (!NEVER_TYPE.has(name)) {
      const since = this.now() - MOD_TRUST_MS
      if ((e.ctrlKey && this.heardAt.Ctrl < since) || (e.altKey && this.heardAt.Alt < since)) return false
    }
    if (!types) return true
    const keys = sameKeys(pressed)
    for (const hotkey of hotkeys) if (sameKeys(hotkey) === keys) return true
    return false
  }
}
