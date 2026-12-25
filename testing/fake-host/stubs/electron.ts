// Stand-in for the electron module, enough for main's woke code, the server,
// config store, log watcher, shortcuts and the overlay window (--no-overlay).
import os from 'os'
import path from 'path'
import { EventEmitter } from 'events'
import { PNG } from 'pngjs'
import { game } from '../game'

const userData = () => process.env.WOKE_FAKE_USER_DATA ?? path.join(os.tmpdir(), 'woke-fake-app')

// Things the app asked the OS to do (open a folder, a URL...).
export const shellCalls: Array<{ op: string, target: string }> = []

export const app = Object.assign(new EventEmitter(), {
  getPath (name: string) {
    switch (name) {
      case 'userData': return userData()
      case 'documents': return path.join(userData(), 'Documents')
      case 'home': return path.join(userData(), 'home')
      default: return path.join(userData(), name)
    }
  },
  getVersion: () => '0.0.0-test',
  // Tests run in testing/; the app starts in main/.
  getAppPath: () => path.resolve('../main'),
  getAppMetrics: () => [] as unknown[],
  exit (code?: number) { throw new Error(`app.exit(${code})`) },
  userAgentFallback: 'woke-fake-app',
  requestSingleInstanceLock: () => true,
  isPackaged: false
})

export const shell = {
  async openPath (p: string) { shellCalls.push({ op: 'openPath', target: p }); return '' },
  showItemInFolder (p: string) { shellCalls.push({ op: 'showItemInFolder', target: p }) },
  async openExternal (url: string) { shellCalls.push({ op: 'openExternal', target: url }) },
  // The Recycle Bin: the file just goes.
  async trashItem (p: string) { shellCalls.push({ op: 'trashItem', target: p }); await import('fs').then(fs => fs.promises.rm(p)) }
}

// Crash reports (main/src/woke/crash-reports.ts): never started here.
export const crashReporter = { start () {} }

export const powerMonitor = new EventEmitter()

export const screen = Object.assign(new EventEmitter(), {
  getCursorScreenPoint: () => ({ ...game.cursor }),
  dipToScreenPoint: (p: { x: number, y: number }) => p,
  dipToScreenRect: (_w: unknown, r: unknown) => r,
  getPrimaryDisplay: () => ({ scaleFactor: 1, bounds: game.bounds, workArea: game.bounds })
})

export const clipboard = {
  readText: () => game.clipboard,
  writeText: (text: string) => { game.clipboard = text }
}

// Hotkeys the app registered, so a test can "press" one.
export const registeredShortcuts = new Map<string, () => void>()
export const globalShortcut = {
  register (accel: string, cb: () => void) {
    if (registeredShortcuts.has(accel)) return false
    registeredShortcuts.set(accel, cb)
    return true
  },
  unregister (accel: string) { registeredShortcuts.delete(accel) },
  unregisterAll () { registeredShortcuts.clear() },
  isRegistered: (accel: string) => registeredShortcuts.has(accel)
}

export const dialog = {
  showErrorBox (title: string, content: string) { shellCalls.push({ op: 'errorBox', target: `${title}: ${content}` }) }
}

export const Menu = { buildFromTemplate: () => ({}), setApplicationMenu () {} }
// Only the pathofexile.com sign-in window opens: its login page goes straight
// to the account page, so the app then asks the test's site who is signed in.
// Not signed in there: it closes, as a player giving up would.
export class BrowserWindow extends EventEmitter {
  webContents = Object.assign(new EventEmitter(), { setWindowOpenHandler () {} })
  private closed = false
  constructor (opts: { title?: string }) {
    super()
    if (opts.title !== 'Sign in to pathofexile.com') throw new Error('No windows in the fake app')
  }

  isDestroyed () { return this.closed }
  focus () {}
  close () {
    if (this.closed) return
    this.closed = true
    this.emit('closed')
  }

  async loadURL (url: string) {
    setImmediate(() => { this.webContents.emit('did-navigate', {}, new URL('/', url).href) })
    setTimeout(() => { this.close() }, 500)
  }
}
// Pictures pasted into the overlay (PNG data: URLs), as BGRA like Electron's.
function bgraImage (png: Buffer) {
  const img = PNG.sync.read(png)
  const px = Buffer.from(img.data)
  for (let i = 0; i < px.length; i += 4) { const t = px[i]; px[i] = px[i + 2]; px[i + 2] = t }
  return { getSize: () => ({ width: img.width, height: img.height }), toBitmap: () => px }
}
export const nativeImage = {
  createFromPath: () => ({}),
  createFromDataURL (url: string) {
    const m = /^data:image\/png;base64,(.*)$/.exec(url)
    if (!m) return { getSize: () => ({ width: 0, height: 0 }), toBitmap: () => Buffer.alloc(0) }
    return bgraImage(Buffer.from(m[1], 'base64'))
  },
  // Item icons main downloads (unid-art.ts).
  createFromBuffer (buf: Buffer) {
    return bgraImage(buf)
  }
}
export class Tray {}
// pathofexile.com as main's own requests see it (the stash reader: /my-account
// and get-stash-items). A test sets `reply`; any URL it answers null for has
// no network, as before. Redirects aren't followed, like sessionFetch asks.
export interface SiteReply { status: number, headers?: Record<string, string>, body: string | Uint8Array }
export const site = {
  // body: a POST's body (the PoE 2 trade search), asked once it's sent.
  reply: null as null | ((url: string, body?: string) => SiteReply | null),
  requests: [] as string[]
}
export const net = {
  // net.fetch, answered the same way (item icons for unid-art.ts).
  async fetch (url: string) {
    const r = site.reply?.(url) ?? null
    if (!r) throw new Error('No network in the fake app')
    site.requests.push(url)
    return new Response(typeof r.body === 'string' ? r.body : Buffer.from(r.body), { status: r.status, headers: r.headers })
  },
  request (opts: { url: string, method?: string } | string) {
    const url = typeof opts === 'string' ? opts : opts.url
    const post = typeof opts !== 'string' && opts.method === 'POST'
    // A POST is answered once its body is in (the reply may read it).
    let r = post ? null : site.reply?.(url) ?? null
    if (!post && !r) throw new Error('No network in the fake app')
    if (!post) site.requests.push(url)
    let aborted = false
    let body = ''
    const req = Object.assign(new EventEmitter(), {
      abort () { aborted = true },
      write (chunk: string | Buffer) { body += String(chunk) },
      end () {
        setImmediate(() => {
          if (aborted) return
          if (post) {
            r = site.reply?.(url, body) ?? null
            if (!r) { req.emit('error', new Error('No network in the fake app')); return }
            site.requests.push(url)
          }
          if (!r) return
          if (r.status >= 300 && r.status < 400) {
            req.emit('redirect', r.status, 'GET', r.headers?.location ?? '', r.headers ?? {})
            return
          }
          const res = Object.assign(new EventEmitter(), { statusCode: r.status, headers: r.headers ?? {} })
          req.emit('response', res)
          res.emit('data', typeof r.body === 'string' ? Buffer.from(r.body, 'utf8') : Buffer.from(r.body))
          res.emit('end')
        })
      }
    })
    return req
  }
}
export const session = { defaultSession: { webRequest: { onHeadersReceived () {} }, cookies: Object.assign(new EventEmitter(), { async set () {}, async remove () {}, async flushStore () {} }) } }
export type Rectangle = { x: number, y: number, width: number, height: number }

export default { app, shell, screen, crashReporter, powerMonitor, clipboard, globalShortcut, dialog, Menu, BrowserWindow, nativeImage, Tray, net, session }
