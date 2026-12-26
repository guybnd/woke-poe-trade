// Keeps the overlay window on the game's window. The addon (source/) watches
// which window is in front and reports when one with the game's exact title
// gets focus, loses it, moves or closes. This side does the rest with Electron:
// put the overlay over the game, show and hide it with the game, and hand focus
// back and forth.
//
// Windows is what ships. Linux (X11) works too, for the smoke test on CI
// (testing/electron/smoke.mjs) and development.
import { EventEmitter } from 'events'
import { screen } from 'electron'
import type { BrowserWindow, BrowserWindowConstructorOptions, Rectangle } from 'electron'
import { loadAddon } from '../addon'

// Event types, as the addon numbers them (overlay_window.h). 5, a fullscreen
// change, is only sent on Linux and Mac, and needs nothing from us.
const ATTACH = 1
const FOCUS = 2
const BLUR = 3
const DETACH = 4
const MOVERESIZE = 6

export interface AttachEvent extends Rectangle {
  // false: the game runs as administrator and we don't, so Windows keeps our
  // keys from it. undefined where the system has no such thing.
  hasAccess: boolean | undefined
  isFullscreen: boolean | undefined // undefined on Windows
}

type TargetEvent =
  | { type: typeof FOCUS | typeof DETACH }
  // Whether the game lost it to the overlay. undefined on Linux.
  | { type: typeof BLUR, toOverlay?: boolean }
  | ({ type: typeof MOVERESIZE } & Rectangle)
  | ({ type: typeof ATTACH } & AttachEvent)

export interface OverlayAddon {
  start: (overlayHandle: Buffer | undefined, title: string, onEvent: (e: TargetEvent) => void) => void
  activateOverlay: () => void
  focusTarget: () => void
  overlayInFront?: () => boolean // Windows only
  screenshot: () => Buffer
}

interface OverlayEvents {
  attach: [AttachEvent]
  focus: []
  blur: []
  detach: []
  moveresize: [Rectangle]
}

// The game reports every pixel of a window drag; follow at about 30 a second.
const FOLLOW_MS = 34

const onLinux = process.platform === 'linux'
const addon = loadAddon<OverlayAddon>('overlay-window')

export const OVERLAY_WINDOW_OPTS: BrowserWindowConstructorOptions = {
  show: false,
  frame: false,
  transparent: true,
  hasShadow: true,
  alwaysOnTop: false, // set each time it's shown, at its own level
  fullscreenable: true,
  // Off on Linux, where x11.c takes the window out of the window manager's hands.
  skipTaskbar: !onLinux,
  resizable: !onLinux // Windows refuses size changes to a fixed-size window
}

class OverlayFollower {
  // The app's listeners run after the overlay window was dealt with.
  readonly events = new EventEmitter<OverlayEvents>()
  // The game's picture (no title bar), in physical pixels.
  targetBounds: Rectangle = { x: 0, y: 0, width: 0, height: 0 }
  targetHasFocus = false
  // The overlay took the front from the game, but overlayHasFocus still said no:
  // Windows can be a moment behind its own event. Until the front moves again.
  overlayTookFocus = false

  private window?: BrowserWindow
  private started = false
  // Who we asked Windows to focus, until it has happened. The other side's blur
  // arrives in between, and must not hide the overlay on its way there.
  private handingFocusTo?: 'overlay' | 'game'
  private placedAt = 0
  private placeTimer?: NodeJS.Timeout

  // Whether Windows has the overlay in front. Electron's own isFocused() is only
  // about the windows of our program: when Windows refuses to bring the overlay
  // to the front, Electron says it's focused while another program has the keys.
  get overlayHasFocus () {
    if (!this.window) return false
    return addon.overlayInFront ? addon.overlayInFront() : this.window.isFocused()
  }

  // Starts watching for a window titled exactly `title`. With no window there's
  // nothing to place: only the events and `targetBounds`. Works once.
  attachByTitle (window: BrowserWindow | undefined, title: string, _options?: { hasTitleBarOnMac?: boolean }) {
    if (this.started) throw new Error('Already watching for the game window')
    this.started = true
    this.window = window
    window?.on('blur', () => {
      this.overlayTookFocus = false
      // Overlay to some other program (to the game is handled by its focus).
      if (!this.targetHasFocus && this.handingFocusTo !== 'game') window.hide()
    })
    window?.on('focus', () => {
      this.handingFocusTo = undefined
      this.overlayTookFocus = false
    })
    addon.start(window?.getNativeWindowHandle(), title, e => { this.handle(e) })
  }

  // Focus and clicks to the overlay.
  activateOverlay () {
    if (!this.window) throw new Error('There is no overlay window to activate')
    this.handingFocusTo = 'overlay'
    this.window.setIgnoreMouseEvents(false)
    if (onLinux) addon.activateOverlay()
    else this.window.focus()
  }

  // Focus and clicks back to the game.
  focusTarget () {
    this.handingFocusTo = 'game'
    this.window?.setIgnoreMouseEvents(true)
    addon.focusTarget()
  }

  // What's on screen where the game is, as BGRA rows from the top, the size of
  // targetBounds. A new buffer each time.
  screenshot (): Buffer {
    if (process.platform !== 'win32') throw new Error('Screenshots of the game need Windows')
    return addon.screenshot()
  }

  private handle (e: TargetEvent) {
    switch (e.type) {
      case ATTACH:
        this.targetHasFocus = true
        this.window?.setIgnoreMouseEvents(true)
        if (this.window) this.showOverGame(this.window)
        this.targetBounds = e
        this.place()
        this.events.emit('attach', e)
        break
      case FOCUS:
        this.handingFocusTo = undefined
        this.targetHasFocus = true
        this.overlayTookFocus = false
        this.window?.setIgnoreMouseEvents(true)
        if (this.window && !this.window.isVisible()) this.showOverGame(this.window)
        this.events.emit('focus')
        break
      case BLUR:
        this.targetHasFocus = false
        if (this.wentToOverlay(e.toOverlay)) this.overlayTookFocus = !this.overlayHasFocus
        else this.window?.hide()
        this.events.emit('blur')
        break
      case DETACH:
        this.targetHasFocus = false
        this.overlayTookFocus = false
        this.window?.hide()
        this.events.emit('detach')
        break
      case MOVERESIZE:
        this.targetBounds = e
        this.placeSoon()
        this.events.emit('moveresize', e)
        break
    }
  }

  // The game lost the front: is it the overlay that has it?
  private wentToOverlay (toOverlay: boolean | undefined) {
    // Linux: what we asked for, or what Electron says.
    if (toOverlay === undefined) return this.handingFocusTo === 'overlay' || !!this.window?.isFocused()
    // The event may have waited while the front moved on, so ask Windows now.
    // Windows can also be a moment behind its own event: then the event counts,
    // if Electron agrees. Electron alone doesn't (see overlayHasFocus), and when
    // the overlay loses the front after all, the window's own blur hides it.
    return this.overlayHasFocus || (toOverlay && !!this.window?.isFocused())
  }

  // Without taking focus from the game, and above everything: 'screen-saver' is
  // the level that stays over a borderless fullscreen game.
  private showOverGame (window: BrowserWindow) {
    window.showInactive()
    window.setAlwaysOnTop(true, 'screen-saver')
  }

  // At once if the last time was long enough ago, else when it will be.
  private placeSoon () {
    clearTimeout(this.placeTimer)
    const wait = FOLLOW_MS - (Date.now() - this.placedAt)
    const run = () => {
      this.placedAt = Date.now()
      this.place()
    }
    if (wait < 0) run()
    else this.placeTimer = setTimeout(run, wait)
  }

  private place () {
    const { window, targetBounds: game } = this
    // A minimised game has no size: stay where we were.
    if (!window || game.width === 0 || game.height === 0) return
    if (process.platform === 'win32') {
      // The window's own monitor decides the scale. When this moves it to a
      // monitor with another one, only the second round gets the size right.
      window.setBounds(screen.screenToDipRect(window, game))
      window.setBounds(screen.screenToDipRect(window, game))
    } else {
      // XWayland can report physical pixels. The size is scaled as a point.
      const at = screen.screenToDipPoint({ x: game.x, y: game.y })
      const size = screen.screenToDipPoint({ x: game.width, y: game.height })
      window.setBounds({ x: at.x, y: at.y, width: size.x, height: size.y })
    }
  }
}

export const OverlayController = new OverlayFollower()
