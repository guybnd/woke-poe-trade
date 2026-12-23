// Holding Alt alone hides the overlay, so the game's own Alt view (item names on
// the ground) can be read. Letting go, or pressing anything else, shows it.
import { uIOhook, UiohookKey } from '../../native/uiohook'
import type { UiohookKeyboardEvent } from '../../native/uiohook'
import type { ServerEvents } from '../server'
import type { OverlayWindow } from './OverlayWindow'
import { isOwnAltEvent } from '../shortcuts/synthetic-keys'
import { isSnipKey } from './snip-hold'

// Long enough that Alt on its way to a hotkey (Alt + D) doesn't flash the overlay.
const HOLD_MS = 275

export class OverlayVisibility {
  // Runs while Alt is down but the overlay still shows.
  private holdTimer?: NodeJS.Timeout
  private hidden = false

  constructor (
    private readonly server: ServerEvents,
    private readonly overlay: Pick<OverlayWindow, 'isInteractable' | 'armSnipHold'>,
    // Not used: main.ts still passes its GameConfig here.
    // eslint-disable-next-line @typescript-eslint/no-unused-vars
    _gameConfig?: unknown
  ) {
    uIOhook.on('keydown', this.onKeyDown)
    uIOhook.on('keyup', this.showWithoutAlt)
    // Alt can come up unseen (another window took the key): the next mouse
    // move tells.
    uIOhook.on('mousemove', this.showWithoutAlt)
  }

  private readonly onKeyDown = (e: UiohookKeyboardEvent) => {
    // The Alt an item copy presses again is one the player already
    // held, not a fresh "hide the overlay" press.
    if (isOwnAltEvent()) return
    if (isSnipKey(e)) this.overlay.armSnipHold()
    const altAlone = e.keycode === UiohookKey.Alt && e.altKey && !e.shiftKey && !e.ctrlKey
    // Not while the overlay has the focus (Ctrl+Space's search, a pinned
    // tooltip): there Alt pins tooltips and Alt+click keeps a keyword's.
    if (altAlone && !this.overlay.isInteractable) this.hideSoon()
    else this.show()
  }

  private readonly showWithoutAlt = (e: { altKey: boolean }) => {
    if (!e.altKey) this.show()
  }

  private hideSoon () {
    // A held key repeats: the first press counts.
    if (this.hidden || this.holdTimer) return
    this.holdTimer = setTimeout(() => {
      this.holdTimer = undefined
      this.tell(false)
    }, HOLD_MS)
  }

  private show () {
    clearTimeout(this.holdTimer)
    this.holdTimer = undefined
    if (this.hidden) this.tell(true)
  }

  private tell (isVisible: boolean) {
    this.hidden = !isVisible
    this.server.sendEventTo('broadcast', { name: 'MAIN->OVERLAY::visibility', payload: { isVisible } })
  }
}
