// Keys pressed while the overlay has the focus. The game's hotkeys are off then,
// so the overlay's own window has to notice the ones that lead back to the game.
import type { Input, WebContents } from 'electron'
import { hotkeyToString } from '../../../ipc/KeyToCode'

interface KeyActions {
  toGame: () => void
  toggle: () => void
  // A key an open panel asked for.
  panel: (key: string) => void
}

const BACK_TO_GAME = new Set(['Escape', 'Ctrl + W'])

export class OverlayKeys {
  // The key that opens and closes the overlay, as the settings write it. The
  // default counts until they arrive.
  overlayKey = 'Shift + Space'
  // Keys an open panel handles while the overlay has focus.
  private panelKeys = new Set<string>()

  constructor (private readonly actions: KeyActions) {}

  setPanelKeys (keys: string[]) { this.panelKeys = new Set(keys) }

  // The page, and any site shown inside it: a webview gets its keys itself.
  watch (page: WebContents) {
    page.on('before-input-event', this.onInput)
    page.on('did-attach-webview', (_e, site) => { site.on('before-input-event', this.onInput) })
  }

  private readonly onInput = (e: Electron.Event, input: Input) => {
    if (input.type !== 'keyDown') return
    const key = spell(input)

    if (BACK_TO_GAME.has(key)) {
      this.takeOver(e, this.actions.toGame)
    } else if (key === this.overlayKey) {
      this.takeOver(e, this.actions.toggle)
    } else if (this.panelKeys.has(key)) {
      e.preventDefault()
      if (!input.isAutoRepeat) this.actions.panel(key)
    }
  }

  // The page never sees the key, and the focus moves only once this key event
  // is done with.
  private takeOver (e: Electron.Event, action: () => void) {
    e.preventDefault()
    process.nextTick(() => { action() })
  }
}

// As the settings write a hotkey: 'KeyW' with Ctrl is 'Ctrl + W'.
function spell ({ code, control, shift, alt }: Input): string {
  return hotkeyToString([code.replace(/^(Key|Digit)/, '')], control, shift, alt)
}
