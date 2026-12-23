// A price check stays while the mouse is near the item. Moving away closes it;
// moving onto it with the hotkey's modifier held, or clicking it, opens the
// overlay so it can be used. The game has the mouse all along, so this follows
// the global hook.
import { screen } from 'electron'
import type { Point, Rectangle } from 'electron'
import { uIOhook } from '../../native/uiohook'
import type { UiohookMouseEvent } from '../../native/uiohook'
import type { IpcEventPayload } from '../../../ipc/types'
import type { ServerEvents } from '../server'
import type { OverlayWindow } from './OverlayWindow'

type TrackRequest = IpcEventPayload<'OVERLAY->MAIN::track-area'>

// In the hook's pixels.
interface Tracked {
  holdKey: string
  from: Point
  maxDistance: number
  area: Rectangle
}

export class WidgetAreaTracker {
  private tracked?: Tracked

  constructor (
    private readonly server: ServerEvents,
    private readonly overlay: Pick<OverlayWindow, 'isInteractable' | 'assertOverlayActive' | 'assertGameActive'>
  ) {
    this.server.onEventAnyClient('OVERLAY->MAIN::track-area', (request) => {
      this.removeListeners()
      this.tracked = inHookPixels(request)
      uIOhook.on('mousemove', this.onMove)
      uIOhook.on('mousedown', this.onPress)
    })
    // A check reopened to be used (the price check key on empty space):
    // an earlier check's tracking mustn't close it on the next mouse move.
    this.server.onEventAnyClient('OVERLAY->MAIN::stop-track-area', () => {
      this.removeListeners()
    })
  }

  removeListeners () {
    uIOhook.off('mousemove', this.onMove)
    uIOhook.off('mousedown', this.onPress)
    this.tracked = undefined
  }

  private readonly onMove = (e: UiohookMouseEvent) => {
    if (!this.tracked) return
    const { holdKey, from, maxDistance, area } = this.tracked
    const { isInteractable } = this.overlay

    if (!isInteractable && heldModifier(e) !== holdKey) {
      // Playing on. Being over the check isn't enough to open the overlay: that
      // takes the modifier or a click.
      if (Math.hypot(e.x - from.x, e.y - from.y) <= maxDistance) return
      this.server.sendEventTo('broadcast', { name: 'MAIN->OVERLAY::hide-exclusive-widget', payload: undefined })
      this.removeListeners()
    } else if (isInside(area, e)) {
      this.overlay.assertOverlayActive()
    } else if (isInteractable) {
      this.removeListeners()
      this.overlay.assertGameActive()
    }
  }

  // Clicked, so it's in use: it stays open wherever the mouse goes next.
  private readonly onPress = (e: UiohookMouseEvent) => {
    if (!this.tracked || !isInside(this.tracked.area, e)) return
    this.removeListeners()
    this.overlay.assertOverlayActive()
  }
}

// The hotkey is held with one modifier; with both down Ctrl counts.
function heldModifier (e: UiohookMouseEvent): string | undefined {
  if (e.ctrlKey) return 'Ctrl'
  return e.altKey ? 'Alt' : undefined
}

function isInside (area: Rectangle, { x, y }: Point): boolean {
  return x > area.x && x < area.x + area.width &&
    y > area.y && y < area.y + area.height
}

// The page measures in DIP; on Windows the hook reports physical pixels.
function inHookPixels ({ holdKey, closeThreshold, from, area, dpr }: TrackRequest): Tracked {
  if (process.platform !== 'win32') return { holdKey, from, maxDistance: closeThreshold, area }
  // Electron takes only whole numbers for a rectangle.
  const whole = {
    x: Math.round(area.x),
    y: Math.round(area.y),
    width: Math.round(area.width),
    height: Math.round(area.height)
  }
  return {
    holdKey,
    from: screen.dipToScreenPoint(from),
    maxDistance: closeThreshold * dpr,
    area: screen.dipToScreenRect(null, whole)
  }
}
