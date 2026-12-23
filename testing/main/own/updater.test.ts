// main/src/AppUpdater.ts: when it checks, and who gets updates by itself. What
// it does with a found update is in app-updater.test.ts.
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { on, pin } from './pin'
import { W } from './world'

const h = vi.hoisted(() => ({ autoUpdate: true }))
vi.mock('../../../main/node_modules/electron-updater/out/main.js', async () => {
  const { EventEmitter } = await import('events')
  const { W } = await import('./world')
  return { autoUpdater: Object.assign(new EventEmitter(), { autoDownload: null, checkForUpdates: async () => { W.rec('check'); throw new Error('offline') }, downloadUpdate: async () => { W.rec('download') }, quitAndInstall () { W.rec('install') } }) }
})
vi.mock('../../../main/src/woke/app-prefs', () => ({ appPrefs: () => ({ autoUpdate: h.autoUpdate }), canRestartApp: () => true, onRestartWithUpdate () {}, onPlainQuit () {} }))
vi.mock('../../../main/src/woke/rollback', async (orig) => ({
  ...await orig<object>(),
  Rollback: class { active = false; readyFile = null; state = { phase: 'idle' }; skipped = null; async refresh (force?: boolean) { W.rec(`rollback refresh ${String(force)}`) } }
}))
const { autoUpdater } = await import('../../../main/node_modules/electron-updater/out/main.js') as unknown as { autoUpdater: { autoDownload: unknown, removeAllListeners: () => void, emit: (n: string, ...a: unknown[]) => void } }
const { AppUpdater } = await import('../../../main/src/AppUpdater')

const argv = [...process.argv]
beforeEach(() => { vi.useFakeTimers({ now: 1_700_000_000_000 }) })
afterEach(() => { vi.useRealTimers(); process.argv = [...argv]; delete process.env.PORTABLE_EXECUTABLE_DIR })

it('checks once at start, every 6 hours, and when asked', async () => {
  const HOUR = 3_600_000
  W.start()
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const u = new AppUpdater(W.server as any, W.logger as any)
  const all: Record<string, unknown> = { info: u.info, created: W.take() }
  await vi.advanceTimersByTimeAsync(6 * HOUR - 1)
  all['before 6 hours'] = W.take()
  await vi.advanceTimersByTimeAsync(6 * HOUR + 1)
  all['12 hours'] = W.take()
  u.checkAtStartup()
  u.checkAtStartup()
  await vi.advanceTimersByTimeAsync(0)
  all.start = W.take()
  W.server.page('CLIENT->MAIN::user-action', { action: 'check-for-update' })
  W.server.page('CLIENT->MAIN::user-action', { action: 'quit' })
  W.server.page('CLIENT->MAIN::user-action', { action: 'update-and-restart' })
  await vi.advanceTimersByTimeAsync(0)
  all.asked = W.take()
  pin('updater-checks', all)
})

it('who updates by itself, and why not', async () => {
  const all: Record<string, unknown> = {}
  for (const [name, set] of Object.entries<() => string>({
    installed: () => 'win32',
    portable: () => { process.env.PORTABLE_EXECUTABLE_DIR = 'C:/x'; return 'win32' },
    Mac: () => 'darwin',
    Linux: () => 'linux',
    '--no-updates': () => { process.argv.push('--no-updates'); return 'win32' },
    'turned off in setup': () => { h.autoUpdate = false; return 'win32' }
  })) {
    W.start()
    autoUpdater.removeAllListeners()
    await on(set(), () => {
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      const u = new AppUpdater(W.server as any, W.logger as any)
      const download = autoUpdater.autoDownload
      autoUpdater.emit('update-available', { version: '9.9.9' })
      const found = u.info
      u.setAutoDownload(true)
      all[name] = { reason: found, download, 'then turned on': [u.noAutoUpdatesReason, autoUpdater.autoDownload, W.take().some(l => l.endsWith(' download'))] }
    })
    process.argv = [...argv]
    delete process.env.PORTABLE_EXECUTABLE_DIR
    h.autoUpdate = true
  }
  pin('updater-reasons', all)
  expect(Object.keys(all)).toHaveLength(6)
})
