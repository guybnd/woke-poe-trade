// woke: Win+Shift+S (and Print Screen, which Windows 11 sends to the Snipping
// Tool) bring up the screen-snip UI, which takes focus from the game. The
// overlay library hides the overlay whenever the game loses focus, so it was
// gone before the snip froze the screen.
//
// After those keys a hide waits, and a watcher (foreground-watch.ts) reports
// which program is in front. The overlay stays while the Snipping Tool is in
// front, and hides as soon as something else is (Alt+Tab, the desktop), unless
// the game or the overlay has focus again. The Snipping Tool can take many
// seconds to start, so the keys arm this for a while; without the keys every
// hide happens at once, as before.
import type { StartForegroundWatch } from './foreground-watch'

// How long after the snip keys a hide still waits for the Snipping Tool.
export const SNIP_ARM_MS = 20_000
// A hide never waits longer than this, whatever the watcher says.
export const SNIP_MAX_HOLD_MS = 60_000
// The watcher didn't start, or hasn't said anything yet: hide after this.
export const SNIP_NO_WATCH_MS = 4_000
// A program other than the Snipping Tool in front: hide after this, unless the
// game's own focus event arrives first (it lags the watcher a little).
export const SNIP_OTHER_MS = 300

// uiohook key codes (UiohookKey.S, UiohookKey.PrintScreen).
const KEY_S = 31
const KEY_PRINT_SCREEN = 3639

// The programs that draw the snip UI, by Windows version.
export function isSnipProcess (name: string): boolean {
  return /^(SnippingTool|ScreenClippingHost|ScreenSketch)$/i.test(name)
}

interface KeyEvent { keycode: number, metaKey: boolean, shiftKey: boolean, ctrlKey: boolean, altKey: boolean }

export function isSnipKey (e: KeyEvent): boolean {
  // Plain Print Screen only: Win+PrtScn and Alt+PrtScn save a shot without a snip.
  if (e.keycode === KEY_PRINT_SCREEN) return !e.altKey && !e.ctrlKey && !e.metaKey && !e.shiftKey
  return e.keycode === KEY_S && e.metaKey && e.shiftKey && !e.ctrlKey && !e.altKey
}

export class SnipHold {
  private armedUntil = 0
  private held = false
  private front = '' // what the watcher last reported in front
  private heardFront = false
  private stopWatch?: () => void
  private armTimer?: NodeJS.Timeout
  private maxTimer?: NodeJS.Timeout
  private checkTimer?: NodeJS.Timeout

  constructor (
    private hideNow: () => void,
    // The game or the overlay has focus: a waiting hide isn't needed any more.
    private isBack: () => boolean,
    private log: (message: string) => void,
    private startWatch: StartForegroundWatch
  ) {}

  // The snip keys were pressed.
  arm () {
    this.armedUntil = Date.now() + SNIP_ARM_MS
    if (!this.stopWatch) {
      this.heardFront = false
      this.front = ''
      this.stopWatch = this.startWatch(this.onFront, this.onWatchFail)
    }
    clearTimeout(this.armTimer)
    // Nothing hid in time: no snip came, so stop watching.
    this.armTimer = setTimeout(() => { if (!this.held) this.end() }, SNIP_ARM_MS)
  }

  // The library wants the overlay hidden. Returns true when it waits instead.
  holdHide (): boolean {
    if (this.held) return true
    if (Date.now() >= this.armedUntil || !this.stopWatch) return false
    this.held = true
    this.log('info [Overlay] Screen snip: overlay stays while the Snipping Tool is in front')
    this.maxTimer = setTimeout(() => { this.settle('snip took too long') }, SNIP_MAX_HOLD_MS)
    this.judge()
    return true
  }

  // The game has focus again: nothing waits any more.
  cancel () {
    this.end()
  }

  private readonly onFront = (name: string) => {
    this.front = name
    this.heardFront = true
    if (this.held) this.judge()
  }

  private readonly onWatchFail = (why: string) => {
    this.log(`warn [Overlay] Screen snip: can't see which program is in front (${why})`)
    this.stopWatch = undefined
    if (this.held) this.settle('no foreground watcher')
    else this.end()
  }

  // Decide on a waiting hide from what's in front now.
  private judge () {
    clearTimeout(this.checkTimer)
    if (!this.heardFront) {
      this.checkTimer = setTimeout(() => { this.settle('watcher silent') }, SNIP_NO_WATCH_MS)
    } else if (!isSnipProcess(this.front)) {
      const front = this.front
      this.checkTimer = setTimeout(() => { this.settle(`${front || 'nothing'} in front`) }, SNIP_OTHER_MS)
    }
  }

  private settle (why: string) {
    const back = this.isBack()
    this.end()
    if (!back) {
      this.log(`info [Overlay] Screen snip over (${why}): overlay hides`)
      this.hideNow()
    }
  }

  private end () {
    this.held = false
    this.armedUntil = 0
    clearTimeout(this.armTimer)
    clearTimeout(this.maxTimer)
    clearTimeout(this.checkTimer)
    this.armTimer = this.maxTimer = this.checkTimer = undefined
    const stop = this.stopWatch
    this.stopWatch = undefined
    stop?.()
  }
}
