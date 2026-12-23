// The game's own window, as the rest of the app sees it.
import { EventEmitter } from 'events'
import type { BrowserWindow, Rectangle } from 'electron'
import { OverlayController } from '../../native/overlay-window'

// The side panels (inventory, stash) are this wide when the game is 600 high,
// and grow with its height.
const SIDE_PANEL = { width: 370, atHeight: 600 }

export class GameWindow extends EventEmitter<{ 'active-change': [isActive: boolean] }> {
  private active = false
  private watching = false

  // What the app last asked for or heard. The overlay sets it as it opens and
  // closes, before Windows has moved the focus.
  get isActive () { return this.active }
  set isActive (now: boolean) {
    if (now === this.active) return
    this.active = now
    this.emit('active-change', now)
  }

  // What Windows last reported. isActive also turns true the moment we
  // ask for focus, before the game actually has it.
  get hasFocus () { return OverlayController.targetHasFocus }

  // The game's picture, in physical pixels.
  get bounds (): Rectangle { return OverlayController.targetBounds }

  get uiSidebarWidth () {
    return Math.round(this.bounds.height * SIDE_PANEL.width / SIDE_PANEL.atHeight)
  }

  // Once per run: the watcher can't move on to a window with another title.
  attach (overlay: BrowserWindow | undefined, title: string) {
    if (this.watching) return
    this.watching = true
    OverlayController.events.on('focus', () => { this.isActive = true })
    OverlayController.events.on('blur', () => { this.isActive = false })
    OverlayController.attachByTitle(overlay, title, { hasTitleBarOnMac: true })
  }

  // hasAccess is false when the game runs as administrator and we don't.
  onAttach (cb: (hasAccess: boolean | undefined) => void) {
    OverlayController.events.on('attach', ({ hasAccess }) => { cb(hasAccess) })
  }

  onDetach (cb: () => void) {
    OverlayController.events.on('detach', cb)
  }

  screenshot () { return OverlayController.screenshot() }
}
