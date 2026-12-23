// main/src/windowing: the overlay window's life with the game, in order: who
// gets the clicks, who gets the focus and what the page is told. The overlay
// library is a fake that does to the window what the real one does.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick, on, pin } from './pin'
import { W } from './world'

vi.mock('electron', async (orig) => ({ ...await orig<object>(), ...(await import('./world')).electronParts }))
vi.mock('../../../main/native/uiohook', async () => (await import('./world')).uiohookModule)
vi.mock('../../../main/native/overlay-window', async () => (await import('./world')).overlayModule)
vi.mock('../../../main/src/woke/run-as-admin', async () => {
  const { W } = await import('./world')
  return { showNeedsAdmin: async () => { W.rec('offer restart as admin') } }
})
vi.mock('../../../main/src/windowing/foreground-watch', () => ({ startForegroundWatch: () => () => {} }))

const { GameWindow } = await import('../../../main/src/windowing/GameWindow')
const { OverlayWindow } = await import('../../../main/src/windowing/OverlayWindow')
const { OverlayVisibility } = await import('../../../main/src/windowing/OverlayVisibility')
const { WidgetAreaTracker } = await import('../../../main/src/windowing/WidgetAreaTracker')
W.keepHookListeners()

beforeEach(() => {
  vi.useFakeTimers({ now: 1_700_000_000_000 })
  delete process.env.VITE_DEV_SERVER_URL
  delete process.env.WOKE_DEVTOOLS
  process.argv = process.argv.filter(a => a !== '--no-overlay')
  W.start()
})
afterEach(() => { vi.useRealTimers(); delete process.env.VITE_DEV_SERVER_URL; delete process.env.WOKE_DEVTOOLS })

function make () {
  W.start()
  const game = new GameWindow()
  game.on('active-change', (a) => { W.rec(`game active ${a}`) })
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const overlay = new OverlayWindow(W.server as any, W.logger as any, game)
  return { game, overlay, created: W.take() }
}

describe('GameWindow', () => {
  it('attaches once, follows focus, and measures the game\'s side panel', () => {
    const game = new GameWindow()
    game.on('active-change', (a) => { W.rec(`active ${a}`) })
    game.onAttach((access) => { W.rec(`attach access ${String(access)}`) })
    game.onDetach(() => { W.rec('detach') })
    const e = W.OverlayController.events
    e.emit('focus')
    const all: Record<string, unknown> = { 'focus before attach is not heard': [...W.take(), game.isActive] }
    game.attach(undefined, 'Path of Exile 2')
    game.attach(undefined, 'Path of Exile')
    e.emit('attach', { hasAccess: true, x: 1 })
    e.emit('attach', { hasAccess: undefined })
    e.emit('attach', { hasAccess: false })
    e.emit('focus'); e.emit('focus')
    all.focus = [...W.take(), game.isActive, game.hasFocus]
    game.isActive = false
    game.isActive = false
    all['said by the app'] = [...W.take(), game.isActive, game.hasFocus]
    e.emit('blur')
    e.emit('detach')
    all.blur = [...W.take(), game.isActive, game.hasFocus]
    all.sidebar = [600, 720, 1080, 1440, 2160, 1079, 0].map(height => { W.lib.bounds = { x: 5, y: 6, width: 100, height }; return [height, game.uiSidebarWidth] })
    all.bounds = game.bounds
    all.shot = String(game.screenshot())
    pin('game-window', all)
  })
})

describe('OverlayWindow: the window', () => {
  it('is made with these options, menu and page', async () => {
    const all: Record<string, unknown> = {}
    const one = make()
    all.created = one.created
    one.overlay.loadAppPage(8585)
    all.page = W.take()
    all.links = ['https://poe.ninja/x', 'http://a.example', 'file:///c:/x', 'javascript:alert(1)'].map(url => [url, W.window!.webContents.openHandler!({ url }), W.take()])
    process.env.VITE_DEV_SERVER_URL = 'http://localhost:5173'
    const dev = make()
    dev.overlay.loadAppPage(8584)
    all['dev page'] = W.take()
    process.env.WOKE_DEVTOOLS = '1'
    make().overlay.loadAppPage(8584)
    all['dev page with tools'] = W.take()
    delete process.env.VITE_DEV_SERVER_URL
    process.argv.push('--no-overlay')
    const none = make()
    all['no overlay: created'] = none.created
    none.overlay.loadAppPage(8585)
    none.overlay.updateOpts('F1', 'Path of Exile')
    all['no overlay: page in the browser'] = W.take()
    pin('overlay-window', all)
  })

  it('tells the page it is attached, or offers admin rights', () => {
    const t = make()
    t.overlay.updateOpts('Shift + Space', 'Path of Exile')
    const all: Record<string, string[]> = { attach: W.take() }
    for (const hasAccess of [true, undefined, false]) {
      W.OverlayController.events.emit('attach', { hasAccess })
      all[`access ${String(hasAccess)}`] = W.take()
    }
    pin('overlay-attached', all)
  })
})

describe('OverlayWindow: focus and clicks', () => {
  type T = ReturnType<typeof make>
  const lib = W.OverlayController.events
  const steps: Record<string, (t: T) => unknown> = {
    open: t => { t.overlay.assertOverlayActive() },
    close: t => { t.overlay.assertGameActive() },
    toggle: t => { t.overlay.toggleActiveState() },
    'page asks for the game': () => { W.server.page('OVERLAY->MAIN::focus-game') },
    // The answers of the system to the calls above.
    'window has focus': () => { W.window!.focused = true; W.window!.emit('focus'); lib.emit('blur') },
    'game has focus': () => { W.window!.focused = false; lib.emit('focus') },
    'another program has focus': () => { W.window!.focused = false; lib.emit('blur') },
    'mouse taken': t => { t.overlay.takeMouse() },
    'mouse given back': t => { t.overlay.giveMouse() },
    'card released': t => { t.overlay.releaseCard() },
    rescue: t => { t.overlay.forceClickThrough() },
    'page used in a browser': () => { W.server.page('CLIENT->MAIN::used-recently', { isOverlay: false }) },
    'page used': () => { W.server.page('CLIENT->MAIN::used-recently', { isOverlay: true }) }
  }
  const stories: Record<string, string[]> = {
    'opened and closed with the key': ['toggle', 'window has focus', 'toggle', 'game has focus'],
    'opened by a price check, closed by the page': ['open', 'window has focus', 'page asks for the game', 'game has focus'],
    'opened twice, closed twice': ['open', 'open', 'close', 'close'],
    'game clicked while open': ['toggle', 'window has focus', 'game has focus'],
    'another program while open, back to the game': ['toggle', 'window has focus', 'another program has focus', 'game has focus'],
    'another program from the game and back': ['another program has focus', 'game has focus'],
    'key pressed, focus arrives late': ['toggle', 'toggle', 'window has focus', 'game has focus'],
    'card clicked, then opened with the key': ['mouse taken', 'window has focus', 'toggle', 'toggle', 'game has focus'],
    'card clicked, mouse leaves': ['mouse taken', 'window has focus', 'card released', 'game has focus'],
    'mouse over the dock and away': ['mouse taken', 'mouse given back'],
    'rescued while open': ['toggle', 'window has focus', 'rescue', 'game has focus'],
    'where it was last used': ['page used in a browser', 'page used']
  }
  it.each(Object.keys(stories))('%s', (name) => {
    const t = make()
    t.overlay.updateOpts('Shift + Space', 'Path of Exile')
    lib.emit('attach', { hasAccess: true })
    lib.emit('focus')
    const told: unknown[] = [['start', W.take()]]
    for (const step of stories[name]) {
      steps[step](t)
      told.push([step, W.take(), `open=${t.overlay.isInteractable} card=${t.overlay.isCardActive} mouse=${t.overlay.isMouseTaken} gameActive=${t.game.isActive} recent=${t.overlay.wasUsedRecently}`])
    }
    pin(`overlay-story-${name.replace(/\W+/g, '-')}`, told)
  })
})

describe('OverlayWindow: keys while it has focus', () => {
  const MODS = [[], ['shift'], ['control'], ['alt'], ['control', 'shift'], ['control', 'alt'], ['shift', 'alt'], ['control', 'shift', 'alt']]
  it('Escape and Ctrl+W go back to the game, the overlay key toggles, a panel gets its own keys', async () => {
    const all: Record<string, unknown> = {}
    const press = async (input: Record<string, unknown>, from = W.window!.webContents) => {
      let stopped = false
      from.emit('before-input-event', { preventDefault () { stopped = true } }, { type: 'keyDown', control: false, shift: false, alt: false, isAutoRepeat: false, ...input })
      const now = W.take()
      await nextTick()
      return { stopped, now, next: W.take() }
    }
    for (const overlayKey of ['Shift + Space', 'F', 'Ctrl + Shift + Alt + 1', 'Escape']) {
      const t = make()
      t.overlay.updateOpts(overlayKey, 'Path of Exile')
      W.server.page('OVERLAY->MAIN::woke-panel-keys', { keys: ['Alt + Q', 'Shift + Space', 'Ctrl + W'] })
      for (const code of ['Escape', 'KeyW', 'Space', 'KeyF', 'Digit1', 'KeyQ', 'Numpad1', 'ArrowUp']) {
        for (const mods of MODS) {
          // Open, so going back to the game shows.
          t.overlay.assertOverlayActive()
          W.take()
          const r = await press({ code, ...Object.fromEntries(mods.map(m => [m, true])) })
          if (r.stopped || r.now.length || r.next.length) all[`key ${overlayKey}: ${[...mods, code].join('+')}`] = r
        }
      }
    }
    const t = make()
    t.overlay.updateOpts('Shift + Space', 'x')
    t.overlay.assertOverlayActive()
    W.take()
    W.server.page('OVERLAY->MAIN::woke-panel-keys', { keys: ['Alt + Q'] })
    all['key up'] = await press({ type: 'keyUp', code: 'Escape' })
    all['panel key held'] = await press({ code: 'KeyQ', alt: true, isAutoRepeat: true })
    all['Escape held'] = await press({ code: 'Escape', isAutoRepeat: true })
    // A site shown inside the overlay (a webview) follows the same keys.
    const { EventEmitter } = await import('events')
    const view = new EventEmitter()
    W.window!.webContents.emit('did-attach-webview', {}, view)
    t.overlay.assertOverlayActive()
    W.take()
    all['Escape in a webview'] = await press({ code: 'Escape' }, view as never)
    W.window!.webContents.emit('did-navigate')
    W.take()
    all['panel key after a reload'] = await press({ code: 'KeyQ', alt: true })
    pin('overlay-keys', all)
  })

  it('Shift + Space toggles until the settings bring another key', async () => {
    const t = make()
    const press = async () => {
      W.window!.webContents.emit('before-input-event', { preventDefault () {} }, { type: 'keyDown', code: 'Space', control: false, shift: true, alt: false, isAutoRepeat: false })
      await nextTick()
      return t.overlay.isInteractable
    }
    expect(await press()).toBe(true)
    expect(await press()).toBe(false)
    t.overlay.updateOpts('F5', 'Path of Exile')
    expect(await press()).toBe(false)
  })
})

describe('OverlayVisibility: hold Alt to hide the overlay', () => {
  it('hides after a moment, shows at once', async () => {
    const all: Record<string, string[]> = {}
    const run = async (name: string, open: boolean, fn: () => Promise<unknown> | void) => {
      W.start()
      const overlay = { isInteractable: open, armSnipHold () { W.rec('snip hold') } }
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      new OverlayVisibility(W.server as any, overlay as any, {} as any)
      await fn()
      all[name] = W.take()
    }
    const key = (type: string, keycode: number, m: Partial<Record<'altKey' | 'ctrlKey' | 'shiftKey' | 'metaKey', boolean>> = {}) => {
      W.rec(`${type} ${keycode} ${Object.keys(m).join('+')}`)
      W.hook.emit(type, { keycode, altKey: false, ctrlKey: false, shiftKey: false, metaKey: false, ...m })
    }
    const { Alt, D, S, AltRight } = W.keys
    const wait = (ms: number) => vi.advanceTimersByTimeAsync(ms)
    await run('held and let go', false, async () => { key('keydown', Alt, { altKey: true }); await wait(274); W.rec('not yet'); await wait(1); await wait(500); key('keyup', Alt); await wait(500) })
    await run('repeats while held', false, async () => { for (let i = 0; i < 20; i++) { key('keydown', Alt, { altKey: true }); await wait(33) } })
    await run('a tap', false, async () => { key('keydown', Alt, { altKey: true }); await wait(100); key('keyup', Alt); await wait(500) })
    await run('Alt + D before it hides', false, async () => { key('keydown', Alt, { altKey: true }); await wait(100); key('keydown', D, { altKey: true }); await wait(500) })
    await run('Alt + D once hidden', false, async () => { key('keydown', Alt, { altKey: true }); await wait(400); key('keydown', D, { altKey: true }); await wait(500) })
    await run('Alt up missed, the mouse moves', false, async () => { key('keydown', Alt, { altKey: true }); await wait(400); W.hook.emit('mousemove', { altKey: true }); W.rec('moved with Alt'); W.hook.emit('mousemove', { altKey: false }) })
    await run('another key up while held', false, async () => { key('keydown', Alt, { altKey: true }); await wait(100); key('keyup', D, { altKey: true }); await wait(500) })
    await run('Ctrl + Alt', false, async () => { key('keydown', Alt, { altKey: true, ctrlKey: true }); await wait(500) })
    await run('Shift + Alt', false, async () => { key('keydown', Alt, { altKey: true, shiftKey: true }); await wait(500) })
    await run('right Alt', false, async () => { key('keydown', AltRight, { altKey: true }); await wait(500) })
    await run('overlay open', true, async () => { key('keydown', Alt, { altKey: true }); await wait(500) })
    await run('a snip', false, async () => { key('keydown', S, { metaKey: true, shiftKey: true }); await wait(500) })
    pin('overlay-visibility', all)
  })
})

describe('WidgetAreaTracker: a price check follows the mouse', () => {
  it.each(['win32', 'linux'])('on %s', async (platform) => {
    const all: Record<string, string[]> = {}
    const run = (name: string, open: boolean, fn: (o: { isInteractable: boolean }) => void, scale = 1.5) => {
      W.start()
      W.scale = scale
      const overlay = {
        isInteractable: open,
        assertOverlayActive () { W.rec('overlay open'); overlay.isInteractable = true },
        assertGameActive () { W.rec('overlay to game'); overlay.isInteractable = false }
      }
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      new WidgetAreaTracker(W.server as any, overlay as any)
      W.server.page('OVERLAY->MAIN::track-area', { holdKey: 'Ctrl', closeThreshold: 40, dpr: scale, from: { x: 1000, y: 500 }, area: { x: 99.6, y: 100.4, width: 200.5, height: 300 } })
      fn(overlay)
      all[name] = W.take()
    }
    const move = (x: number, y: number, m: object = {}) => { W.rec(`move ${x},${y} ${Object.keys(m).join('+')}`); W.hook.emit('mousemove', { x, y, ...m }) }
    const down = (x: number, y: number) => { W.rec(`click ${x},${y}`); W.hook.emit('mousedown', { x, y }) }
    await on(platform, () => {
      const f = platform === 'win32' ? 1.5 : 1
      run('closes past the distance, once', false, () => { move(1000 * f + 40 * f, 500 * f); move(1000 * f + 40 * f + 1, 500 * f); move(0, 0) })
      run('the distance is measured across, too', false, () => { move(1000 * f + 28 * f, 500 * f + 28 * f); move(1000 * f + 29 * f, 500 * f + 29 * f) })
      run('stays while the key is held', false, () => { move(0, 0, { ctrlKey: true }); move(0, 0, { ctrlKey: true, altKey: true }); move(0, 0, { altKey: true }) })
      run('held over the window opens the overlay, leaving it closes', false, () => { move(200 * f, 200 * f, { ctrlKey: true }); move(201 * f, 200 * f); move(5, 5); move(200 * f, 200 * f, { ctrlKey: true }) })
      run('a click in the window opens the overlay for good', false, () => { down(5, 5); down(200 * f, 200 * f); move(5, 5) })
      run('the edge is outside', false, () => { for (const x of [100, 101, 300, 301]) for (const y of [100, 101, 399, 400]) down(x * f, y * f) })
      run('stopped by the page', false, () => { W.server.page('OVERLAY->MAIN::stop-track-area'); move(0, 0); down(200 * f, 200 * f) })
      run('tracked again: one listener, new place', false, () => {
        W.server.page('OVERLAY->MAIN::track-area', { holdKey: 'Alt', closeThreshold: 10, dpr: 1, from: { x: 10, y: 10 }, area: { x: 0, y: 0, width: 5, height: 5 } })
        move(0, 900, { altKey: true })
        W.rec(`${W.hook.listenerCount('mousemove')} + ${W.hook.listenerCount('mousedown')} listeners`)
        move(0, 900)
      })
      run('overlay already open, mouse elsewhere', true, () => { move(5, 5) })
    })
    pin(`area-tracker-${platform}`, all)
    expect(Object.keys(all)).toHaveLength(9)
  })

  it('over the window but near the item, only the held key or a click opens the overlay', () => {
    const opened: string[] = []
    const overlay = { isInteractable: false, assertOverlayActive () { opened.push('open') }, assertGameActive () { opened.push('game') } }
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    new WidgetAreaTracker(W.server as any, overlay as any)
    W.server.page('OVERLAY->MAIN::track-area', { holdKey: 'Ctrl', closeThreshold: 40, dpr: 1, from: { x: 100, y: 100 }, area: { x: 90, y: 90, width: 200, height: 200 } })
    W.take()
    W.hook.emit('mousemove', { x: 110, y: 110 })
    W.hook.emit('mousemove', { x: 110, y: 110, altKey: true })
    expect([opened, W.take()]).toEqual([[], []])
    W.hook.emit('mousemove', { x: 110, y: 110, ctrlKey: true })
    expect(opened).toEqual(['open'])
  })
})
