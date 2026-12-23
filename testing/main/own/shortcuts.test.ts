// main/src/shortcuts/Shortcuts.ts: which hotkeys are registered when, and what
// each one does, key by key and in order. The clipboard, the typing and the
// mouse tracker are the real ones.
import { afterEach, beforeEach, describe, it, vi } from 'vitest'
import { EventEmitter } from 'events'
import fs from 'fs'
import path from 'path'
import { KeyToElectron } from '../../../ipc/KeyToCode'
import { asOnWindows, nextTick, on, pin } from './pin'
import { W } from './world'

vi.mock('electron', async (orig) => ({ ...await orig<object>(), ...(await import('./world')).electronParts }))
vi.mock('../../../main/native/uiohook', async () => (await import('./world')).uiohookModule)
vi.mock('../../../main/src/woke/unid-art', async () => {
  const { W } = await import('./world')
  return {
    cursorInScreenPixels: () => { W.rec('note cursor pixels'); return { x: 1, y: 2 } },
    keepUnidArt: (_w: unknown, text: string, at: unknown) => { W.rec(`keep art ${text.length} ${W.json(at)}`) },
    forgetUnidArt: () => { W.rec('forget art') }
  }
})
vi.mock('../../../main/src/woke/claude-link/last-item', async () => {
  const { W } = await import('./world')
  return { noteItemText: (t: string) => { W.rec(`note item ${t.length}`) } }
})
vi.mock('../../../main/src/woke/overlay-use', async () => {
  const { W } = await import('./world')
  return { noteOverlayUse: () => { W.rec('note overlay use') } }
})

const { Shortcuts } = await import('../../../main/src/shortcuts/Shortcuts')
const { noteHotkeyFailures } = await import('../../../main/src/woke/hotkey-failures')
W.keepHookListeners()

const fixture = (p: string) => fs.readFileSync(path.resolve(__dirname, '../../fixtures', p), 'utf8').replace(/\r\n/g, '\n')
const ITEMS = { 'PoE 1': fixture('items/currency-chaos.txt'), 'PoE 2': fixture('poe2/CharmQuality.txt') }

type Action = { shortcut: string, keepModKeys?: true, action: Record<string, unknown> }

asOnWindows()
beforeEach(() => {
  vi.useFakeTimers({ now: 1_700_000_000_000, toFake: ['setTimeout', 'clearTimeout', 'setInterval', 'clearInterval', 'Date', 'performance'] })
})
afterEach(() => { vi.useRealTimers() })

async function make (opts: { active?: boolean, hasFocus?: boolean, showModsKey?: string } = {}) {
  W.start()
  // The list of failed hotkeys is kept by the module: start from none.
  noteHotkeyFailures({ sendEventTo () {}, onEventAnyClient () {} } as never, [])
  const game = Object.assign(new EventEmitter(), {
    isActive: opts.active ?? true,
    hasFocus: opts.hasFocus ?? opts.active ?? true,
    bounds: { x: 100, y: 50, width: 1600, height: 900 },
    uiSidebarWidth: 555
  })
  const overlay = {
    isInteractable: false,
    isFocused: false,
    wasUsedRecently: true,
    toggleActiveState () { W.rec('overlay toggle') },
    assertOverlayActive () { W.rec('overlay open') },
    assertGameActive () { W.rec('overlay to game'); overlay.isInteractable = false },
    forceClickThrough (why: string) { W.rec(`overlay force click-through (${why})`) }
  }
  const config = { showModsKey: opts.showModsKey ?? 'Alt' }
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const s = await Shortcuts.create(W.logger as any, overlay as any, game as any, config as any, W.server as any)
  const press = (accel: string) => { W.rec(`press ${accel}`); const fn = W.hotkeys.get(accel); if (fn) fn(); else W.rec('(not registered)') }
  const set = (actions: Action[], o: { stashScroll?: boolean, logKeys?: boolean, restore?: boolean } = {}) =>
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    { s.updateActions(actions as any, o.stashScroll ?? false, o.logKeys ?? false, o.restore ?? false) }
  return { s, game, overlay, press, set }
}

const check = (shortcut: string, extra: Partial<Action> & { focusOverlay?: boolean } = {}): Action => ({
  shortcut, ...(extra.keepModKeys ? { keepModKeys: true } : {}), action: { type: 'copy-item', target: 'price-check', ...(extra.focusOverlay != null ? { focusOverlay: extra.focusOverlay } : {}) }
})

describe('registering', () => {
  it('follows the game\'s focus, and keeps the rescue key at all times', async () => {
    const t = await make({ active: false })
    const all: Record<string, string[]> = { created: W.take() }
    t.set([{ shortcut: 'Shift + Space', action: { type: 'toggle-overlay' } }, check('Ctrl + D')])
    all['settings while the game is away'] = W.take()
    t.game.isActive = true
    t.game.emit('active-change', true)
    all['focus, same tick'] = W.take()
    await nextTick()
    all['focus, next tick'] = W.take()
    t.set([check('F5')])
    all['settings while the game is in front'] = W.take()
    t.game.isActive = false
    t.game.emit('active-change', false)
    await nextTick()
    all.blur = W.take()
    // Focus that comes and goes within a tick does nothing.
    t.game.isActive = true
    t.game.emit('active-change', true)
    t.game.isActive = false
    t.game.emit('active-change', false)
    await nextTick()
    all['focus and blur in one tick'] = W.take()
    t.press('Ctrl+Shift+Alt+Space')
    all.rescue = W.take()
    pin('shortcuts-register', all)
  })

  it('refuses the game\'s keys and the rescue key, and says when a key is taken', async () => {
    const t = await make()
    W.taken.add('F6').add('Ctrl+Shift+Alt+Space')
    const all: Record<string, string[]> = {}
    t.set([
      check('Ctrl + C'), check('Enter'), { shortcut: 'Ctrl + F', action: { type: 'test-only' } },
      check('Ctrl + Shift + Alt + Space'), { shortcut: 'Ctrl + Shift + Alt + Space', action: { type: 'test-only' } },
      check('F5'), { shortcut: 'F5', action: { type: 'trigger-event', target: 'x' } },
      check('F6'), { shortcut: 'F7', action: { type: 'test-only' } }, { shortcut: 'F6', action: { type: 'test-only' } }
    ])
    all.first = W.take()
    t.set([{ shortcut: 'F6', action: { type: 'test-only' } }])
    all['still taken'] = W.take()
    W.taken.clear()
    t.set([check('F6')])
    all.freed = W.take()
    W.taken.add('Ctrl+Shift+Alt+Space')
    const second = await make()
    W.taken.add('Ctrl+Shift+Alt+Space')
    W.hotkeys.clear()
    second.set([])
    second.set([])
    all['rescue key taken, said once'] = W.take()
    pin('shortcuts-refused', all)
  })

  it('names every key for Electron', async () => {
    const t = await make()
    W.take()
    t.set(Object.keys(KeyToElectron).filter(k => !['Ctrl', 'Shift', 'Alt'].includes(k)).map(k => check(`Shift + Alt + ${k}`)))
    pin('shortcuts-accelerators', W.take().filter(l => l.includes('register ')))
  })
})

describe('pressing', () => {
  const KEYS = ['Ctrl + D', 'Alt + D', 'Ctrl + Alt + D', 'Shift + D', 'Ctrl + Shift + Alt + D', 'F5', 'Ctrl + Shift + 1']
  const accel = (k: string) => k.replaceAll(' + ', '+')

  it.each(['win32', 'linux', 'darwin'])('an item check on %s: keys let go, pressed and let go', async (platform) => {
    const all: Record<string, string[]> = {}
    await on(platform, async () => {
      for (const keepModKeys of [true, undefined]) {
        for (const key of KEYS) {
          const t = await make()
          t.set([check(key, { keepModKeys })])
          W.cursor = { x: 300, y: 200 }
          W.take()
          // The player holds Alt, as the hook sees it.
          if (key.includes('Alt')) W.hook.emit('keydown', { keycode: W.keys.Alt })
          t.press(accel(key))
          all[`${key}${keepModKeys ? ' (modifiers stay down)' : ''}`] = W.take()
          vi.clearAllTimers()
        }
      }
    })
    pin(`shortcuts-copy-${platform}`, all)
  })

  it('the item\'s text reaches the page, and the overlay opens when asked and in use', async () => {
    const all: Record<string, string[]> = {}
    for (const [game, item] of Object.entries(ITEMS)) {
      for (const focusOverlay of [undefined, false, true]) {
        for (const recent of [true, false]) {
          const t = await make()
          t.set([check('Ctrl + D', { focusOverlay })])
          t.overlay.wasUsedRecently = recent
          W.cursor = { x: 300, y: 200 }
          W.take()
          t.press('Ctrl+D')
          W.cursor = { x: 999, y: 999 }
          setTimeout(() => { W.clip.text = item }, 30)
          await vi.advanceTimersByTimeAsync(200)
          all[`${game}, focusOverlay ${String(focusOverlay)}, page ${recent ? '' : 'not '}used recently`] = W.take()
        }
      }
    }
    const t = await make()
    t.set([check('Ctrl + D', { focusOverlay: true })])
    W.take()
    t.press('Ctrl+D')
    await vi.advanceTimersByTimeAsync(1000)
    all['nothing under the mouse'] = W.take()
    pin('shortcuts-item', all)
  })

  it('the game\'s own "show mods" key changes nothing', async () => {
    const runs: string[][] = []
    for (const showModsKey of ['Alt', 'Shift', 'Ctrl + Alt']) {
      const t = await make({ showModsKey })
      t.set([check('Ctrl + D')])
      W.take()
      t.press('Ctrl+D')
      runs.push(W.take())
      vi.clearAllTimers()
    }
    pin('shortcuts-show-mods', runs)
  })

  it('every other action, a held key, and the key log', async () => {
    const actions: Record<string, Record<string, unknown>> = {
      toggle: { type: 'toggle-overlay' },
      event: { type: 'trigger-event', target: 'stash-watch' },
      'event that opens the overlay': { type: 'trigger-event', target: 'search', focusOverlay: true },
      chat: { type: 'paste-in-chat', text: '/hideout', send: true },
      'chat, not sent': { type: 'paste-in-chat', text: '@last ', send: false },
      stash: { type: 'stash-search', text: '"life"' }
    }
    const all: Record<string, string[]> = {}
    for (const [name, action] of Object.entries(actions)) {
      const t = await make()
      t.set([{ shortcut: 'Alt + F2', action }], { logKeys: true })
      W.take()
      t.press('Alt+F2')
      await vi.advanceTimersByTimeAsync(79)
      t.press('Alt+F2')
      await vi.advanceTimersByTimeAsync(300)
      all[name] = W.take()
    }
    const t = await make()
    W.take()
    for (const keycode of [W.keys.D, W.keys.Ctrl, W.keys.Shift, W.keys.Alt, W.keys.CtrlRight, W.keys.F13, 99999]) {
      for (let m = 0; m < 8; m++) W.hook.emit('keydown', { keycode, ctrlKey: !!(m & 1), shiftKey: !!(m & 2), altKey: !!(m & 4) })
      W.hook.emit('keyup', { keycode })
    }
    all['key log off'] = W.take()
    t.set([], { logKeys: true })
    W.take()
    for (const keycode of [W.keys.D, W.keys.Ctrl, W.keys.Shift, W.keys.Alt, W.keys.CtrlRight, W.keys.F13, 99999]) {
      for (let m = 0; m < 8; m++) W.hook.emit('keydown', { keycode, ctrlKey: !!(m & 1), shiftKey: !!(m & 2), altKey: !!(m & 4) })
      W.hook.emit('keyup', { keycode })
    }
    all['key log on'] = W.take()
    pin('shortcuts-actions', all)
  })

  it('an action drops the price check\'s mouse tracking', async () => {
    const all: Record<string, string[]> = {}
    const track = () => { W.server.page('OVERLAY->MAIN::track-area', { holdKey: 'Ctrl', closeThreshold: 10, from: { x: 0, y: 0 }, area: { x: 5, y: 5, width: 5, height: 5 }, dpr: 1 }) }
    for (const [name, action] of Object.entries({
      toggle: { type: 'toggle-overlay' }, event: { type: 'trigger-event', target: 'x' }, 'event + open': { type: 'trigger-event', target: 'x', focusOverlay: true }, chat: { type: 'paste-in-chat', text: '/x', send: true }
    })) {
      const t = await make()
      t.set([{ shortcut: 'F2', action }])
      track()
      t.press('F2')
      W.take()
      W.hook.emit('mousemove', { x: 500, y: 500 })
      all[name] = W.take()
    }
    const t = await make()
    t.set([])
    track()
    t.press('Ctrl+Shift+Alt+Space')
    W.take()
    W.hook.emit('mousemove', { x: 500, y: 500 })
    all.rescue = W.take()
    pin('shortcuts-tracking', all)
  })
})

describe('asked for from the page', () => {
  const states: Record<string, (t: Awaited<ReturnType<typeof make>>) => void> = {
    'game in front': () => {},
    'overlay open and focused, game takes focus after 100 ms': (t) => { t.overlay.isInteractable = true; t.overlay.isFocused = true; t.game.hasFocus = false; setTimeout(() => { t.game.hasFocus = true }, 100) },
    'overlay open and focused, game never takes focus': (t) => { t.overlay.isInteractable = true; t.overlay.isFocused = true; t.game.hasFocus = false },
    'overlay open, another program in front': (t) => { t.overlay.isInteractable = true; t.game.hasFocus = false },
    'another program in front': (t) => { t.game.hasFocus = false; t.game.isActive = false },
    'focus asked for, flickers': (t) => { t.game.hasFocus = false; setTimeout(() => { t.game.hasFocus = true }, 50); setTimeout(() => { t.game.hasFocus = false }, 100); setTimeout(() => { t.game.hasFocus = true }, 150) }
  }

  it.each(Object.keys(states))('%s', async (name) => {
    const all: Record<string, string[]> = {}
    for (const [what, payload] of Object.entries({
      'stash search': { action: 'stash-search', text: '"x"' },
      'chat at once': { action: 'paste-in-chat', text: '/itemfilter A', immediate: true },
      'chat in a pause': { action: 'paste-in-chat', text: '/itemfilter A' },
      'something else': { action: 'quit' }
    })) {
      const t = await make()
      W.take()
      states[name](t)
      W.server.page('CLIENT->MAIN::user-action', payload)
      await vi.advanceTimersByTimeAsync(2000)
      all[what] = W.take()
    }
    pin(`shortcuts-page-${name.replace(/\W+/g, '-')}`, all)
  })

  it('a chat command waits for a pause in typing, 30 s at most', async () => {
    const all: Record<string, string[]> = {}
    for (const [name, everyMs, until] of [['typing for 2 s', 200, 2000], ['typing for ever', 500, 60_000]] as const) {
      const t = await make()
      W.take()
      const typing = setInterval(() => { W.hook.emit('keydown', { keycode: W.keys.A }) }, everyMs)
      setTimeout(() => { clearInterval(typing) }, until)
      W.hook.emit('keydown', { keycode: W.keys.A })
      W.server.page('CLIENT->MAIN::user-action', { action: 'paste-in-chat', text: '/x' })
      await vi.advanceTimersByTimeAsync(61_000)
      all[name] = W.take()
      void t
    }
    pin('shortcuts-page-typing', all)
  })
})

describe('Ctrl + wheel', () => {
  it('turns stash tabs, except over the stash itself', async () => {
    const t = await make()
    const out: Record<string, string[]> = {}
    const wheel = (name: string, e: Record<string, unknown>) => {
      W.take()
      W.hook.emit('wheel', { x: 900, y: 500, ctrlKey: true, rotation: 1, ...e })
      out[name] = W.take()
    }
    wheel('setting off', {})
    t.set([], { stashScroll: true })
    wheel('down', {})
    wheel('up', { rotation: -1 })
    wheel('no turn', { rotation: 0 })
    wheel('no Ctrl', { ctrlKey: false })
    // The stash: x up to 100 + 555, y between 50 + 900*154/1600 and 50 + 900*1192/1600.
    for (const [x, y] of [[655, 500], [656, 500], [300, 136], [300, 137], [300, 720], [300, 721], [0, 500], [-5000, 500]]) wheel(`at ${x},${y}`, { x, y })
    t.game.isActive = false
    wheel('game not in front', {})
    pin('shortcuts-wheel', out)
  })
})
