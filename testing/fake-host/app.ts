// The fake app: Awakened PoE Trade's main process with the real server,
// config store, Client.txt watcher, hotkeys, overlay focus logic and woke
// handlers (OCR scanning included), wired to the fake game (game.ts) instead
// of Windows. Electron, uiohook and the overlay window are stubs (stubs/).
// The overlay page itself runs in Playwright's Chromium.
//
// Built by build.mjs into dist/fake-app.cjs, next to the renderer's build.
import fs from 'fs'
import path from 'path'
import type { IncomingMessage, ServerResponse } from 'http'
import { game } from './game'
import { fakeHook } from './stubs/native-addon'
import { registeredShortcuts, shellCalls, site } from 'electron'
import { uIOhook, UiohookKey, EventType } from '../../main/native/uiohook'
import { startServer, eventPipe, httpRoutes, startConfigOver, configFlushed, appPageCookie, browserLink, freshConfig } from '../../main/src/server'
import { Logger } from '../../main/src/RemoteLogger'
import { GameWindow } from '../../main/src/windowing/GameWindow'
import { OverlayWindow } from '../../main/src/windowing/OverlayWindow'
import { GameConfig } from '../../main/src/host-files/GameConfig'
import { GameLogWatcher } from '../../main/src/host-files/GameLogWatcher'
import { Shortcuts } from '../../main/src/shortcuts/Shortcuts'
import { initWoke, initWokeOverlay, registerWokeHandler, runWokeHandler } from '../../main/src/woke'
import { activeGame, setActiveGame, type Game, type GameChoice } from '../../main/src/woke/game'
import { filterUnlisted, listFilters, writeFilter } from '../../main/src/woke/loot-filter'
import { clearMarketStore } from '../../main/src/woke/market-store'
import { KeyToElectron, RESCUE_HOTKEY } from '../../ipc/KeyToCode'
import type { IpcEvent } from '../../ipc/types'
import type { AppUpdater } from '../../main/src/AppUpdater'
import { decodePng } from './png'
import { OcrWorker } from '../../main/src/vision/link-main'
import { tradeAllowance } from '../../main/src/woke/trade-allowance'

export { game }

export interface FakeAppOptions {
  // Settings, saved data, OCR files (apt-data/cv-ocr) live here.
  userData: string
  // Recorded HTTP responses for /proxy requests (testing/fixtures/http).
  httpFixtures: string
}

export interface RecordedRequest { method: string, url: string, body: string, mocked: boolean }

const CLIENT_EVENTS: Array<IpcEvent['name']> = [
  'CLIENT->MAIN::update-host-config',
  'CLIENT->MAIN::used-recently',
  'CLIENT->MAIN::save-config',
  'CLIENT->MAIN::user-action',
  'CLIENT->MAIN::woke-request',
  'OVERLAY->MAIN::focus-game',
  'OVERLAY->MAIN::track-area',
  'OVERLAY->MAIN::stop-track-area',
  'OVERLAY->MAIN::woke-open-overlay',
  'OVERLAY->MAIN::woke-hover-zones',
  'OVERLAY->MAIN::woke-dock',
  'CLIENT->MAIN::config-flushed'
]

const UiohookToName = Object.fromEntries(Object.entries(UiohookKey).map(([k, v]) => [v, k]))
game.keyNames = UiohookToName

export class FakeApp {
  port = 0
  // Events the overlay sent to the app, newest last.
  readonly received: Array<{ name: string, payload: any, at: number }> = [] // eslint-disable-line @typescript-eslint/no-explicit-any
  readonly requests: RecordedRequest[] = []
  readonly logLines: string[] = []
  // pathofexile.com for main's own requests (the stash reader); see stubs/electron.ts.
  readonly site = site
  // The trade allowance store: specs feed it replies (the fixture proxy stands
  // in for main's own, which records them).
  readonly tradeAllowance = tradeAllowance
  readonly game = game
  readonly shellCalls = shellCalls
  clientLogPath: string
  logWatcher: GameLogWatcher | null = null
  overlayWindow: OverlayWindow | null = null
  // What the 'draw-mode' op answers: false is a start without the graphics card.
  gpuDrawing = process.env.WOKE_NO_GPU !== '1'
  // The game is running and only lists filter files it has seen: a new one
  // comes back as created, as on Windows with the game open. Reset per boot.
  newFilterFiles = false
  // What a window that asks for the settings gets instead of them, while set. Reset per boot.
  freshSettings: string | null = null
  readonly unlistedFilters = new Set<string>()
  // Settles once the log watcher is following clientLogPath.
  logWatcherReady: Promise<unknown> = Promise.resolve()

  private logCount = 0

  // Which game the app runs for (main/src/woke/game.ts), set per boot.
  setGame (g: Game) {
    setActiveGame(g)
    this.newFilterFiles = false
    this.freshSettings = null
    this.unlistedFilters.clear()
    this.setup = { game: 'auto', logs: { poe1: [], poe2: [] }, canRestart: true, finished: null }
  }

  // The setup window's ops (main/src/woke/setup.ts needs Electron windows): the
  // game picked, each game's Client.txt found on this PC, and what Finish sent.
  setup: { game: GameChoice, logs: Record<Game, string[]>, canRestart: boolean, finished: { game?: Game } | null } =
    { game: 'auto', logs: { poe1: [], poe2: [] }, canRestart: true, finished: null }

  constructor (readonly opts: FakeAppOptions, readonly logger: Logger) {
    this.clientLogPath = ''
    this.newClientLog()
  }

  // Starts an empty Client.txt (as after a fresh install), so one test's log
  // lines don't leak into the next. The overlay's next settings push points
  // the log watcher at it.
  newClientLog (lines: string[] = []) {
    this.clientLogPath = path.join(this.opts.userData, 'Path of Exile', `logs-${++this.logCount}`, 'Client.txt')
    fs.mkdirSync(path.dirname(this.clientLogPath), { recursive: true })
    fs.writeFileSync(this.clientLogPath, lines.map(l => l + '\r\n').join(''))
  }

  // The app has opened the current Client.txt. Lines written before this are
  // never read live: it starts following from the end of the file.
  get logFollowed () { return this.logWatcher?.actualPath === this.clientLogPath }

  get url () { return `http://127.0.0.1:${this.port}/index.html` }
  // What the app gives its own windows before they load the page (main.ts).
  get pageCookie () { return { ...appPageCookie(), url: `http://127.0.0.1:${this.port}`, sameSite: 'Strict' as const } }
  // The tray's Open in Browser.
  browserLink () { return browserLink() }

  // ---- the game ----

  // Appends lines to Client.txt, as the game does. Lines without a
  // timestamp get the current time. The real log watcher picks them up
  // (it polls every 450 ms) and streams them to the overlay.
  appendClientLog (lines: string[]) {
    const stamped = lines.map(l => /^\d{4}\/\d\d\/\d\d /.test(l) ? l : `${clientLogStamp(new Date())} ${l}`)
    fs.appendFileSync(this.clientLogPath, stamped.map(l => l + '\r\n').join(''))
  }

  // Shows this screenshot (PNG file) as the game's screen.
  showScreen (pngFile: string) {
    const img = decodePng(fs.readFileSync(pngFile))
    const bgra = new Uint8Array(img.width * img.height * 4)
    for (let i = 0; i < bgra.length; i += 4) {
      bgra[i] = img.data[i + 2]
      bgra[i + 1] = img.data[i + 1]
      bgra[i + 2] = img.data[i]
      bgra[i + 3] = 255
    }
    game.bounds = { ...game.bounds, width: img.width, height: img.height }
    game.screen = bgra
    game.screenFile = pngFile
  }

  // Moves the mouse (game window coordinates), as the global mouse hook sees it.
  moveMouse (x: number, y: number) {
    game.cursor = { x: game.bounds.x + x, y: game.bounds.y + y }
    fakeHook.emit({ type: EventType.EVENT_MOUSE_MOVED, x: game.cursor.x, y: game.cursor.y, button: 0, clicks: 0, altKey: false, ctrlKey: false, metaKey: false, shiftKey: false, time: Date.now() })
  }

  // Moves the mouse with a button held: the cursor moves, but uiohook-napi
  // drops drag events, so the global mouse hook reports nothing.
  dragMouse (x: number, y: number) {
    game.cursor = { x: game.bounds.x + x, y: game.bounds.y + y }
  }

  // Presses the left mouse button there, as the global mouse hook sees it.
  pressMouse (x: number, y: number, button = 1) {
    game.cursor = { x: game.bounds.x + x, y: game.bounds.y + y }
    fakeHook.emit({ type: EventType.EVENT_MOUSE_PRESSED, x: game.cursor.x, y: game.cursor.y, button, clicks: 1, altKey: false, ctrlKey: false, metaKey: false, shiftKey: false, time: Date.now() })
  }

  // Taps a key in the game ("Escape"), as the global keyboard hook sees it.
  pressKey (key: keyof typeof UiohookKey) {
    const keycode = UiohookKey[key]
    for (const type of [EventType.EVENT_KEY_PRESSED, EventType.EVENT_KEY_RELEASED]) {
      fakeHook.emit({ type, keycode, altKey: false, ctrlKey: false, metaKey: false, shiftKey: false, time: Date.now() })
    }
  }

  releaseMouse (button = 1) {
    fakeHook.emit({ type: EventType.EVENT_MOUSE_RELEASED, x: game.cursor.x, y: game.cursor.y, button, clicks: 1, altKey: false, ctrlKey: false, metaKey: false, shiftKey: false, time: Date.now() })
  }

  // Hover an item in game: Ctrl+C now copies this text.
  hoverItem (text: string | null) {
    game.hoveredItem = text == null ? null : text.replace(/\r?\n/g, '\r\n')
  }

  // Presses a hotkey the app registered ("Ctrl + D", "Alt + M"...).
  // Throws when the app didn't register it, like a key nothing listens to.
  pressHotkey (shortcut: string) {
    const accel = shortcut.split(' + ').map(k => (KeyToElectron as Record<string, string>)[k]).join('+')
    const cb = registeredShortcuts.get(accel)
    if (!cb) throw new Error(`Hotkey ${shortcut} (${accel}) is not registered. Registered: ${[...registeredShortcuts.keys()].join(', ')}`)
    // The player holds the hotkey's keys while the app reacts to it.
    game.holdKeys(shortcut.split(' + '), cb)
  }

  // The ones from settings: the always-on rescue hotkey is left out, so tests
  // can wait for settings to arrive by waiting for hotkeys.
  registeredHotkeys (): string[] {
    const rescue = RESCUE_HOTKEY.split(' + ').map(k => (KeyToElectron as Record<string, string>)[k]).join('+')
    return [...registeredShortcuts.keys()].filter(accel => accel !== rescue)
  }

  // Whether the overlay takes the clicks (the rescue hotkey gives them back).
  overlayTakesClicks (): boolean {
    const w = this.overlayWindow
    return !!w && (w.isInteractable || w.isMouseTaken)
  }

  // The game window gains / loses focus (alt-tab, clicking the overlay...).
  focusGame (focused = true) {
    game.focused = focused
    game.emit('focus-change', focused)
  }

  // ---- the app ----

  sendToOverlay (event: IpcEvent) {
    eventPipe.sendEventTo('broadcast', event)
  }

  // The dock icons as last told: a test that clears what came in still has them.
  dockTold: { icons: Array<{ id: string, show: boolean }> } | null = null
  clearReceived () { this.received.length = 0 }

  async waitForReceived (name: string, pred: (payload: any) => boolean = () => true, timeoutMs = 5000) { // eslint-disable-line @typescript-eslint/no-explicit-any
    const end = Date.now() + timeoutMs
    while (Date.now() < end) {
      const hit = this.received.find(e => e.name === name && pred(e.payload))
      if (hit) return hit.payload
      await new Promise(resolve => setTimeout(resolve, 25))
    }
    throw new Error(`The overlay did not send ${name} within ${timeoutMs} ms`)
  }

  configPath () { return path.join(this.opts.userData, 'apt-data', 'config.json') }

  // The settings file as saved now; null when missing or not valid JSON
  // (e.g. read in the middle of a write).
  readConfig (): any | null { // eslint-disable-line @typescript-eslint/no-explicit-any
    try { return JSON.parse(fs.readFileSync(this.configPath(), 'utf8')) } catch { return null }
  }

  readConfigText (): string | null {
    try { return fs.readFileSync(this.configPath(), 'utf8') } catch { return null }
  }

  // Resolves once the overlay has sent no settings save for `quietMs`.
  async settled (quietMs = 1000, timeoutMs = 15000) {
    const end = Date.now() + timeoutMs
    while (Date.now() < end) {
      const last = this.received.filter(e => e.name === 'CLIENT->MAIN::save-config').pop()
      if (!last || Date.now() - last.at >= quietMs) return
      await new Promise(resolve => setTimeout(resolve, 100))
    }
  }

  lastSavedContents (): string | null {
    return this.received.filter(e => e.name === 'CLIENT->MAIN::save-config').pop()?.payload.contents ?? null
  }

  // After every save the overlay asked for is on disk: the store writes a save to a
  // temp file and renames it over config.json, and one still on its way (the
  // default-settings capture's, under load) landed over this file and the test
  // booted with default settings (the pinned price check flake: no window, the
  // instant card the test had switched off).
  async writeConfig (config: unknown) {
    await configFlushed()
    fs.mkdirSync(path.dirname(this.configPath()), { recursive: true })
    fs.writeFileSync(this.configPath(), JSON.stringify(config, null, 2))
    startConfigOver()
  }

  // No prices kept from the test before.
  async clearMarket () { await clearMarketStore() }

  unmockedRequests () { return this.requests.filter(r => !r.mocked) }

  // The fake app lives for the whole worker. A test that turned the stash
  // reader on and signed in (pathofexile.com answering /my-account) left the
  // next test on the worker signed in: it saw no "needs a sign-in" notes
  // (the price check's Weighted sum v2 group). Each test ends with the reader
  // as a new player has it (on, signed out), and with no pathofexile.com
  // answers left set. Off and on again: a fresh reader, with no last error.
  // The tabs, sales and account it kept on disk go too: a kept read shows in Net
  // worth instead of the sign-in (the welcome card's flake).
  // PoE 2 stash sync goes off, with its left-out kinds as at first: left on, the
  // next test's press on its switch turned it off instead of asking.
  // A scan a test left on reads on in this process, and the next test's card said Always on.
  // Not a full reset: the experimental rows stay as set.
  async signOut () {
    await runWokeHandler('runeshape-scan-stop', null)
    await runWokeHandler('essence-scan-stop', null)
    site.reply = null
    site.requests.length = 0
    await runWokeHandler('personal-set', { on: false })
    for (const dir of ['woke-personal', 'woke-personal-poe2']) {
      for (const kept of ['stash', 'poe2-stash', 'sales', 'tabs.json', 'account.json']) {
        fs.rmSync(path.join(this.opts.userData, dir, kept), { recursive: true, force: true })
      }
    }
    await runWokeHandler('personal-set', { on: true })
    await runWokeHandler('poe2-stash-sync-set', { on: false })
    await runWokeHandler('poe2-sync-exclusions', { exclude: ['nonunique'] })
  }

  // OCR workers (tesseract, about 80 MB each) loaded right now.
  ocrWorkers () { return OcrWorker.live }
}

function clientLogStamp (d: Date): string {
  const p = (n: number, w = 2) => String(n).padStart(w, '0')
  return `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())} ${p(Math.floor(performance.now()) % 1e9, 9)} cff94598 [INFO Client 1234]`
}

// /proxy/<host>/<path> -> testing/fixtures/http/<host>/<path>[.<method>].json
// Query strings are ignored. `_any[.<method>].json` in a folder answers any
// last path part (a league name, a list of trade result ids).
function fixtureProxy (app: FakeApp) {
  httpRoutes.prependListener('request', (req: IncomingMessage, res: ServerResponse) => {
    if (!req.url?.startsWith('/proxy/')) return
    let body = ''
    req.on('data', (c: Buffer) => { body += c.toString('utf8') })
    req.on('end', () => {
      const target = req.url!.slice('/proxy/'.length).split('?')[0]
      const base = path.join(app.opts.httpFixtures, ...target.split('/').map(decodeURIComponent))
      const method = req.method!.toLowerCase()
      const any = path.join(path.dirname(base), '_any')
      const candidates = [`${base}.${method}.json`, `${base}.json`, `${any}.${method}.json`, `${any}.json`]
      const file = candidates.find(f => fs.existsSync(f))
      app.requests.push({ method: req.method!, url: req.url!.slice('/proxy/'.length), body, mocked: Boolean(file) })
      if (!file) {
        res.writeHead(404, { 'content-type': 'application/json' })
        res.end(JSON.stringify({ error: { message: `No recorded response for ${req.method} ${target}` } }))
        return
      }
      res.writeHead(200, {
        'content-type': 'application/json',
        // The fake trade site allows 100 requests a second, so tests don't
        // wait out APT's default limit (1 per 5 s) between searches.
        ...(target.includes('/api/trade/') ? { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' } : {})
      })
      res.end(fs.readFileSync(file))
    })
  })
}

// "Check for updates" always finds a newer release here (search-settings.spec.ts).
const fakeUpdater = {
  info: { state: 'update-not-available', checkedAt: 0 },
  checkAtStartup () {},
  checkNow: async () => ({ kind: 'available', current: '0.0.0-test', version: '9.9.9', url: 'https://github.com/guybnd/woke-poe-trade/releases/tag/v9.9.9' })
} as unknown as AppUpdater

let started: FakeApp | null = null

// One app per process: main's server and handlers are module singletons.
export async function startFakeApp (opts: FakeAppOptions): Promise<FakeApp> {
  if (started) throw new Error('The fake app is already running in this process')
  process.env.WOKE_FAKE_USER_DATA = opts.userData
  process.argv.push('--no-overlay', '--listen=127.0.0.1:0')
  fs.mkdirSync(opts.userData, { recursive: true })

  const logger = new Logger(eventPipe)
  const app = new FakeApp(opts, logger)
  started = app

  const origWrite = logger.write.bind(logger)
  logger.write = (message: string) => { app.logLines.push(message); origWrite(message) }

  for (const name of CLIENT_EVENTS) {
    eventPipe.onEventAnyClient(name, (payload: unknown) => {
      app.received.push({ name, payload, at: Date.now() })
      if (name === 'OVERLAY->MAIN::woke-dock' && (payload as { icons?: unknown }).icons) app.dockTold = payload as FakeApp['dockTold']
    })
  }

  const gameLogWatcher = new GameLogWatcher(eventPipe, logger)
  app.logWatcher = gameLogWatcher
  const gameConfig = new GameConfig(eventPipe, logger)
  const poeWindow = new GameWindow()
  fixtureProxy(app)
  initWoke(eventPipe, logger, poeWindow, gameLogWatcher)
  // The real app registers this in initSetup (setup.ts), which needs Electron windows.
  registerWokeHandler('update-check', async () => await fakeUpdater.checkNow())
  registerWokeHandler('game', async () => ({ game: activeGame(), choice: app.setup.game }))
  const setupPrefs = () => ({ wizardShown: true, autoUpdate: true, crashPrompt: true, openAtLogin: false, canOpenAtLogin: true, canAutoUpdate: true, version: '0.0.0-test', platform: 'win32', migration: 'none', game: app.setup.game, gameNow: activeGame(), canRestart: app.setup.canRestart })
  registerWokeHandler('setup-prefs', async () => setupPrefs())
  registerWokeHandler('setup-prefs-set', async (patch: { game?: GameChoice }) => { if (patch.game) app.setup.game = patch.game; return setupPrefs() })
  registerWokeHandler('setup-game-logs', async (args: { game?: Game } | null) =>
    app.setup.logs[args?.game ?? activeGame()].map(path => ({ path, source: 'steam' as const, modified: Date.now(), size: 1 })))
  registerWokeHandler('setup-finish', async (args: { game?: Game } | null) => { app.setup.finished = args ?? {}; return true })
  registerWokeHandler('config-fresh', async (args) => app.freshSettings ?? await freshConfig(args?.waitMs))
  registerWokeHandler('filter-write', async (args) => {
    const isNew = !(await listFilters(args)).files.some(f => f.name.toLowerCase() === args.name.toLowerCase())
    const res = await writeFilter(args)
    const created = res.created || (app.newFilterFiles && isNew)
    if (created) app.unlistedFilters.add(res.path.toLowerCase())
    return { ...res, created }
  })
  registerWokeHandler('filter-unlisted', async (args) => {
    const file = [...app.unlistedFilters].find(f => path.basename(f) === args.name.toLowerCase())
    if (file && args.listed) app.unlistedFilters.delete(file)
    return file && !args.listed ? { unlisted: true } : await filterUnlisted(args)
  })
  // Drawn with the graphics card unless a test says otherwise (app.gpuDrawing),
  // so the motion tests see every motion.
  registerWokeHandler('draw-mode', async () => ({ gpu: app.gpuDrawing }))

  const overlay = new OverlayWindow(eventPipe, logger, poeWindow)
  app.overlayWindow = overlay
  initWokeOverlay(eventPipe, overlay)
  const shortcuts = await Shortcuts.create(logger, overlay, poeWindow, gameConfig, eventPipe)
  eventPipe.onEventAnyClient('CLIENT->MAIN::update-host-config', (cfg) => {
    overlay.updateOpts(cfg.overlayKey, cfg.windowTitle)
    shortcuts.updateActions(cfg.shortcuts, cfg.stashScroll, cfg.logKeys, cfg.restoreClipboard)
    // The fake game's Client.txt, whatever the settings say.
    if (cfg.wokeGameLog === false) gameLogWatcher.stop()
    else app.logWatcherReady = Promise.all([app.logWatcherReady, gameLogWatcher.restart(app.clientLogPath)])
    gameConfig.readConfig(cfg.gameConfig ?? '')
  })
  uIOhook.start()
  app.port = await startServer(fakeUpdater, logger)
  return app
}
