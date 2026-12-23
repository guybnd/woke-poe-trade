// main/native's TypeScript, over fake addons and a fake Electron: the same long
// script of game, player and app events gives the same window calls, addon calls
// and events, in the same order, as the npm packages it replaced
// (electron-overlay-window 4.1.0, uiohook-napi 1.5.5). Their side was recorded
// into fixtures/native-wrappers.json. To run them again next to ours:
//
//   npm i --prefix <dir> electron-overlay-window@4.1.0 uiohook-napi@1.5.5
//   WOKE_NPM_WRAPPERS=<dir>/node_modules npx vitest run main/native-wrappers.test.ts
//
// (WOKE_NPM_RECORD=1 as well writes the fixture anew.)
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { EventEmitter } from 'node:events'
import { createHash } from 'node:crypto'
import { createRequire } from 'node:module'
import Module from 'node:module'
import fs from 'node:fs'
import path from 'node:path'

const FIXTURE = path.join(__dirname, '../fixtures/native-wrappers.json')
const NPM = process.env.WOKE_NPM_WRAPPERS
const RECORD = process.env.WOKE_NPM_RECORD === '1'

type Platform = 'win32' | 'linux'
interface Rect { x: number, y: number, width: number, height: number }
/* eslint-disable @typescript-eslint/no-explicit-any */
interface Overlay { OverlayController: any, OVERLAY_WINDOW_OPTS: any }
interface Hook { uIOhook: any, UiohookKey: Record<string, number> }

const rect = (r: Rect) => `${r.x},${r.y} ${r.width}x${r.height}`

// Everything outside the wrappers, writing down what they do to it.
class World {
  trace: string[] = []
  sendOverlay: (e: object) => void = () => { throw new Error('not started') }
  sendHook: ((e: object) => void) | null = null
  note = (line: string) => { this.trace.push(line) }

  // Two monitors: 100% on the left, 150% from x=1920.
  private readonly scaleAt = (x: number) => x >= 1920 ? 1.5 : 1

  electron = {
    screen: {
      screenToDipRect: (win: FakeWindow | null, r: Rect) => {
        this.note(`screen.toDipRect ${win ? 'window' : win} ${rect(r)}`)
        const s = this.scaleAt(win?.bounds.x ?? 0)
        return { x: r.x, y: r.y, width: Math.round(r.width / s), height: Math.round(r.height / s) }
      },
      screenToDipPoint: (p: { x: number, y: number }) => {
        this.note(`screen.toDipPoint ${p.x},${p.y}`)
        return { x: Math.round(p.x / 1.25), y: Math.round(p.y / 1.25) }
      }
    },
    BrowserWindow: class {}
  }

  overlayAddon = {
    start: (handle: Buffer | undefined, title: string, cb: (e: object) => void) => {
      this.note(`addon.start ${handle?.toString('hex')} ${title}`)
      this.sendOverlay = cb
    },
    activateOverlay: () => { this.note('addon.activateOverlay') },
    focusTarget: () => { this.note('addon.focusTarget') },
    screenshot: () => { this.note('addon.screenshot'); return Buffer.from('pic') }
  }

  hookAddon = {
    start: (cb: (e: object) => void) => { this.note('hook.start'); this.sendHook = cb },
    stop: () => { this.note('hook.stop'); this.sendHook = null },
    keyTap: (key: number, how: number) => { this.note(`hook.keyTap ${key} ${how}`) }
  }
}

class FakeWindow extends EventEmitter {
  visible = false
  focused = false
  bounds: Rect = { x: 0, y: 0, width: 800, height: 600 }
  constructor (private readonly world: World) { super() }
  isVisible () { return this.visible }
  isFocused () { return this.focused }
  getNativeWindowHandle () { return Buffer.from([1, 2, 3, 4]) }
  setIgnoreMouseEvents (on: boolean) { this.world.note(`window.ignoreMouse ${on}`) }
  showInactive () { this.world.note('window.showInactive'); this.visible = true }
  setAlwaysOnTop (on: boolean, level: string) { this.world.note(`window.onTop ${on} ${level}`) }
  hide () { this.world.note('window.hide'); this.visible = false }
  focus () { this.world.note('window.focus') }
  setBounds (r: Rect) { this.world.note(`window.setBounds ${rect(r)}`); this.bounds = { ...r } }
}

// A small seeded generator, so both sides get the same "random" session.
function dice (seed: number) {
  return (n: number) => {
    seed = (seed * 1103515245 + 12345) % 2147483648
    return Math.floor(seed / 2147483648 * n)
  }
}

const ATTACH = 1
const FOCUS = 2
const BLUR = 3
const DETACH = 4
const MOVE = 6

class Session {
  readonly win?: FakeWindow
  constructor (readonly world: World, private readonly c: any, withWindow = true) {
    if (withWindow) this.win = new FakeWindow(world)
    for (const name of ['attach', 'focus', 'blur', 'detach', 'moveresize']) {
      c.events.on(name, (e?: any) => {
        const data = name === 'attach' || name === 'moveresize' ? ` ${rect(e)}` : ''
        const access = name === 'attach' ? ` access=${e.hasAccess} full=${e.isFullscreen}` : ''
        world.note(`event ${name}${data}${access} [focus=${c.targetHasFocus} at ${rect(c.targetBounds)}]`)
      })
    }
  }

  attachByTitle () { this.try(() => this.c.attachByTitle(this.win, 'Path of Exile', { hasTitleBarOnMac: true })) }
  game (type: number, data: object = {}) { this.world.sendOverlay({ type, ...data }) }
  gameAttach (r: Rect, more: object = {}) { this.game(ATTACH, { hasAccess: true, isFullscreen: undefined, ...more, ...r }) }
  winFocus (on: boolean) { if (this.win) { this.win.focused = on; this.win.emit(on ? 'focus' : 'blur') } }
  wait (ms: number) { this.world.note(`-- ${ms} ms`); vi.advanceTimersByTime(ms) }
  activate () { this.try(() => this.c.activateOverlay()) }
  focusGame () { this.try(() => this.c.focusTarget()) }
  shot () { this.try(() => this.world.note(`shot ${this.c.screenshot()}`)) }
  // What an error says is each side's own; that there is one isn't.
  private try (fn: () => void) { try { fn() } catch { this.world.note('threw') } }
}

const HD: Rect = { x: 0, y: 0, width: 1920, height: 1080 }
const SECOND: Rect = { x: 2000, y: 40, width: 1600, height: 900 }

function scripted (world: World, c: any, withWindow: boolean) {
  const s = new Session(world, c, withWindow)
  const step = (name: string, fn: () => void) => { world.note(`# ${name}`); fn() }
  step('start', () => { s.attachByTitle() })
  step('game found', () => { s.gameAttach(HD); s.game(FOCUS) })
  step('a second start', () => { s.attachByTitle() })
  step('screenshot', () => { s.shot() })
  step('other program, and back', () => { s.game(BLUR); s.game(FOCUS); s.game(FOCUS) })
  step('overlay opened and closed', () => {
    s.activate(); s.game(BLUR); s.winFocus(true)
    s.focusGame(); s.winFocus(false); s.game(FOCUS)
  })
  step('overlay focused before the game says it lost it', () => {
    s.activate(); s.winFocus(true); s.game(BLUR)
    s.focusGame(); s.game(FOCUS); s.winFocus(false)
  })
  step('from the open overlay to another program, and back to the game', () => {
    s.activate(); s.game(BLUR); s.winFocus(true); s.winFocus(false); s.game(FOCUS)
  })
  step('asked for the overlay, got another program', () => { s.activate(); s.game(BLUR); s.game(FOCUS); s.game(BLUR); s.game(FOCUS) })
  step('window dragged', () => {
    s.wait(1000)
    for (let i = 1; i <= 25; i++) { s.game(MOVE, { ...HD, x: i * 3, y: i }); s.wait(5) }
    s.wait(100)
  })
  step('moves exactly a period apart, and one later', () => {
    s.game(MOVE, { ...HD, x: 1 }); s.wait(34); s.game(MOVE, { ...HD, x: 2 }); s.wait(0); s.wait(35)
    s.game(MOVE, { ...HD, x: 3 }); s.wait(33); s.game(MOVE, { ...HD, x: 4 }); s.wait(1); s.wait(100)
  })
  step('to the other monitor', () => { s.game(MOVE, SECOND); s.wait(100); s.game(MOVE, HD); s.wait(100) })
  step('minimised', () => { s.game(MOVE, { x: -32000, y: -32000, width: 0, height: 0 }); s.wait(100); s.game(BLUR); s.game(FOCUS) })
  step('game closed mid-drag', () => { s.game(MOVE, { ...HD, x: 9 }); s.game(MOVE, { ...HD, x: 10 }); s.game(BLUR); s.game(DETACH); s.wait(100) })
  step('game started again, as administrator', () => { s.gameAttach(SECOND, { hasAccess: false }); s.game(FOCUS); s.wait(100) })
  step('fullscreen (Linux)', () => { s.game(5, { isFullscreen: true }); s.gameAttach(HD, { hasAccess: undefined, isFullscreen: true }) })
}

function random (world: World, c: any, steps: number) {
  const s = new Session(world, c)
  const roll = dice(20261223)
  const anywhere = (): Rect => roll(12) === 0
    ? { x: 0, y: 0, width: 0, height: roll(2) * 500 }
    : { x: roll(3800) - 200, y: roll(900) - 100, width: 800 + roll(1800), height: 600 + roll(900) }
  s.attachByTitle()
  const moves = [
    () => { s.gameAttach(anywhere(), { hasAccess: roll(2) === 1 }) },
    () => { s.game(FOCUS) }, () => { s.game(FOCUS) },
    () => { s.game(BLUR) }, () => { s.game(BLUR) },
    () => { s.game(DETACH) },
    () => { s.game(MOVE, anywhere()) }, () => { s.game(MOVE, anywhere()) }, () => { s.game(MOVE, anywhere()) },
    () => { s.winFocus(true) }, () => { s.winFocus(false) },
    () => { s.activate() }, () => { s.focusGame() },
    () => { s.wait(roll(20)) }, () => { s.wait(30 + roll(10)) }, () => { s.wait(roll(300)) }
  ]
  for (let i = 0; i < steps; i++) moves[roll(moves.length)]()
}

function hookScript (world: World, { uIOhook, UiohookKey: K }: Hook) {
  for (const name of ['keydown', 'keyup', 'mousedown', 'mouseup', 'mousemove', 'wheel']) {
    uIOhook.on(name, (e: object) => { world.note(`${name} ${JSON.stringify(e)}`) })
  }
  const mods = { time: 5, altKey: false, ctrlKey: true, metaKey: false, shiftKey: false }
  const all = () => {
    for (let type = 0; type <= 12; type++) {
      world.sendHook?.({ type, ...mods, x: 10, y: -20, keycode: 31, button: 1, clicks: 2, amount: 3, direction: 3, rotation: -1 })
    }
  }
  uIOhook.start()
  all()
  // After sleep the app restarts it (main.ts).
  uIOhook.stop()
  uIOhook.start()
  all()
  uIOhook.keyTap(K.Enter)
  uIOhook.keyTap(K.Enter, [])
  uIOhook.keyTap(K.V, [K.Ctrl])
  uIOhook.keyTap(K.C, [K.Ctrl, K.Shift, K.Alt])
  uIOhook.keyToggle(K.Alt, 'up')
  uIOhook.keyToggle(K.Alt, 'down')
  uIOhook.stop()
}

interface Result {
  opts: object
  scripted: string[]
  noWindow: string[]
  random: { lines: number, sha256: string }
}

type Load<T> = (world: World, platform: Platform) => Promise<T>

async function overlayRun (load: Load<Overlay>, platform: Platform) {
  const run = async (play: (w: World, c: any) => void) => {
    vi.setSystemTime(new Date('2026-12-23T00:00:00Z'))
    vi.clearAllTimers()
    const world = new World()
    const mod = await load(world, platform)
    play(world, mod.OverlayController)
    return { trace: world.trace, opts: { ...mod.OVERLAY_WINDOW_OPTS } }
  }
  const a = await run((w, c) => { scripted(w, c, true) })
  const b = await run((w, c) => { scripted(w, c, false) })
  const r = await run((w, c) => { random(w, c, 5000) })
  const result: Result = {
    opts: a.opts,
    scripted: a.trace,
    noWindow: b.trace,
    random: { lines: r.trace.length, sha256: createHash('sha256').update(r.trace.join('\n')).digest('hex') }
  }
  return { result, randomTrace: r.trace }
}

async function hookRun (load: Load<Hook>) {
  const world = new World()
  const mod = await load(world, 'win32')
  hookScript(world, mod)
  return { keys: { ...mod.UiohookKey }, trace: world.trace }
}

const realPlatform = process.platform
const setPlatform = (value: string) => { Object.defineProperty(process, 'platform', { value }) }

async function loadOurs<T> (file: 'overlay-window' | 'uiohook', world: World, platform: Platform): Promise<T> {
  setPlatform(platform)
  vi.resetModules()
  vi.doMock('electron', () => ({ ...world.electron, default: world.electron }))
  vi.doMock('../../main/native/addon', () => ({
    loadAddon: (name: string) => name === 'uiohook' ? world.hookAddon : world.overlayAddon
  }))
  return await (file === 'uiohook' ? import('../../main/native/uiohook') : import('../../main/native/overlay-window')) as T
}

async function loadNpm<T> (name: 'electron-overlay-window' | 'uiohook-napi', world: World, platform: Platform): Promise<T> {
  setPlatform(platform)
  const file = path.join(path.resolve(NPM!), name, 'dist/index.js')
  const M = Module as unknown as { _load: (request: string, ...rest: unknown[]) => unknown }
  const load = M._load
  M._load = function (request, ...rest) {
    if (request === 'electron') return world.electron
    if (request === 'node-gyp-build') return () => name === 'uiohook-napi' ? world.hookAddon : world.overlayAddon
    return load.call(this, request, ...rest)
  }
  try {
    const require = createRequire(file)
    Reflect.deleteProperty(require.cache, require.resolve(file))
    return require(file) as T
  } finally {
    M._load = load
  }
}

beforeEach(() => { vi.useFakeTimers() })
afterEach(() => {
  vi.useRealTimers()
  setPlatform(realPlatform)
  vi.doUnmock('electron')
  vi.doUnmock('../../main/native/addon')
})

const readFixture = () => JSON.parse(fs.readFileSync(FIXTURE, 'utf8')) as
  { overlay: Record<Platform, Result>, hook: { keys: Record<string, number>, trace: string[] } }

if (NPM) {
  describe('the npm packages themselves', () => {
    it('still give what was recorded', async () => {
      const got = {
        overlay: {
          win32: (await overlayRun((w, p) => loadNpm('electron-overlay-window', w, p), 'win32')).result,
          linux: (await overlayRun((w, p) => loadNpm('electron-overlay-window', w, p), 'linux')).result
        },
        hook: await hookRun((w, p) => loadNpm('uiohook-napi', w, p))
      }
      if (RECORD) fs.writeFileSync(FIXTURE, JSON.stringify(got, null, 1) + '\n')
      expect(got).toEqual(readFixture())
    })

    it.each(['win32', 'linux'] as const)('match ours step by step over a random session (%s)', async (platform) => {
      const theirs = await overlayRun((w, p) => loadNpm('electron-overlay-window', w, p), platform)
      const ours = await overlayRun((w, p) => loadOurs('overlay-window', w, p), platform)
      expect(theirs.randomTrace.length).toBeGreaterThan(5000)
      expect(ours.randomTrace).toEqual(theirs.randomTrace)
    })
  })
}

describe('main/native against the recorded npm packages', () => {
  it.each(['win32', 'linux'] as const)('the overlay window follows the game the same way (%s)', async (platform) => {
    const { result } = await overlayRun((w, p) => loadOurs('overlay-window', w, p), platform)
    const old = readFixture().overlay[platform]
    expect(result.opts).toEqual(old.opts)
    expect(result.scripted).toEqual(old.scripted)
    expect(result.noWindow).toEqual(old.noWindow)
    expect(result.random).toEqual(old.random)
  })

  it('the input hook passes events on and presses keys the same way, with the same key codes', async () => {
    const { keys, trace } = await hookRun((w, p) => loadOurs('uiohook', w, p))
    const old = readFixture().hook
    expect(keys).toEqual(old.keys)
    expect(trace).toEqual(old.trace)
  })
})
