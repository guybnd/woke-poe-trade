// The fakes behind the pinned tests: a clipboard, the keyboard and mouse hook,
// the overlay library, windows and hotkeys. All write to one log, in order and
// with the time since start(), so a test pins what happened when.
//
// Kept on globalThis: a test that loads main's modules afresh
// (vi.resetModules) still talks to the same world.
import { EventEmitter } from 'events'
import keys from '../../fixtures/own-main/uiohook-keys.json'

const keyName = (code: unknown) => Object.entries(keys).find(([, v]) => v === code)?.[0] ?? `#${String(code)}`
// The filler Linux needs in place of an empty clipboard may be named anything,
// but must be new each time.
const short = (text: string) => {
  const filler = /^\w*?_(\d{13})$/.exec(text)
  if (filler) return `(filler ${filler[1]})`
  const line = text.split(/\r?\n/, 1)[0]
  return JSON.stringify(line.length < text.length ? `${line}... (${text.length})` : line)
}

type Image = { image: string, isEmpty: () => boolean }

function create () {
  const log: string[] = []
  let t0 = Date.now()
  const rec = (line: string) => { log.push(`${String(Date.now() - t0).padStart(4)} ${line}`) }
  const json = (v: unknown) => JSON.stringify(v, (_k, x) => x === undefined ? '(undefined)' : typeof x === 'function' ? '(function)' : x)

  const clip = { text: '', image: null as null | string, formats: null as null | string[] }
  const clipboard = {
    readText () { rec(`clipboard read ${short(clip.text)}`); return clip.text },
    writeText (text: string) { rec(`clipboard write ${short(text)}`); clip.text = text; clip.image = null },
    availableFormats () { rec('clipboard formats'); return clip.formats ?? (clip.image != null ? ['image/png'] : ['text/plain']) },
    readImage (): Image { rec('clipboard read image'); const image = clip.image ?? ''; return { image, isEmpty: () => image === '' } },
    writeImage (i: Image) { rec(`clipboard write image ${i.image}`); clip.image = i.image; clip.text = '' }
  }

  const hook = Object.assign(new EventEmitter(), {
    failStart: 0,
    start () { rec('hook start'); if (hook.failStart > 0) { hook.failStart--; throw new Error('no hook') } },
    stop () { rec('hook stop') },
    keyTap (key: number, mods: number[] = []) { rec(`tap ${[...mods, key].map(keyName).join('+')}`) },
    keyToggle (key: number, to: string) { rec(`${to} ${keyName(key)}`) }
  })

  const hotkeys = new Map<string, () => void>()
  const taken = new Set<string>()
  const globalShortcut = {
    register (accel: string, cb: () => void) {
      const ok = !taken.has(accel) && !hotkeys.has(accel)
      rec(`hotkey register ${accel}${ok ? '' : ' (refused)'}`)
      if (ok) hotkeys.set(accel, cb)
      return ok
    },
    unregister (accel: string) { rec(`hotkey unregister ${accel}`); hotkeys.delete(accel) },
    unregisterAll () { rec('hotkey unregister all'); hotkeys.clear() },
    isRegistered: (accel: string) => hotkeys.has(accel)
  }

  // The overlay library: what it does to the window comes before the app's own
  // listeners, as in the real one.
  const lib = { bounds: { x: 0, y: 0, width: 1920, height: 1080 }, focused: false, window: null as null | FakeWindow, next: null as null | string }
  const events = new EventEmitter()
  const libraryListeners = () => {
    events.on('attach', () => { lib.focused = true; lib.window?.setIgnoreMouseEvents(true) })
    events.on('detach', () => { lib.focused = false; lib.window?.hide() })
    events.on('blur', () => { lib.focused = false; if (lib.window && lib.next !== 'overlay' && !lib.window.isFocused()) lib.window.hide() })
    events.on('focus', () => { lib.next = null; lib.focused = true; lib.window?.setIgnoreMouseEvents(true) })
  }
  const OverlayController = {
    events,
    get targetBounds () { return lib.bounds },
    get targetHasFocus () { return lib.focused },
    attachByTitle (window: FakeWindow | undefined, title: string, opts: unknown) {
      rec(`library attachByTitle ${window ? 'window' : 'no window'} ${json(title)} ${json(opts)}`)
      lib.window = window ?? null
    },
    activateOverlay () { rec('library activateOverlay'); lib.next = 'overlay'; lib.window?.setIgnoreMouseEvents(false) },
    focusTarget () { rec('library focusTarget'); lib.next = 'target'; lib.window?.setIgnoreMouseEvents(true) },
    screenshot () { rec('library screenshot'); return Buffer.from('shot') }
  }

  class FakeWindow extends EventEmitter {
    static getFocusedWindow () { return null }
    focused = false
    destroyed = false
    webContents = Object.assign(new EventEmitter(), {
      openHandler: null as null | ((d: { url: string }) => unknown),
      setWindowOpenHandler (fn: (d: { url: string }) => unknown) { this.openHandler = fn },
      openDevTools (o: unknown) { rec(`window openDevTools ${json(o)}`) }
    })
    constructor (opts: Record<string, unknown>) {
      super()
      rec(`window new ${json({ ...opts, icon: typeof opts.icon })}`)
      world.window = this
    }
    setIgnoreMouseEvents (ignore: boolean) { rec(`window clicks ${ignore ? 'through' : 'taken'}`) }
    hide () { rec('window hide') }
    isFocused () { return this.focused }
    isDestroyed () { return this.destroyed }
    setMenu (m: unknown) { rec(`window menu ${json(m)}`) }
    setIcon () { rec('window icon') }
    async loadURL (url: string) { rec(`window load ${url}`) }
  }

  const server = {
    handlers: new EventEmitter(),
    onEventAnyClient (name: string, fn: (p: never) => void) { server.handlers.on(name, fn) },
    sendEventTo (to: string, e: { name: string, payload: { clipboard?: string } | undefined }) {
      const payload = e.payload?.clipboard != null ? { ...e.payload, clipboard: short(e.payload.clipboard) } : e.payload
      rec(`send ${to} ${e.name} ${json(payload)}`)
    },
    // What the page sends.
    page (name: string, payload?: unknown) { server.handlers.emit(name, payload) }
  }
  const logger = { history: '', write (m: string) { rec(`log ${m}`) } }

  const world = {
    log, rec, json, clip, clipboard, hook, hotkeys, taken, globalShortcut, lib, OverlayController, FakeWindow, server, logger,
    window: null as null | FakeWindow,
    cursor: { x: 0, y: 0 },
    scale: 1,
    keys,
    baseListeners: {} as Record<string, Array<(...a: unknown[]) => void>>,
    // Listeners the modules added when they loaded stay; a test's own go.
    keepHookListeners () {
      for (const name of hook.eventNames()) world.baseListeners[String(name)] = hook.listeners(name) as Array<(...a: unknown[]) => void>
    },
    start () {
      t0 = Date.now()
      log.length = 0
      Object.assign(clip, { text: '', image: null, formats: null })
      hook.removeAllListeners()
      for (const [name, fns] of Object.entries(world.baseListeners)) for (const fn of fns) hook.on(name, fn)
      hook.failStart = 0
      hotkeys.clear()
      taken.clear()
      server.handlers.removeAllListeners()
      events.removeAllListeners()
      libraryListeners()
      Object.assign(lib, { bounds: { x: 0, y: 0, width: 1920, height: 1080 }, focused: false, window: null, next: null })
      world.window = null
      world.cursor = { x: 0, y: 0 }
      world.scale = 1
    },
    // The log so far, and an empty one for the next step.
    take () { return log.splice(0) },
    left: () => clip.image != null ? `picture ${clip.image}` : short(clip.text)
  }
  return world
}

type World = ReturnType<typeof create>
const shared = globalThis as unknown as { __ownWorld?: World }
export const W: World = shared.__ownWorld ??= create()

export const uiohookModule = { uIOhook: W.hook, UiohookKey: keys }
export const overlayModule = { OverlayController: W.OverlayController, OVERLAY_WINDOW_OPTS: { fromLibrary: true } }
export const electronParts = {
  clipboard: W.clipboard,
  globalShortcut: W.globalShortcut,
  BrowserWindow: W.FakeWindow,
  Menu: { buildFromTemplate: (t: unknown) => t },
  shell: {
    async openExternal (url: string) { W.rec(`open in browser ${url}`) },
    async openPath (p: string) { W.rec(`open folder ${p.replace(/\\/g, '/')}`); return '' }
  },
  screen: Object.assign(new EventEmitter(), {
    getCursorScreenPoint: () => ({ ...W.cursor }),
    dipToScreenPoint: (p: { x: number, y: number }) => ({ x: p.x * W.scale, y: p.y * W.scale }),
    dipToScreenRect (_w: unknown, r: Record<string, number>) {
      if (Object.values(r).some(v => !Number.isInteger(v))) throw new Error('only integers')
      return Object.fromEntries(Object.entries(r).map(([k, v]) => [k, v * W.scale]))
    }
  })
}
