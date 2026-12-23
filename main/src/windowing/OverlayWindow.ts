// The overlay over the game, and who has the clicks and the keyboard: the game,
// the overlay (open), or one dock icon or card while the overlay stays closed.
// The window is made in overlay-window-create.ts, its keys are in overlay-keys.ts.
import { screen } from 'electron'
import type { BrowserWindow, Point } from 'electron'
import { OverlayController } from '../../native/overlay-window'
import type { ServerEvents } from '../server'
import type { Logger } from '../RemoteLogger'
import type { GameWindow } from './GameWindow'
import { appIconFile } from '../woke/app-icon'
import { showNeedsAdmin } from '../woke/run-as-admin'
import { SnipHold } from './snip-hold'
import { startForegroundWatch } from './foreground-watch'
import { noteOverlayUse } from '../woke/overlay-use'
import { createOverlayWindow, loadOverlayPage } from './overlay-window-create'
import { OverlayKeys } from './overlay-keys'

// The failsafe: while the window takes clicks for a dock icon or card, check the
// cursor this often, and give the clicks back to the game once it has been off
// every clickable zone this long. It only runs in that state, never in a map.
export const WATCH_MS = 500
export const RELEASE_AFTER_MS = 1500

export class OverlayWindow {
  // The window has the clicks and the keyboard, for the open overlay or a card.
  public isInteractable = false
  // The page used last is the overlay's, not one in a browser tab.
  public wasUsedRecently = true
  // Interactable only so a hover card can be clicked: the overlay itself stays
  // closed, so the renderer isn't told about it (see assertCardActive).
  public isCardActive = false
  // Taking clicks over a dock icon or card, with the game still focused.
  public isMouseTaken = false
  // The game got focus: the hover tracker takes the mouse again if it's resting
  // on an icon, so the next click doesn't need the mouse to move first.
  public onGameActive?: () => void
  // Is this point (DIP) over a dock icon or card that takes clicks?
  // Set by the hover tracker, for the failsafe.
  public isOverClickZone: (p: Point) => boolean = () => false
  // The rescue hotkey forced click-through: zones may be stale, so forget them.
  public onRescue?: () => void
  // For the log when the failsafe or the hotkey steps in: the zones, the hook.
  public describeZones: () => string = () => 'no hover tracker'
  // A mouse button is held (a drag): the failsafe waits for it to come up.
  public isButtonHeld: () => boolean = () => false
  // The overlay page loaded again (a reload): what it registered is gone.
  public onPageReload?: () => void
  // Whether the window lets clicks through to the game, as last set.
  private clickThrough = true
  private lastState = ''
  private why = ''
  private watchTimer?: NodeJS.Timeout
  private offZoneSince = 0
  // Keeps the overlay on screen for a screen snip (snip-hold.ts).
  private snipHold?: SnipHold
  // The overlay key was pressed: the next focus-change says so.
  private byKey = false
  private readonly window?: BrowserWindow // none with --no-overlay
  private readonly keys: OverlayKeys

  constructor (
    private readonly server: ServerEvents,
    private readonly logger: Logger,
    private readonly poeWindow: GameWindow
  ) {
    this.keys = new OverlayKeys({
      toGame: () => { this.assertGameActive() },
      toggle: () => { this.toggleActiveState() },
      panel: (key) => {
        this.server.sendEventTo('broadcast', { name: 'MAIN->OVERLAY::woke-panel-key', payload: { key } })
      }
    })

    this.server.onEventAnyClient('OVERLAY->MAIN::focus-game', () => { this.assertGameActive() })
    this.server.onEventAnyClient('OVERLAY->MAIN::woke-panel-keys', ({ keys }) => { this.keys.setPanelKeys(keys) })
    this.server.onEventAnyClient('CLIENT->MAIN::used-recently', ({ isOverlay }) => { this.wasUsedRecently = isOverlay })
    this.poeWindow.on('active-change', this.onActiveChange)
    this.poeWindow.onAttach(this.onAttach)
    // The library goes click-through whenever the game gets focus, which can
    // arrive just after the mouse moved onto an icon.
    OverlayController.events.on('focus', () => {
      if (this.isMouseTaken) this.setClickThrough(false, 'game focus, mouse still taken')
    })

    if (process.argv.includes('--no-overlay')) return
    this.window = createOverlayWindow()
    this.adoptWindow(this.window)
    this.holdHideForSnips(this.window)
    this.followPage(this.window)
  }

  loadAppPage (port: number) { loadOverlayPage(this.window, port) }

  // The title only counts the first time (GameWindow.attach).
  updateOpts (overlayKey: string, windowTitle: string) {
    this.keys.overlayKey = overlayKey
    this.poeWindow.attach(this.window, windowTitle)
  }

  // The player picked another icon.
  refreshIcon () {
    if (process.platform !== 'darwin') this.window?.setIcon(appIconFile('png'))
  }

  get isGameActive () { return this.poeWindow.isActive }

  get isFocused () { return this.window?.isFocused() ?? true }

  // ---- who has the clicks and the keyboard ----

  // The mouse is over a dock icon or card: the window takes clicks while the
  // game keeps focus, so keys still reach the game.
  takeMouse = () => {
    if (this.isMouseTaken || this.isInteractable || !this.isGameActive) return
    this.isMouseTaken = true
    noteOverlayUse()
    this.setClickThrough(false, 'mouse over a dock zone')
  }

  giveMouse = (why = 'mouse left the dock zones') => {
    if (!this.isMouseTaken) return
    this.isMouseTaken = false
    if (!this.isInteractable) this.setClickThrough(true, why)
    else this.noteState(why)
  }

  assertOverlayActive = () => {
    noteOverlayUse()
    this.why = 'overlay opened'
    this.isMouseTaken = false
    if (this.isCardActive) {
      // The window already has focus, so only the renderer has to find out.
      this.isCardActive = false
      this.sendFocusChange(false)
    } else if (!this.isInteractable) {
      this.takeFocus()
    }
    this.noteState('overlay opened')
  }

  // A dock icon or card was clicked: the window takes focus too, without opening
  // the overlay: other widgets, the widget menu and the dimmed background stay away.
  assertCardActive = () => {
    noteOverlayUse()
    this.why = 'dock card clicked'
    if (!this.isInteractable) {
      this.isMouseTaken = false
      this.isCardActive = true
      this.takeFocus()
    }
    this.noteState('dock card clicked')
  }

  // The mouse left a clicked dock icon or card. If you tabbed to another program
  // in the meantime, the game mustn't jump back in front of it.
  releaseCard = (why = 'mouse left the dock card') => {
    if (!this.isCardActive) return
    if (!this.window || this.window.isFocused() || OverlayController.targetHasFocus) {
      this.assertGameActive(why)
    } else {
      this.isCardActive = false
      this.isInteractable = false
      this.setClickThrough(true, why)
    }
  }

  assertGameActive = (why: unknown = 'back to the game') => {
    this.why = typeof why === 'string' ? why : 'back to the game'
    if (this.isInteractable) {
      this.isCardActive = false
      this.isInteractable = false
      OverlayController.focusTarget()
      this.mirrorLibrary(true)
      this.poeWindow.isActive = true
    }
    this.noteState(this.why)
  }

  // The overlay key. A clicked card isn't the open overlay, so the key opens it.
  toggleActiveState = () => {
    this.byKey = true
    if (this.isInteractable && !this.isCardActive) this.assertGameActive()
    else this.assertOverlayActive()
  }

  // The rescue hotkey. Whatever state the window is in, clicks go back to
  // the game, and the hover zones are sent again from scratch.
  forceClickThrough = (why = 'rescue hotkey') => {
    this.logger.write(`warn [Overlay] Forcing click-through (${why}); state was ${this.describeState()}; ${this.describeZones()}`)
    this.isMouseTaken = false
    // Pull the game in front only if it or the overlay is: the key also works
    // from another program, which mustn't lose focus to the game.
    if (this.isInteractable && (this.isFocused || OverlayController.targetHasFocus)) {
      this.assertGameActive(why)
    } else {
      this.isCardActive = false
      this.isInteractable = false
    }
    this.setClickThrough(true, why)
    this.onRescue?.()
  }

  // The order counts: marking the game inactive tells the page, which has to
  // hear the new state.
  private takeFocus () {
    this.isInteractable = true
    OverlayController.activateOverlay()
    this.mirrorLibrary(false)
    this.poeWindow.isActive = false
  }

  // Said by us above, or by Windows: the player clicked the game, or another
  // program came in front.
  private readonly onActiveChange = (isActive: boolean) => {
    if (!isActive) this.giveMouse('game lost focus')
    if (isActive) {
      this.isCardActive = false
      this.isInteractable = false
    }
    this.noteState(isActive ? 'game focused' : 'game lost focus')
    this.sendFocusChange(isActive)
    if (isActive) this.onGameActive?.()
  }

  private sendFocusChange (game: boolean) {
    this.server.sendEventTo('broadcast', {
      name: 'MAIN->OVERLAY::focus-change',
      payload: {
        game,
        overlay: this.isInteractable && !this.isCardActive,
        usingHotkey: this.byKey
      }
    })
    this.byKey = false
  }

  private readonly onAttach = (hasAccess: boolean | undefined) => {
    // Only a plain no: undefined means the system can't tell.
    if (hasAccess === false) {
      this.logger.write('error [Overlay] PoE is running with administrator rights')
      // Offers to restart as admin (run-as-admin.ts).
      showNeedsAdmin()
    } else {
      this.server.sendEventTo('broadcast', { name: 'MAIN->OVERLAY::overlay-attached', payload: undefined })
    }
  }

  // ---- the window ----

  private followPage (window: BrowserWindow) {
    // Nothing asked for focus, so Windows gave it for a click on an icon or card.
    window.on('focus', () => {
      if (!this.isInteractable) this.assertCardActive()
    })
    this.keys.watch(window.webContents)
    // A reload takes any open panel with it, without it saying so, and
    // its hover zones (the tracker drops them through onPageReload).
    window.webContents.on('did-navigate', () => {
      this.keys.setPanelKeys([])
      this.onPageReload?.()
    })
    // A crashed page can't let go of the mouse it had taken.
    window.webContents.on('render-process-gone', () => {
      this.forceClickThrough('overlay page crashed')
    })
  }

  // Every way the window starts or stops taking clicks goes through here,
  // the library's own calls included (adoptWindow), so the log has them all.
  private setClickThrough (ignore: boolean, why: string) {
    this.why = why
    if (this.window) {
      this.window.setIgnoreMouseEvents(ignore)
    } else {
      this.clickThrough = ignore
      this.noteState(why)
    }
  }

  // With no window (tests), do what the library does to the window's clicks.
  private mirrorLibrary (ignore: boolean) {
    if (!this.window) this.clickThrough = ignore
  }

  private adoptWindow (window: Pick<BrowserWindow, 'setIgnoreMouseEvents'>) {
    const set = window.setIgnoreMouseEvents.bind(window)
    window.setIgnoreMouseEvents = (ignore: boolean, options?: Electron.IgnoreMouseEventsOptions) => {
      this.clickThrough = ignore
      set(ignore, options)
      this.noteState(this.why || 'focus change')
    }
  }

  // The library hides the window itself when the game loses focus; a screen
  // snip takes focus too, and must still see the overlay.
  private holdHideForSnips (window: BrowserWindow) {
    const hide = window.hide.bind(window)
    const snipHold = new SnipHold(
      () => { if (!window.isDestroyed()) hide() },
      // A closed window has nothing left to hide.
      () => window.isDestroyed() || this.poeWindow.hasFocus || window.isFocused(),
      (m) => this.logger.write(m),
      startForegroundWatch
    )
    window.hide = () => { if (!snipHold.holdHide()) hide() }
    OverlayController.events.on('focus', () => { snipHold.cancel() })
    this.snipHold = snipHold
  }

  // Win+Shift+S or Print Screen was pressed. Only the game's or the overlay's
  // own hide can need holding, so a snip from another program starts nothing.
  armSnipHold = () => {
    if (this.poeWindow.hasFocus || this.isFocused) this.snipHold?.arm()
  }

  // ---- the log and the failsafe ----

  private describeState () {
    const onOff = (b: boolean) => b ? 'on' : 'off'
    return `overlay=${onOff(this.isInteractable && !this.isCardActive)} card=${onOff(this.isCardActive)} mouseTaken=${onOff(this.isMouseTaken)} clickThrough=${onOff(this.clickThrough)}`
  }

  // Log a change of state, once, with why; and run the failsafe while it's needed.
  private noteState (why: string) {
    const state = this.describeState()
    if (state !== this.lastState) {
      this.lastState = state
      this.logger.write(`info [Overlay] ${state} (${why})`)
    }
    this.why = ''
    this.armFailsafe()
  }

  // Taking clicks without the overlay open is meant to last only while the
  // cursor is on a dock icon or card. The hover tracker ends it when the mouse
  // leaves, but only if the mouse hook still reports moves: Windows drops a hook
  // that answers too slowly, and a focus change can arrive with no zone at all.
  private armFailsafe () {
    const overlayOpen = this.isInteractable && !this.isCardActive
    const needed = !this.clickThrough && !overlayOpen
    if (needed && !this.watchTimer) {
      this.offZoneSince = 0
      this.watchTimer = setInterval(this.checkCursor, WATCH_MS)
    } else if (!needed && this.watchTimer) {
      clearInterval(this.watchTimer)
      this.watchTimer = undefined
    }
  }

  private readonly checkCursor = () => {
    // A drag (a slider, a resize grip) can leave the zone it started on: let go
    // only once the button is up.
    if (this.isButtonHeld() || this.isOverClickZone(screen.getCursorScreenPoint())) {
      this.offZoneSince = 0
      return
    }
    const now = Date.now()
    if (!this.offZoneSince) {
      this.offZoneSince = now
      return
    }
    if (now - this.offZoneSince < RELEASE_AFTER_MS) return
    const why = 'failsafe: cursor off every dock zone'
    this.logger.write(`warn [Overlay] Giving clicks back to the game (${why}); state was ${this.describeState()}; ${this.describeZones()}`)
    this.giveMouse(why)
    this.releaseCard(why)
    // Neither of those applied (focus arrived with no card): let clicks through anyway.
    if (!this.clickThrough && !(this.isInteractable && !this.isCardActive)) {
      this.setClickThrough(true, why)
    }
  }
}
