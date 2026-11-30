// woke: Win+Shift+S (and Print Screen, which Windows 11 sends to the Snipping
// Tool) bring up the screen-snip UI, which takes focus from the game. The
// overlay library hides the overlay whenever the game loses focus, so it was
// gone before the snip froze the screen. For a moment after those keys, a hide
// waits; once the snip has had time to freeze the screen it goes ahead, unless
// the game (or the overlay) has focus again by then. Alt+Tab and every other
// way of leaving the game still hides at once.

// How long a hide waits after the snip keys. The snip freezes the screen well
// within this; hiding after that doesn't change what it captures.
export const SNIP_HOLD_MS = 2000

// uiohook key codes (UiohookKey.S, UiohookKey.PrintScreen).
const KEY_S = 31
const KEY_PRINT_SCREEN = 3639

interface KeyEvent { keycode: number, metaKey: boolean, shiftKey: boolean, ctrlKey: boolean, altKey: boolean }

export function isSnipKey (e: KeyEvent): boolean {
  // Plain Print Screen only: Win+PrtScn and Alt+PrtScn save a shot without a snip.
  if (e.keycode === KEY_PRINT_SCREEN) return !e.altKey && !e.ctrlKey && !e.metaKey && !e.shiftKey
  return e.keycode === KEY_S && e.metaKey && e.shiftKey && !e.ctrlKey && !e.altKey
}

export class SnipHold {
  private heldUntil = 0
  private timer?: NodeJS.Timeout

  constructor (
    private hideNow: () => void,
    // The game or the overlay has focus: a waiting hide isn't needed any more.
    private isBack: () => boolean,
    private log: (message: string) => void
  ) {}

  // The snip keys were pressed.
  arm () {
    this.heldUntil = Date.now() + SNIP_HOLD_MS
  }

  // The library wants the overlay hidden. Returns true when it waits instead.
  holdHide (): boolean {
    const left = this.heldUntil - Date.now()
    if (left <= 0) return false
    if (!this.timer) {
      this.log('info [Overlay] Screen snip: overlay stays until the snip has the screen')
      this.timer = setTimeout(this.settle, left)
    }
    return true
  }

  // A hide that waits mustn't come later, after the game is back.
  cancel () {
    this.heldUntil = 0
    if (this.timer) {
      clearTimeout(this.timer)
      this.timer = undefined
    }
  }

  private readonly settle = () => {
    this.timer = undefined
    this.heldUntil = 0
    if (!this.isBack()) this.hideNow()
  }
}
