// main/src/AppTray.ts and RemoteLogger.ts: the tray's menu and what its items
// do, and the log the pages see.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { on, pin } from './pin'
import { W } from './world'

const h = vi.hoisted(() => ({ prefs: { alwaysAdmin: false, gpuDrawing: false }, listeners: [] as Array<() => void>, offer: true }))
vi.mock('electron', async (orig) => {
  const { W, electronParts } = await import('./world')
  const image = (name: string) => ({ name, isEmpty: () => name === '', resize: (o: unknown) => image(`${name} ${W.json(o)}`) })
  const real = await orig<{ app: object }>()
  return {
    ...real,
    ...electronParts,
    app: Object.assign(Object.create(Object.getPrototypeOf(real.app)), real.app, { quit () { W.rec('quit') }, getVersion: () => '1.2.3', getPath: () => 'C:/data' }),
    nativeImage: { createFromPath: (p: string) => image(p.replace(/\\/g, '/').split('/').pop()!) },
    dialog: { showMessageBox (o: unknown) { W.rec(`message ${W.json(o)}`) } },
    Tray: class {
      constructor (i: { name: string }) { W.rec(`tray icon ${i.name}`) }
      setImage (i: { name: string }) { W.rec(`tray new icon ${i.name}`) }
      setToolTip (t: string) { W.rec(`tray tip ${t}`) }
      displayBalloon (o: unknown) { W.rec(`tray balloon ${W.json(o)}`) }
      setContextMenu (m: Array<Record<string, unknown>>) { menu = m; W.rec(`tray menu ${m.map(i => i.type === 'separator' ? '--' : `${String(i.label)}${i.enabled === false ? ' (off)' : ''}${i.type === 'checkbox' ? ` [${i.checked ? 'x' : ' '}]` : ''}`).join(' | ')}`) }
    }
  }
})
vi.mock('../../../main/src/woke/app-prefs', async () => {
  const { W } = await import('./world')
  return {
    appPrefs: () => h.prefs,
    canRestartApp: () => true,
    onAppPrefsChange: (fn: () => void) => { h.listeners.push(fn) },
    restartApp: () => { W.rec('restart') },
    setAppPrefs: (p: object) => { W.rec(`prefs ${W.json(p)}`); Object.assign(h.prefs, p); for (const fn of h.listeners) fn() }
  }
})
vi.mock('../../../main/src/woke/run-as-admin', async () => {
  const { W } = await import('./world')
  return { canOffer: () => h.offer, knownRights: () => null, probeRights: async () => {}, restartAsAdmin: async () => { W.rec('restart as admin') } }
})
let menu: Array<Record<string, unknown>> = []
const { AppTray } = await import('../../../main/src/AppTray')
const { Logger } = await import('../../../main/src/RemoteLogger')

beforeEach(() => {
  vi.useFakeTimers({ now: 1_700_000_000_000 })
  W.start()
  h.listeners.length = 0
  Object.assign(h.prefs, { alwaysAdmin: false, gpuDrawing: false })
  h.offer = true
})
afterEach(() => { vi.useRealTimers(); delete process.env.VITE_DEV_SERVER_URL; delete process.env.WOKE_DEV_BRANCH })

const click = (label: string) => { W.rec(`click ${label}`); (menu.find(i => String(i.label).startsWith(label))!.click as () => void)() }

describe('the tray', () => {
  it('its icon, tip, menu and items', async () => {
    const all: Record<string, string[]> = {}
    for (const platform of ['win32', 'linux', 'darwin']) {
      await on(platform, () => {
        W.start()
        // eslint-disable-next-line @typescript-eslint/no-explicit-any
        const tray = new AppTray(W.server as any)
        tray.notify('Title', 'Text')
        tray.refreshIcon()
        all[platform] = W.take()
      })
    }
    await on('win32', async () => {
      W.start()
      h.listeners.length = 0
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      const tray = new AppTray(W.server as any)
      tray.serverPort = 8585
      tray.onRunSetup = () => { W.rec('setup') }
      tray.onResetOverlayKey = () => { W.rec('reset key') }
      tray.overlayKey = 'F1'
      tray.overlayKey = 'F1'
      tray.setStatus('attached')
      tray.setStatus('attached')
      tray.rollbackItem = () => ({ label: 'Go back to 1.2.2', click: () => { W.rec('go back') } })
      tray.rebuildMenu()
      for (const label of ['Settings/League', 'Open in Browser', 'Reset overlay key', 'Run setup again', 'Draw with', 'Go back', 'Open config folder', 'Quit']) click(label)
      tray.setStatus('needs-admin')
      await vi.advanceTimersByTimeAsync(0)
      click('Restart as admin')
      click('Always start as admin')
      tray.setStatus('waiting')
      click('Always start as admin')
      tray.notifyAlreadyRunning()
      for (const action of ['check-for-update', 'quit']) { W.rec(`page: ${action}`); W.server.page('CLIENT->MAIN::user-action', { action }) }
      process.env.VITE_DEV_SERVER_URL = 'x'
      tray.rebuildMenu()
      process.env.WOKE_DEV_BRANCH = 'b'.repeat(200)
      tray.rebuildMenu()
      all.used = W.take()
    })
    pin('tray', all)
  })
})

describe('the log', () => {
  it('stamps each line, keeps it and sends it to the pages', () => {
    const log = new Logger(W.server as never)
    log.write('one')
    log.write('two\nlines')
    const stamp = new Date().toLocaleTimeString()
    expect(log.history).toBe(`[${stamp}] one\n[${stamp}] two\nlines\n`)
    expect(W.take()).toEqual([
      `   0 send broadcast MAIN->CLIENT::log-entry ${JSON.stringify({ message: `[${stamp}] one\n` })}`,
      `   0 send broadcast MAIN->CLIENT::log-entry ${JSON.stringify({ message: `[${stamp}] two\nlines\n` })}`
    ])
  })

  it('drops its oldest lines past 256 KB, whole lines only', () => {
    const log = new Logger({ sendEventTo () {} } as never)
    for (let i = 0; i < 3000; i++) log.write(`${i} ${'x'.repeat(90)}`)
    expect(log.history.length).toBeLessThanOrEqual(256 * 1024)
    expect(log.history.length).toBeGreaterThan(128 * 1024 - 200)
    expect(log.history).toMatch(/^\[[^\]]+\] \d+ x+\n/)
    expect(log.history.endsWith(`2999 ${'x'.repeat(90)}\n`)).toBe(true)
  })
})
