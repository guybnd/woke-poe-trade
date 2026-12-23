// main/src/main.ts: the order the app starts in, and what the first settings
// from the page set off. Every part it starts is a stand-in that writes down
// when it was made and called.
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { on, pin } from './pin'
import { W } from './world'

const h = vi.hoisted(() => ({ lock: true, elevated: false, hookFails: 0, prefs: {} as Record<string, unknown>, app: null as never, power: null as never, made: {} as Record<string, never>, other: null as never }))

vi.mock('electron', async () => {
  const { EventEmitter } = await import('events')
  const { W } = await import('./world')
  const app = Object.assign(new EventEmitter(), {
    isPackaged: true, getVersion: () => '1.2.3', requestSingleInstanceLock: () => { W.rec('app lock'); return h.lock }, exit () { W.rec('app exit') },
    disableHardwareAcceleration () { W.rec('app software drawing') }, enableSandbox () { W.rec('app sandbox') }, setAppUserModelId (id: string) { W.rec(`app id ${id}`) }
  })
  const power = new EventEmitter()
  Object.assign(h, { app, power })
  return { app, powerMonitor: power, session: { defaultSession: {} }, shell: { openExternal () {} } }
})
vi.mock('../../../main/node_modules/uiohook-napi/dist/index.js', async () => {
  const { W } = await import('./world')
  return { uIOhook: { start () { W.rec('hook start'); if (h.hookFails > 0) { h.hookFails--; throw new Error('no hook') } }, stop () { W.rec('hook stop') } } }
})
/** A class that writes down its making and each call, with its own extras. */
const part = vi.hoisted(() => (name: string, extra: Record<string, unknown> = {}) => class {
  constructor () {
    W.rec(`new ${name}`)
    Object.assign(this, extra)
    const it = new Proxy(this, {
      get: (t, k) => k in t || typeof k !== 'string' || k === 'then' || k === 'toJSON' ? (t as Record<string | symbol, unknown>)[k] : (...a: unknown[]) => { W.rec(`${name}.${k}(${a.map(x => typeof x === 'function' ? 'fn' : W.json(x)).join(', ')})`) },
      set: (t, k, v) => { W.rec(`${name}.${String(k)} = ${typeof v === 'function' ? 'fn' : W.json(v)}`); (t as Record<string | symbol, unknown>)[k] = v; return true }
    })
    h.made[name] = it as never
    return it
  }
})
const says = vi.hoisted(() => (name: string, result?: unknown) => (...a: unknown[]) => { W.rec(`${name}(${a.filter(x => typeof x === 'string' || typeof x === 'number').join(', ')})`); return result })

vi.mock('../../../main/src/woke/user-data', async () => { (await import('./world')).W.rec('data folder'); return {} })
vi.mock('../../../main/src/server', async () => {
  const { W } = await import('./world')
  return { startServer: async () => { W.rec('server start'); return 8585 }, eventPipe: W.server, httpRoutes: {}, configFlushed: async () => {} }
})
vi.mock('../../../main/src/woke/data-files', () => ({ docWritesDone: async () => {} }))
vi.mock('../../../main/src/woke/death-recap-store', () => ({ deathWritesDone: async () => {} }))
vi.mock('../../../main/src/RemoteLogger', () => ({ Logger: part('Logger', { write: (m: string) => { W.rec(`log ${m.replace(/ .* \/ v/, ' (system) / v')}`) } }) }))
vi.mock('../../../main/src/windowing/GameWindow', () => ({ GameWindow: part('GameWindow') }))
vi.mock('../../../main/src/windowing/OverlayWindow', () => ({ OverlayWindow: part('OverlayWindow') }))
vi.mock('../../../main/src/windowing/OverlayVisibility', () => ({ OverlayVisibility: part('OverlayVisibility') }))
vi.mock('../../../main/src/host-files/GameConfig', () => ({ GameConfig: part('GameConfig') }))
vi.mock('../../../main/src/host-files/GameLogWatcher', () => ({ GameLogWatcher: part('GameLogWatcher') }))
vi.mock('../../../main/src/shortcuts/Shortcuts', () => { const C = part('Shortcuts'); return { Shortcuts: Object.assign(C, { create: async () => new C() }) } })
vi.mock('../../../main/src/AppUpdater', () => ({ AppUpdater: part('AppUpdater') }))
vi.mock('../../../main/src/AppTray', () => ({ AppTray: part('AppTray'), DEFAULT_OVERLAY_KEY: 'Shift + Space' }))
vi.mock('../../../main/src/proxy', () => ({ HttpProxy: part('HttpProxy') }))
vi.mock('../../../main/src/woke', () => ({ initWoke: says('initWoke'), initWokeOverlay: says('initWokeOverlay'), registerWokeHandler: says('handler') }))
vi.mock('../../../main/src/woke/neversink', () => ({ gameFilterSetting: async () => null }))
vi.mock('../../../main/src/woke/sound-volume', () => ({ gameSoundGain: async () => 1 }))
vi.mock('../../../main/src/woke/perf', () => ({ perfMark: () => {} }))
vi.mock('../../../main/src/woke/crash-reports', () => ({ startCrashReporting: says('crash reports'), attachCrashLogger: says('crash logger') }))
vi.mock('../../../main/src/woke/setup', () => ({ initSetup: says('initSetup'), maybeOpenSetup: says('maybeOpenSetup'), openSetupWindow () {}, refreshSetupIcon: says('refreshSetupIcon'), savedAppIcon: () => 'saved' }))
vi.mock('../../../main/src/woke/app-icon', () => ({ setAppIcon: (n: string) => { W.rec(`setAppIcon(${n})`); return n === 'new' } }))
vi.mock('../../../main/src/woke/quit-flush', () => ({ saveBeforeQuit: says('saveBeforeQuit') }))
vi.mock('../../../main/src/woke/web-guard', () => ({ guardWebContents: says('guardWebContents') }))
vi.mock('../../../main/src/woke/app-prefs', () => ({ appPrefs: () => h.prefs, setAppPrefs: (p: object) => { W.rec(`prefs ${W.json(p)}`); Object.assign(h.prefs, p) }, restartApp: says('restartApp'), canRestartApp: () => true }))
vi.mock('../../../main/src/woke/game', () => ({
  activeGame: () => 'poe2', GAMES: { poe1: { title: 'Path of Exile' }, poe2: { title: 'Path of Exile 2' } }, pathForActiveGame: (p: string) => `for poe2: ${p}`,
  pickGame: says('pickGame', 'poe2'), runningGames: async (ms: number) => { W.rec(`runningGames(${ms})`); return ['poe2'] }, setActiveGame: says('setActiveGame'),
  watchForOtherGame: (o: never) => { W.rec('watchForOtherGame'); h.other = o }, windowTitleFor: (t: string) => `title of ${t}`
}))
vi.mock('../../../main/src/woke/run-as-admin', () => ({ setRunAsAdminLog () {}, startElevatedIfChosen: async () => { W.rec('elevate?'); return h.elevated } }))
vi.mock('../../../main/src/woke/wait-starter', () => ({ lockAfterWait: (f: () => boolean) => f() }))
vi.mock('../../../main/src/woke/app-id', () => ({ appUserModelId: ({ platform }: { platform: string }) => platform === 'win32' ? 'the.id' : null }))

beforeEach(() => {
  vi.useFakeTimers({ now: 1_700_000_000_000 })
  vi.resetModules()
  Object.assign(h, { lock: true, elevated: false, hookFails: 0, made: {}, prefs: { game: 'auto', lastGame: 'poe1', gpuDrawing: false } })
  W.start()
})
afterEach(() => { vi.useRealTimers() })

async function start (ms = 3000) {
  // Each start is a new app: nothing of the last one listens.
  for (const e of [h.app, h.power, W.server.handlers] as Array<{ removeAllListeners?: () => void } | null>) e?.removeAllListeners?.()
  await import('../../../main/src/main')
  W.rec('-- loaded')
  ;(h.app as { emit: (n: string) => void }).emit('ready')
  await vi.advanceTimersByTimeAsync(ms)
}
const CFG = { overlayKey: 'F1', windowTitle: 'PoE', shortcuts: [], stashScroll: true, logKeys: false, restoreClipboard: true, clientLog: 'a.txt', gameConfig: 'b.ini', appIcon: 'same' }

it('starts in this order, on each system', async () => {
  const all: Record<string, string[]> = {}
  for (const platform of ['win32', 'linux', 'darwin']) {
    await on(platform, async () => {
      vi.resetModules()
      h.prefs = { game: 'auto', lastGame: 'poe1', gpuDrawing: false }
      W.start()
      await start()
    })
    all[platform] = W.take()
  }
  vi.resetModules()
  h.prefs = { game: 'poe2', lastGame: 'poe2', gpuDrawing: true }
  W.start()
  await on('win32', () => start())
  all['graphics card on, game chosen'] = W.take().slice(0, 14)
  pin('startup', all)
})

it('a second copy exits; an elevated restart opens nothing', async () => {
  h.lock = false
  await import('../../../main/src/main')
  expect(W.take().map(l => l.slice(5))).toEqual(expect.arrayContaining(['app lock', 'app exit']))
  vi.resetModules()
  Object.assign(h, { lock: true, elevated: true })
  await start()
  const after = W.take()
  expect(after.slice(after.findIndex(l => l.includes('-- loaded')) + 1).map(l => l.slice(5))).toEqual(['elevate?'])
})

it('settings, sleep, the overlay key and the other game', async () => {
  await on('win32', () => start())
  W.take()
  const all: Record<string, string[]> = {}
  const step = async (name: string, fn: () => void, ms = 0) => { fn(); await vi.advanceTimersByTimeAsync(ms); all[name] = W.take() }
  await step('first settings', () => { W.server.page('CLIENT->MAIN::update-host-config', CFG) })
  await step('no game log, new icon', () => { W.server.page('CLIENT->MAIN::update-host-config', { ...CFG, wokeGameLog: false, appIcon: 'new' }) })
  await step('back from sleep', () => { (h.power as { emit: (n: string) => void }).emit('resume') }, 20_000)
  await step('back from sleep, the hook fails', () => { h.hookFails = 9; (h.power as { emit: (n: string) => void }).emit('resume') }, 60_000)
  h.hookFails = 0
  const tray = h.made.AppTray as { onResetOverlayKey: () => void }
  await step('overlay key reset, taken', () => { tray.onResetOverlayKey(); W.server.page('CLIENT->MAIN::update-host-config', { ...CFG, overlayKey: 'Shift + Space' }) }, 5000)
  await step('overlay key reset, no answer', () => { tray.onResetOverlayKey() }, 5000)
  await step('the other game starts', () => { (h.other as { onOther: (g: string) => void }).onOther('poe1') })
  await step('started twice', () => { (h.app as { emit: (n: string) => void }).emit('second-instance') })
  pin('startup-events', all)
})
