import { uIOhook, UiohookKey } from '../../native/uiohook'
import type { ServerEvents } from '../server'
import type { GameConfig } from '../host-files/GameConfig'
import type { OverlayWindow } from './OverlayWindow'
import { isOwnAltEvent } from '../shortcuts/synthetic-keys'
import { isSnipKey } from './snip-hold'

export class OverlayVisibility {
  private timerId: NodeJS.Timeout | undefined
  private isOverlayVisible = true

  constructor (
    private server: ServerEvents,
    private overlay: OverlayWindow,
    private gameConfig: GameConfig
  ) {
    uIOhook.on('keydown', (e) => {
      // woke: the Alt an item copy presses again is one the player already
      // held, not a fresh "hide the overlay" press.
      if (isOwnAltEvent()) return
      if (isSnipKey(e)) this.overlay.armSnipHold()
      // Not while the overlay has the focus (Ctrl+Space's search, a pinned
      // tooltip): there Alt pins tooltips and Alt+click keeps a keyword's.
      if (e.altKey && !e.shiftKey && !e.ctrlKey && e.keycode === UiohookKey.Alt && !this.overlay.isInteractable) {
        this.makeInvisible()
      } else {
        this.makeVisible()
      }
    })

    uIOhook.on('keyup', (e) => {
      if (!e.altKey) { this.makeVisible() }
    })

    uIOhook.on('mousemove', (e) => {
      if (!e.altKey) { this.makeVisible() }
    })
  }

  private makeVisible () {
    if (this.isOverlayVisible && this.timerId === undefined) return

    if (this.timerId !== undefined) {
      clearTimeout(this.timerId)
      this.timerId = undefined
    } else {
      this.isOverlayVisible = true
      this.server.sendEventTo('broadcast', {
        name: 'MAIN->OVERLAY::visibility',
        payload: { isVisible: this.isOverlayVisible }
      })
    }
  }

  private makeInvisible () {
    if (!this.isOverlayVisible || this.timerId !== undefined) return

    this.timerId = setTimeout(() => {
      this.timerId = undefined
      this.isOverlayVisible = false
      this.server.sendEventTo('broadcast', {
        name: 'MAIN->OVERLAY::visibility',
        payload: { isVisible: this.isOverlayVisible }
      })
    }, this.overlay.isInteractable ? 85 : 275)
  }
}
