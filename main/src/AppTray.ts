// The icon by the clock and its menu: what the app is doing, and what a player
// needs when the overlay itself can't be reached.
import path from 'path'
import { app, dialog, Menu, nativeImage, shell, Tray, type MenuItemConstructorOptions } from 'electron'
import type { ServerEvents } from './server'
import { appIconFile } from './woke/app-icon'
import { appPrefs, canRestartApp, onAppPrefsChange, restartApp, setAppPrefs } from './woke/app-prefs'
import { canOffer, knownRights, probeRights, restartAsAdmin } from './woke/run-as-admin'

// The overlay can't be seen until it's attached, so the tray says.
export type TrayStatus = 'waiting' | 'attached' | 'needs-admin'
export const DEFAULT_OVERLAY_KEY = 'Shift + Space'

// The longest tooltip Windows takes.
const MAX_TIP = 127

export class AppTray {
  /** Where the page is; known once the server has started. */
  serverPort = 0

  private readonly tray: Tray
  private _overlayKey = DEFAULT_OVERLAY_KEY
  private status: TrayStatus = 'waiting'

  // A way back when the overlay key doesn't work.
  onResetOverlayKey?: () => void
  // Opens the first-run setup window.
  onRunSetup?: () => void
  // "Go back to X" (AppUpdater.trayRollbackItem).
  rollbackItem?: () => { label: string, click: () => void } | null

  constructor (server: ServerEvents) {
    this.tray = new Tray(this.loadImage())
    this.rebuildMenu()
    onAppPrefsChange(() => { this.rebuildMenu() })
    // The page's own Quit.
    server.onEventAnyClient('CLIENT->MAIN::user-action', ({ action }) => {
      if (action === 'quit') app.quit()
    })
  }

  // ---------- What it says ----------

  get overlayKey () { return this._overlayKey }
  set overlayKey (key: string) {
    if (key === this._overlayKey) return
    this._overlayKey = key
    this.rebuildMenu()
  }

  setStatus (status: TrayStatus) {
    if (status === this.status) return
    this.status = status
    this.rebuildMenu()
    // The admin items need to know if this account can elevate.
    if (status === 'needs-admin') void probeRights().then(() => { this.rebuildMenu() })
  }

  private statusText () {
    if (this.status === 'attached') return `Attached: press ${this._overlayKey} in game`
    if (this.status === 'needs-admin') return 'PoE runs as admin: restart this app as admin'
    return 'Waiting for Path of Exile'
  }

  // A dev copy says so, to tell it apart from the installed app.
  private tip () {
    return process.env.VITE_DEV_SERVER_URL
      ? `Woke PoE Trade DEV (${process.env.WOKE_DEV_BRANCH ?? 'no launcher'})`
      : `Woke PoE Trade v${app.getVersion()}: ${this.statusText()}`
  }

  notify (title: string, content: string) {
    if (process.platform !== 'win32') return
    this.tray.displayBalloon({ iconType: 'info', title, content })
  }

  // A second launch quits at once; say why, or it just looks broken.
  notifyAlreadyRunning () {
    this.notify('Woke PoE Trade is already running', `It's in the tray. Press ${this.overlayKey} in game to open it.`)
  }

  // ---------- The icon ----------

  private loadImage () {
    const image = nativeImage.createFromPath(appIconFile(process.platform === 'win32' ? 'ico' : 'png'))
    // The size a Mac's menu bar asks for; the others scale it themselves.
    return process.platform === 'darwin' ? image.resize({ width: 22, height: 22 }) : image
  }

  // The player picked another icon.
  refreshIcon () {
    const image = this.loadImage()
    if (!image.isEmpty()) this.tray.setImage(image)
  }

  // ---------- The menu ----------

  rebuildMenu () {
    this.tray.setToolTip(this.tip().slice(0, MAX_TIP))
    this.tray.setContextMenu(Menu.buildFromTemplate([
      { label: this.statusText(), enabled: false },
      ...this.adminItems(),
      { type: 'separator' },
      ...this.overlayItems(),
      { type: 'separator' },
      ...this.appItems()
    ]))
  }

  // Only for a player whose game runs as admin, or who already chose
  // to start as admin (so they can turn it off again).
  private adminItems (): MenuItemConstructorOptions[] {
    const needs = this.status === 'needs-admin'
    if (!needs && !appPrefs().alwaysAdmin) return []
    const offer = canOffer(knownRights())
    if (!offer && !appPrefs().alwaysAdmin) return []
    return [
      ...(needs && offer ? [{ label: 'Restart as admin', click: () => { void restartAsAdmin() } }] : []),
      {
        label: 'Always start as admin',
        type: 'checkbox' as const,
        checked: appPrefs().alwaysAdmin,
        click: () => { setAppPrefs({ alwaysAdmin: !appPrefs().alwaysAdmin }) }
      }
    ]
  }

  private overlayItems (): MenuItemConstructorOptions[] {
    return [
      // Settings live in the overlay, so this only says how to get there.
      {
        label: 'Settings/League',
        click: () => {
          void dialog.showMessageBox({
            title: 'Settings',
            message: `Open Path of Exile and press "${this._overlayKey}". Click on the button with cog icon there.`
          })
        }
      },
      {
        label: 'Open in Browser',
        click: () => { void shell.openExternal(`http://localhost:${this.serverPort}`) }
      },
      {
        label: `Reset overlay key to ${DEFAULT_OVERLAY_KEY}`,
        click: () => { this.onResetOverlayKey?.() }
      },
      {
        label: 'Run setup again',
        click: () => { this.onRunSetup?.() }
      }
    ]
  }

  private appItems (): MenuItemConstructorOptions[] {
    const rollback = this.rollbackItem?.()
    return [
      // Also here, because a black overlay (see app-prefs gpuDrawing)
      // can't be used to switch it back.
      {
        label: 'Draw with the graphics card (restarts)',
        type: 'checkbox',
        checked: appPrefs().gpuDrawing,
        click: () => {
          setAppPrefs({ gpuDrawing: !appPrefs().gpuDrawing })
          if (canRestartApp()) restartApp()
        }
      },
      ...(rollback ? [rollback] : []),
      {
        label: 'Open config folder',
        click: () => { void shell.openPath(path.join(app.getPath('userData'), 'apt-data')) }
      },
      {
        label: 'Quit',
        click: () => { app.quit() }
      }
    ]
  }
}
