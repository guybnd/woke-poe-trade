// Makes the window the overlay page is drawn in, and gives it that page.
import { BrowserWindow, Menu, shell } from 'electron'
import { OVERLAY_WINDOW_OPTS } from '../../native/overlay-window'
import { appIconFile } from '../woke/app-icon'
import { openWebLink } from '../woke/web-guard'

const RELOAD_TRIES = 20
const RELOAD_AFTER_MS = 1000
const ERR_ABORTED = -3 // A newer load replaced this one: nothing failed.

export function createOverlayWindow (): BrowserWindow {
  const window = new BrowserWindow({
    icon: appIconFile('png'),
    ...OVERLAY_WINDOW_OPTS,
    // Until the game is found and the window laid over it.
    width: 800,
    height: 600,
    webPreferences: {
      allowRunningInsecureContent: false,
      webviewTag: true, // sites open inside the overlay
      spellcheck: false
    }
  })
  // Never seen, but copy, paste and Ctrl+R in the page come from the menu.
  window.setMenu(Menu.buildFromTemplate([
    { role: 'editMenu' },
    { role: 'reload' },
    { role: 'toggleDevTools' }
  ]))
  window.webContents.setWindowOpenHandler(({ url }) => {
    openWebLink((webUrl) => shell.openExternal(webUrl), url)
    return { action: 'deny' }
  })
  return window
}

// With no window (--no-overlay) the page opens in the browser.
export function loadOverlayPage (window: BrowserWindow | undefined, port: number) {
  // Keep `localhost` and the port: what the page saved in the browser belongs to
  // this exact address.
  const url = process.env.VITE_DEV_SERVER_URL || `http://localhost:${port}/index.html`
  if (!window) {
    shell.openExternal(url)
    return
  }
  if (process.env.VITE_DEV_SERVER_URL) keepTrying(window, url)
  window.loadURL(url)
  // A detached DevTools window only when asked for (WOKE_DEVTOOLS=1): on its own it
  // sat over the game. The debug port (127.0.0.1:9333) works without it.
  if (process.env.VITE_DEV_SERVER_URL && process.env.WOKE_DEVTOOLS === '1') {
    window.webContents.openDevTools({ mode: 'detach', activate: false })
  }
}

// Vite may not be answering yet; don't sit on an error page.
function keepTrying (window: BrowserWindow, url: string) {
  let retries = RELOAD_TRIES
  window.webContents.on('did-fail-load', (_e, code, _desc, _url, isMainFrame) => {
    if (!isMainFrame || code === ERR_ABORTED || retries-- <= 0) return
    setTimeout(() => { window.loadURL(url).catch(() => {}) }, RELOAD_AFTER_MS)
  })
}
