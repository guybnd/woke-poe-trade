// The mouse's Back button closes the top window (WOKEPOET-1039), like Esc.
//
// A window that steps back itself (the loot filter's folders, Craft's undo:
// useMouseNav, CraftWindow) keeps the button: it calls preventDefault(), and
// this only acts once the press has been everywhere. Otherwise the window under
// the pointer closes if it is a panel that hides when you leave the overlay;
// anything else (the price check, the HUD, empty space) goes back to the game,
// as Esc does. Back's press is stopped everywhere so Chromium never steps the
// page back through its history.

import { MOUSE_BACK, MOUSE_FORWARD, mouseNavTaken } from './mouse-nav'

export interface BackWidget { wmId: number | string, wmType: string, wmFlags: string[], wmZorder?: unknown }

export type BackAction = { close: BackWidget['wmId'] } | 'game' | null

/** What a Back press does: close the panel it landed on, else back to the game.
 *  On the rail (the menu) it does nothing: the rail isn't a window. */
export function backAction (under: BackWidget | null, closable: (w: BackWidget) => boolean): BackAction {
  if (under?.wmType === 'menu') return null
  if (under && closable(under)) return { close: under.wmId }
  return 'game'
}

/** A panel that leaves with the overlay, or an exclusive one (Settings): Back
 *  closes it. HUD widgets (invisible-on-blur) and the menu stay. */
export function isBackClosable (w: BackWidget): boolean {
  if (w.wmType === 'menu') return false
  return w.wmZorder === 'exclusive' || w.wmFlags.includes('hide-on-blur')
}

// Presses only reach the overlay while it takes the mouse (open, or the price
// check under the pointer), so every Back that arrives is meant for it.
export function installMouseBack (opts: {
  widgetAt: (target: EventTarget | null) => BackWidget | null
  // A press on a window that isn't shown (only a test can make one): nothing.
  ignore?: (target: EventTarget | null) => boolean
  close: (wmId: BackWidget['wmId']) => void
  toGame: () => void
}) {
  window.addEventListener('mousedown', (e) => {
    if (e.button === MOUSE_BACK || e.button === MOUSE_FORWARD) e.preventDefault()
  })
  window.addEventListener('mouseup', (e) => {
    if (e.button !== MOUSE_BACK) return
    // After every other listener: a window that took Back has prevented it.
    setTimeout(() => {
      if (mouseNavTaken(e) || opts.ignore?.(e.target)) return
      const act = backAction(opts.widgetAt(e.target), isBackClosable)
      if (act === 'game') opts.toGame()
      else if (act) opts.close(act.close)
    }, 0)
  })
}
