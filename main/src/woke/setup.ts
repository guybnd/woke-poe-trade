// First-run setup window: a normal window (not the overlay) that opens by
// itself the first time, so a new player is guided before the game is even
// running. It loads the same page as the overlay with #setup.
import { app, BrowserWindow, dialog, shell } from 'electron'
import fs from 'fs'
import path from 'path'
import type { UpdateInfo } from '../../../ipc/types'
import type { WokeRollbackState, WokeUpdateCheck } from '../../../ipc/woke-ops'
import { appIconFile } from './app-icon'
import { appPrefs, canRestartApp, restartApp, setAppPrefs } from './app-prefs'
import type { AppPrefs } from './app-prefs'
import { findGameLogs } from './game-log-finder'
import { migration } from './user-data'
import { activeGame, gameAfterSetup, isGame, type Game } from './game'
import { registerWokeHandler } from './index'
import { dismissCrashes, noteRendererError, noteUiTrace, openCrashFolder, openReport, pendingCrash } from './crash-reports'
import { openWebLink } from './web-guard'

let win: BrowserWindow | null = null
let port = 0
// The game Finish was pressed on, until the window has gone.
let finished: Game | null = null
let quitting = false

export const isSetupOpen = () => win != null && !win.isDestroyed()

function pageUrl () {
  const base = process.env.VITE_DEV_SERVER_URL || `http://localhost:${port}/index.html`
  return `${base}#setup`
}

export function refreshSetupIcon () {
  if (process.platform !== 'darwin' && win && !win.isDestroyed()) win.setIcon(appIconFile('png'))
}

export function openSetupWindow () {
  if (win && !win.isDestroyed()) {
    if (win.isMinimized()) win.restore()
    win.focus()
    return
  }
  win = new BrowserWindow({
    title: 'Woke PoE Trade · Setup',
    icon: appIconFile('png'),
    width: 820,
    height: 600,
    minWidth: 640,
    minHeight: 480,
    show: false,
    backgroundColor: '#17171b',
    autoHideMenuBar: true,
    webPreferences: { spellcheck: false }
  })
  win.setMenu(null)
  win.webContents.setWindowOpenHandler((details) => {
    openWebLink((url) => shell.openExternal(url), details.url)
    return { action: 'deny' }
  })
  // Keep our title, not the page's.
  win.on('page-title-updated', (e) => e.preventDefault())
  win.once('ready-to-show', () => win?.show())
  win.on('closed', () => {
    win = null
    const next = gameAfterSetup(finished, appPrefs().game)
    finished = null
    if (next && !quitting) restartApp()
  })
  win.loadURL(pageUrl())
  setAppPrefs({ wizardShown: true })
}

// Toolkit setup already done means an existing player: no window.
function configSaysSetupDone (): boolean {
  try {
    const raw = fs.readFileSync(path.join(app.getPath('userData'), 'apt-data', 'config.json'), 'utf8')
    return (JSON.parse(raw) as { woke?: { setupDone?: boolean } }).woke?.setupDone === true
  } catch {
    return false
  }
}

// Read before the overlay loads, so the tray opens on the saved pick.
export function savedAppIcon (): unknown {
  try {
    const raw = fs.readFileSync(path.join(app.getPath('userData'), 'apt-data', 'config.json'), 'utf8')
    return (JSON.parse(raw) as { appIcon?: unknown }).appIcon
  } catch {
    return undefined
  }
}

function canStartWithWindows () {
  return app.isPackaged && process.platform === 'win32' && !process.env.PORTABLE_EXECUTABLE_DIR
}

const GPU_AT_START = appPrefs().gpuDrawing

function prefsView () {
  return {
    ...appPrefs(),
    // What this run started with; gpuDrawing is what the next start uses.
    gpuDrawingNow: GPU_AT_START,
    // The game this start is for; game is what the next start uses.
    gameNow: activeGame(),
    canRestart: canRestartApp(),
    openAtLogin: canStartWithWindows() ? app.getLoginItemSettings().openAtLogin : false,
    canOpenAtLogin: canStartWithWindows(),
    canAutoUpdate: app.isPackaged && !process.env.PORTABLE_EXECUTABLE_DIR,
    version: app.getVersion(),
    platform: process.platform,
    migration
  }
}

// What the pages ask of an updater. The old app's own went with it; the page
// tests bring a stand-in (testing/fake-host/app.ts).
export interface AppUpdater {
  readonly info: UpdateInfo
  setAutoDownload: (on: boolean) => void
  refreshDownloaded: () => void
  checkNow: () => Promise<WokeUpdateCheck>
  rollbackState: () => Promise<WokeRollbackState>
  startRollback: () => WokeRollbackState
  cancelRollback: () => WokeRollbackState
  undoSkip: () => WokeRollbackState
}

export function initSetup (appUpdater: AppUpdater) {
  app.on('before-quit', () => { quitting = true })
  // The setup window's Game step asks for each game's logs ({ game }).
  // quick: only where the PC says the game is (no drive sweep).
  registerWokeHandler('setup-game-logs', async (args: { game?: unknown, quick?: unknown } | null | undefined) =>
    await findGameLogs({ ...(isGame(args?.game) ? { game: args.game } : {}), quick: args?.quick === true }))
  registerWokeHandler('setup-browse-log', async () => {
    const opts: Electron.OpenDialogOptions = {
      title: 'Find Client.txt (in the game folder, under logs)',
      properties: ['openFile'],
      filters: [{ name: 'Client.txt', extensions: ['txt'] }]
    }
    const res = win ? await dialog.showOpenDialog(win, opts) : await dialog.showOpenDialog(opts)
    return res.canceled ? null : res.filePaths[0] ?? null
  })
  registerWokeHandler('setup-prefs', async () => prefsView())
  // main.ts only turns the graphics card off outside macOS.
  registerWokeHandler('draw-mode', async () => ({ gpu: process.platform === 'darwin' || GPU_AT_START }))
  registerWokeHandler('setup-prefs-set', async (patch: Partial<AppPrefs> & { openAtLogin?: boolean }) => {
    // The stash reader switches only through personal-set, which starts and
    // stops it too. Starting as admin only from its own popup and the tray.
    const { experimental: _e, stashReader: _s, stashReaderChosen: _sc, stashSignedIn: _si, poe2StashSync: _p, poe2StashExclude: _x, poe2StashExcludeChosen: _xc, alwaysAdmin: _a, lastGame: _l, ...rest } = patch ?? {}
    setAppPrefs(rest)
    if (typeof patch.autoUpdate === 'boolean') appUpdater.setAutoDownload(patch.autoUpdate)
    if (typeof patch.updateWhilePlaying === 'boolean') appUpdater.refreshDownloaded()
    if (typeof patch.openAtLogin === 'boolean' && canStartWithWindows()) {
      app.setLoginItemSettings({ openAtLogin: patch.openAtLogin })
    }
    return prefsView()
  })
  registerWokeHandler('setup-open', async () => { openSetupWindow(); return true })
  registerWokeHandler('app-restart', async () => { restartApp(); return true })
  registerWokeHandler('update-check', async () => await appUpdater.checkNow())
  // Going back to the previous release (Settings › About).
  registerWokeHandler('rollback-state', async () => await appUpdater.rollbackState())
  registerWokeHandler('rollback-start', async () => appUpdater.startRollback())
  registerWokeHandler('rollback-cancel', async () => appUpdater.cancelRollback())
  registerWokeHandler('rollback-undo-skip', async () => appUpdater.undoSkip())
  registerWokeHandler('setup-finish', async (args: { game?: unknown } | null | undefined) => {
    // The game setup was for. When the app runs for the other one it starts
    // again once the window closes; lastGame has Automatic pick it too.
    finished = isGame(args?.game) ? args.game : activeGame()
    setAppPrefs({ wizardShown: true, lastGame: finished })
    // Let the reply reach the page before it goes away.
    setTimeout(() => { if (win && !win.isDestroyed()) win.close() }, 50)
    return true
  })

  registerWokeHandler('crash-pending', async () => pendingCrash())
  registerWokeHandler('crash-dismiss', async () => { dismissCrashes(); return true })
  registerWokeHandler('crash-report', async (args: { id?: string | null, context?: string, names?: string[] }) => {
    const names = Array.isArray(args?.names) ? args.names.filter(n => typeof n === 'string') : []
    await openReport(args?.id ?? null, args?.context, names)
    return true
  })
  registerWokeHandler('crash-folder', async () => { await openCrashFolder(); return true })
  registerWokeHandler('renderer-error', async (args: { text: string }) => {
    if (typeof args?.text === 'string') noteRendererError(args.text)
    return true
  })
  registerWokeHandler('ui-trace', async (args: { text: string }) => {
    if (typeof args?.text === 'string') noteUiTrace(args.text)
    return true
  })
}

// Once the page server is up.
export function maybeOpenSetup (serverPort: number) {
  port = serverPort
  const forced = process.argv.includes('--setup')
  if (forced || (!appPrefs().wizardShown && !configSaysSetupDone())) {
    openSetupWindow()
  }
}
