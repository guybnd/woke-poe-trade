// The overlay goes away when another program comes to the front, also after
// Windows refused to bring the overlay itself there. It may (Ctrl+D's item copy
// gives the last key press to the game), and Electron then still calls the
// overlay focused: it only knows which window is active inside our own program.
// Traced on Windows, 24 Dec 2026. The real overlay code, over a small desktop
// that also hands over the addon's events late. The real thing on Windows is
// checked by electron/windows/game-test.mjs.
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { EventEmitter } from 'node:events'

type Front = 'game' | 'overlay' | 'other'

// What Windows, the addon and Electron do, as far as this needs.
class Desktop {
  front: Front = 'other'
  refuses = false
  gameFocused = false // what the addon last reported
  send: (e: object) => void = () => { throw new Error('not started') }
  window!: FakeWindow
  // The addon's events come from a thread of its own: they can arrive late.
  late?: object[]

  bring (who: Front) {
    if (who === this.front) return
    const was = this.front
    this.front = who
    if (who === 'game') {
      this.gameFocused = true
      this.report({ type: 2 })
    } else if (this.gameFocused) {
      this.gameFocused = false
      this.report({ type: 3, toOverlay: who === 'overlay' })
    }
    if (was === 'overlay') this.window.setActive(false)
  }

  private report (e: object) {
    if (this.late) this.late.push(e)
    else this.send(e)
  }

  arrive () {
    const events = this.late ?? []
    this.late = undefined
    for (const e of events) this.send(e)
  }

  lagging = false // Windows still names the last window in front

  addon = {
    start: (_h: unknown, _title: string, cb: (e: object) => void) => { this.send = cb },
    focusTarget: () => { if (!this.refuses) this.bring('game') },
    overlayInFront: () => !this.lagging && this.front === 'overlay'
  }
}

let desk: Desktop
let hotkeys: Set<string> // held with Windows

class FakeWindow extends EventEmitter {
  visible = false
  clickThrough = false
  private active = false
  webContents = Object.assign(new EventEmitter(), { setWindowOpenHandler () {} })
  constructor () { super(); desk.window = this }
  // Active in our own program, wherever the front is.
  setActive (on: boolean) {
    if (this.active === on) return
    this.active = on
    this.emit(on ? 'focus' : 'blur')
  }

  isFocused () { return this.active }
  isVisible () { return this.visible }
  isDestroyed () { return false }
  focus () {
    this.setActive(true)
    if (!desk.refuses) desk.bring('overlay')
  }

  showInactive () { this.visible = true }
  hide () { this.visible = false; this.setActive(false) }
  setIgnoreMouseEvents (on: boolean) { this.clickThrough = on }
  getNativeWindowHandle () { return Buffer.alloc(8) }
  setAlwaysOnTop () {}
  setBounds () {}
  setMenu () {}
}

const realPlatform = process.platform
const realArgs = process.argv
const setPlatform = (value: string) => { Object.defineProperty(process, 'platform', { value }) }

async function start (title: string) {
  const electron = {
    BrowserWindow: FakeWindow,
    Menu: { buildFromTemplate: () => ({}) },
    app: { getPath: () => '', on () {}, isPackaged: false },
    shell: {},
    globalShortcut: {
      register: (key: string) => { hotkeys.add(key); return true },
      unregister: (key: string) => { hotkeys.delete(key) },
      unregisterAll: () => { hotkeys.clear() },
      isRegistered: (key: string) => hotkeys.has(key)
    },
    clipboard: {},
    dialog: {},
    screen: { screenToDipRect: (_w: unknown, r: object) => r, getCursorScreenPoint: () => ({ x: 0, y: 0 }), dipToScreenPoint: (p: object) => p, dipToScreenRect: (_w: unknown, r: object) => r }
  }
  vi.doMock('electron', () => ({ ...electron, default: electron }))
  vi.doMock('../../main/native/addon', () => ({
    loadAddon: (name: string) => name === 'uiohook' ? { start () {}, stop () {}, keyTap () {} } : desk.addon
  }))
  // Never the real one, a PowerShell. It says nothing: a snip's hold settles by itself.
  vi.doMock('../../main/src/windowing/foreground-watch', () => ({ startForegroundWatch: () => () => {} }))
  const { OverlayWindow } = await import('../../main/src/windowing/OverlayWindow')
  const { GameWindow } = await import('../../main/src/windowing/GameWindow')
  const game = new GameWindow()
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const overlay = new OverlayWindow({ onEventAnyClient () {}, sendEventTo () {} } as any, { write () {} } as any, game)
  overlay.updateOpts('Shift + Space', title)
  desk.front = 'game'
  desk.gameFocused = true
  desk.send({ type: 1, hasAccess: true, x: 0, y: 0, width: 1920, height: 1080 })
  desk.send({ type: 2 })
  return { overlay, game, window: desk.window }
}

beforeEach(() => {
  vi.useFakeTimers()
  vi.resetModules()
  desk = new Desktop()
  hotkeys = new Set()
  setPlatform('win32')
  process.argv = realArgs.filter(a => a !== '--no-overlay')
})
afterEach(() => {
  vi.useRealTimers()
  setPlatform(realPlatform)
  process.argv = realArgs
  vi.doUnmock('electron')
  vi.doUnmock('../../main/native/addon')
  vi.doUnmock('../../main/src/windowing/foreground-watch')
})

describe.each(['Path of Exile', 'Path of Exile 2'])('the overlay over %s', (title) => {
  it('hides for another program after Windows refused it the front, and comes back', async () => {
    const { overlay, game, window } = await start(title)
    desk.refuses = true
    overlay.assertOverlayActive()
    expect(desk.front).toBe('game')
    expect(window.isFocused()).toBe(true) // what Electron believes
    expect(window.visible).toBe(true) // the price check is still there to see

    desk.bring('other')
    expect(window.visible).toBe(false)
    expect(game.isActive).toBe(false)

    desk.bring('game')
    expect(window.visible).toBe(true)
    expect(window.clickThrough).toBe(true)
    expect(game.isActive).toBe(true)
    expect(overlay.isInteractable).toBe(false)
    // Minimising the game: the next program comes to the front.
    desk.bring('other')
    expect(window.visible).toBe(false)
  })

  it('stays when it really gets the front, hides for another program, and closes back to the game', async () => {
    const { overlay, game, window } = await start(title)
    overlay.assertOverlayActive()
    expect(desk.front).toBe('overlay')
    expect(overlay.isFocused).toBe(true)
    expect(window.visible).toBe(true)
    expect(window.clickThrough).toBe(false)
    overlay.assertGameActive()
    expect(desk.front).toBe('game')
    expect(window.visible).toBe(true)
    expect(game.isActive).toBe(true)

    overlay.assertOverlayActive()
    desk.bring('other')
    expect(window.visible).toBe(false)
    desk.bring('game')
    expect(window.visible).toBe(true)
  })

  it('hides when another program takes the front before the game\'s blur arrives', async () => {
    const { overlay, window } = await start(title)
    desk.late = []
    overlay.assertOverlayActive()
    expect(desk.front).toBe('overlay')
    desk.bring('other')
    desk.arrive()
    expect(window.visible).toBe(false)
  })

  it('stays when it got the front before the blur to another program arrives', async () => {
    const { overlay, window } = await start(title)
    desk.late = []
    desk.bring('other')
    overlay.assertOverlayActive()
    expect(desk.front).toBe('overlay')
    desk.arrive()
    expect(window.visible).toBe(true)
  })

  it('hides when Electron hears about the lost front only after the blur', async () => {
    const { overlay, window } = await start(title)
    desk.late = []
    overlay.assertOverlayActive()
    desk.front = 'other'
    desk.arrive()
    expect(window.visible).toBe(true)
    window.setActive(false)
    expect(window.visible).toBe(false)
  })

  it('stays when Windows is a moment behind its own event, and still hides after that', async () => {
    const { overlay, window } = await start(title)
    desk.lagging = true
    overlay.assertOverlayActive()
    expect(window.visible).toBe(true)
    desk.lagging = false
    desk.bring('other')
    expect(window.visible).toBe(false)
  })

  it('opens again for real after a refusal', async () => {
    const { overlay, window } = await start(title)
    desk.refuses = true
    overlay.assertOverlayActive()
    desk.bring('other')
    desk.bring('game')
    desk.refuses = false
    overlay.assertOverlayActive()
    expect(desk.front).toBe('overlay')
    expect(window.visible).toBe(true)
    expect(window.clickThrough).toBe(false)
  })

  it('knows it was refused, and still types a stash search into the game', async () => {
    const { overlay, game } = await start(title)
    const { Shortcuts } = await import('../../main/src/shortcuts/Shortcuts')
    desk.refuses = true
    overlay.assertOverlayActive()
    expect(overlay.isFocused).toBe(false)
    const typed = vi.fn()
    const dropped = vi.fn()
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const typeIntoGame = (Shortcuts.prototype as any).typeIntoGame.bind({ overlay, poeWindow: game, logger: { write () {} } })
    typeIntoGame('stash search', typed, dropped)
    vi.advanceTimersByTime(1000)
    expect(typed).toHaveBeenCalledOnce()
    expect(dropped).not.toHaveBeenCalled()
    // Never into another program.
    overlay.assertOverlayActive()
    desk.bring('other')
    typeIntoGame('stash search', typed, dropped)
    vi.advanceTimersByTime(1000)
    expect(typed).toHaveBeenCalledOnce()
    expect(dropped).toHaveBeenCalledOnce()
  })

  it('holds a line back until the one before it is through, and drops it if the game is gone by then', async () => {
    const { overlay, game } = await start(title)
    const { Shortcuts } = await import('../../main/src/shortcuts/Shortcuts')
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const typeIntoGame = (Shortcuts.prototype as any).typeIntoGame.bind({ overlay, poeWindow: game, logger: { write () {} } })
    const typed = vi.fn()
    const dropped = vi.fn()
    let free = false
    typeIntoGame('chat command', typed, dropped, () => free)
    vi.advanceTimersByTime(300)
    expect(typed).not.toHaveBeenCalled()
    free = true
    vi.advanceTimersByTime(40)
    expect(typed).toHaveBeenCalledOnce()
    free = false
    typeIntoGame('chat command', typed, dropped, () => free)
    vi.advanceTimersByTime(700)
    desk.bring('other')
    free = true
    vi.advanceTimersByTime(700)
    expect(typed).toHaveBeenCalledOnce()
    expect(dropped).toHaveBeenCalledOnce()
  })

  it('the hotkeys go with the front: kept after a refusal, let go for the overlay and for another program', async () => {
    const { overlay, game } = await start(title)
    const { Shortcuts } = await import('../../main/src/shortcuts/Shortcuts')
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const shortcuts = await Shortcuts.create({ write () {} } as any, overlay, game, {} as any, { onEventAnyClient () {}, sendEventTo () {} } as any)
    shortcuts.updateActions([{ shortcut: 'Shift + Space', action: { type: 'toggle-overlay' }, keepModKeys: true }], false, false, true)
    const settle = async () => { await vi.advanceTimersByTimeAsync(0) }
    const on = () => hotkeys.has('Shift+Space')
    await settle()
    expect(on()).toBe(true)

    // The player is still in the game, so its hotkeys work: this one closes the price check.
    desk.refuses = true
    overlay.assertOverlayActive()
    await settle()
    expect(on()).toBe(true)
    desk.bring('other')
    await settle()
    expect(on()).toBe(false)
    desk.bring('game')
    await settle()
    expect(on()).toBe(true)
    overlay.assertOverlayActive()
    overlay.assertGameActive()
    await settle()
    expect(on()).toBe(true)

    desk.refuses = false
    overlay.assertOverlayActive()
    await settle()
    expect(on()).toBe(false)
    overlay.assertGameActive()
    await settle()
    expect(on()).toBe(true)

    // The overlay has the front for real: let go now, not when the game's blur arrives.
    desk.late = []
    overlay.assertOverlayActive()
    await settle()
    expect(on()).toBe(false)
    desk.arrive()
    await settle()
    expect(on()).toBe(false)
  })

  // An open price check follows the mouse, and gives the game the front back
  // when the mouse leaves it.
  const openCheck = async (refused: boolean, lagging = false) => {
    const app = await start(title)
    const { Shortcuts } = await import('../../main/src/shortcuts/Shortcuts')
    const { uIOhook } = await import('../../main/native/uiohook')
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const fromPage: Record<string, (e: any) => void> = {}
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const server = { onEventAnyClient (name: string, cb: (e: any) => void) { fromPage[name] = cb }, sendEventTo () {} } as any
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const shortcuts = await Shortcuts.create({ write () {} } as any, app.overlay, app.game, {} as any, server)
    shortcuts.updateActions([{ shortcut: 'Shift + Space', action: { type: 'toggle-overlay' }, keepModKeys: true }], false, false, true)
    desk.refuses = refused
    desk.lagging = lagging
    app.overlay.assertOverlayActive()
    fromPage['OVERLAY->MAIN::track-area']({ holdKey: 'Ctrl', closeThreshold: 40, dpr: 1, from: { x: 100, y: 100 }, area: { x: 50, y: 50, width: 200, height: 200 } })
    const settle = async () => { await vi.advanceTimersByTimeAsync(0) }
    await settle()
    expect(desk.front).toBe(refused ? 'game' : 'overlay')
    return {
      ...app,
      settle,
      hotkeysOn: () => hotkeys.has('Shift+Space'),
      mouseLeaves: async () => {
        uIOhook.emit('mousemove', { x: 900, y: 900, ctrlKey: false, altKey: false } as never)
        await settle()
      }
    }
  }

  it.each([true, false])('the mouse leaving a refused price check changes nothing in another program (Windows refuses again: %s)', async (again) => {
    const { overlay, game, window, settle, hotkeysOn, mouseLeaves } = await openCheck(true)
    desk.bring('other')
    await settle()
    expect(hotkeysOn()).toBe(false)

    desk.refuses = again
    await mouseLeaves()
    expect.soft(desk.front).toBe('other')
    expect.soft(hotkeysOn()).toBe(false)
    expect.soft(game.isActive).toBe(false)
    expect.soft(window.visible).toBe(false)

    // And the game still works when the player is back in it.
    desk.bring('game')
    await settle()
    expect.soft(hotkeysOn()).toBe(true)
    expect.soft(window.visible).toBe(true)
    expect.soft(window.clickThrough).toBe(true)
    expect.soft(overlay.isInteractable).toBe(false)
  })

  it.each([true, false])('the mouse leaving a price check gives the game its hotkeys back at once (Windows refused the overlay: %s)', async (refused) => {
    const { overlay, game, window, hotkeysOn, mouseLeaves } = await openCheck(refused)
    desk.refuses = false
    await mouseLeaves()
    expect(desk.front).toBe('game')
    expect(hotkeysOn()).toBe(true)
    expect(game.isActive).toBe(true)
    expect(overlay.isInteractable).toBe(false)
    expect(window.visible).toBe(true)
    expect(window.clickThrough).toBe(true)
  })

  it('the mouse leaving a price check goes back to the game while Windows is a moment behind its own event', async () => {
    const { overlay, game, hotkeysOn, mouseLeaves } = await openCheck(false, true)
    expect(overlay.isFocused).toBe(false) // what Windows still says
    await mouseLeaves()
    expect(desk.front).toBe('game')
    expect(hotkeysOn()).toBe(true)
    expect(game.isActive).toBe(true)
  })

  it('the mouse leaving a price check that had the front changes nothing in another program', async () => {
    const { game, window, settle, hotkeysOn, mouseLeaves } = await openCheck(false)
    desk.bring('other')
    await settle()
    await mouseLeaves()
    expect(desk.front).toBe('other')
    expect(hotkeysOn()).toBe(false)
    expect(game.isActive).toBe(false)
    expect(window.visible).toBe(false)
  })

  it.each([true, false])('and neither when Electron hears about the lost front only after that (Windows refuses the game: %s)', async (refused) => {
    const { game, window, settle, hotkeysOn, mouseLeaves } = await openCheck(false)
    desk.refuses = refused
    desk.front = 'other'
    await mouseLeaves()
    window.setActive(false)
    await settle()
    expect(desk.front).toBe('other')
    expect(hotkeysOn()).toBe(false)
    expect(game.isActive).toBe(false)
    expect(window.visible).toBe(false)
  })

  it('a dock card that was refused the front never pulls the game over another program', async () => {
    const { overlay } = await start(title)
    desk.refuses = true
    overlay.assertCardActive()
    desk.bring('other')
    overlay.releaseCard()
    expect(desk.front).toBe('other')
    expect(overlay.isInteractable).toBe(false)
  })

  it('a screen snip after a refusal still ends in a hide', async () => {
    const { overlay, window } = await start(title)
    desk.refuses = true
    overlay.assertOverlayActive()
    overlay.armSnipHold()
    desk.bring('other')
    vi.advanceTimersByTime(10_000)
    expect(window.visible).toBe(false)
  })
})
