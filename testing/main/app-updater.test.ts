// The updater's wiring (main/src/AppUpdater.ts): what electron-updater's
// events show in the overlay, and when an install starts. The decisions
// themselves are in update-install.test.ts and rollback.test.ts; the fake
// game replaces the updater, so nothing else covers this glue.
import fs from 'fs'
import os from 'os'
import path from 'path'
import { EventEmitter } from 'events'
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'

const h = vi.hoisted(() => ({
  restartHook: null as null | (() => boolean),
  plainQuit: null as null | (() => void),
  skipped: null as string | null,
  whilePlaying: false,
  auto: true,
  lastUse: null as number | null,
  failed: null as string | null
}))

// main's own copy: testing/ has no electron-updater to resolve by name.
vi.mock('../../main/node_modules/electron-updater/out/main.js', async () => {
  const { EventEmitter } = await import('events')
  const autoUpdater = Object.assign(new EventEmitter(), {
    autoDownload: false,
    autoInstallOnAppQuit: false,
    logger: null as unknown,
    installerPath: null as string | null,
    quitAndInstallCalled: false,
    checkForUpdates: async () => null,
    downloadUpdate: async () => [] as string[],
    quitAndInstall (_silent: boolean, _runAfter: boolean) { this.quitAndInstallCalled = true }
  })
  return { autoUpdater }
})
vi.mock('electron', async (orig) => {
  const real = await orig<Record<string, unknown>>()
  return { ...real, BrowserWindow: { getFocusedWindow: () => null } }
})
vi.mock('../../main/src/woke/app-prefs', () => ({
  appPrefs: () => ({ autoUpdate: h.auto, updateWhilePlaying: h.whilePlaying }),
  canRestartApp: () => true,
  onRestartWithUpdate: (fn: () => boolean) => { h.restartHook = fn },
  onPlainQuit: (fn: () => void) => { h.plainQuit = fn }
}))
vi.mock('../../main/src/woke/rollback', async (orig) => {
  const real = await orig<typeof import('../../main/src/woke/rollback')>()
  class Rollback {
    active = false
    readyFile = null
    state = { phase: 'idle' }
    get skipped () { return h.skipped }
    async refresh () {}
    async install () { return false }
  }
  return {
    ...real,
    Rollback,
    writeUpdateNote: () => {},
    clearUpdateNote: () => {},
    takeUpdateNote: () => ({ shown: null, failed: h.failed })
  }
})
vi.mock('../../main/src/woke/overlay-use', () => ({
  lastOverlayUse: () => h.lastUse,
  noteOverlayUse: () => {}
}))
// The game is "running", so nothing installs by itself while a test runs.
vi.mock('../../main/src/woke/update-install', async (orig) => ({
  ...await orig<typeof import('../../main/src/woke/update-install')>(),
  isGameRunning: async () => true
}))

const { autoUpdater } = await import('../../main/node_modules/electron-updater/out/main.js') as unknown as {
  autoUpdater: EventEmitter & {
    autoDownload: boolean
    installerPath: string | null
    quitAndInstallCalled: boolean
    downloadUpdate: () => Promise<string[]>
    quitAndInstall: (silent: boolean, runAfter: boolean) => void
  }
}
const { AppUpdater } = await import('../../main/src/AppUpdater')

type Info = { state: string, version?: string }

function makeUpdater () {
  const sent: Info[] = []
  const actions = new Map<string, (p: { action: string }) => void>()
  const server = {
    sendEventTo: (_to: string, e: { name: string, payload: unknown }) => {
      if (e.name === 'MAIN->CLIENT::updater-state') sent.push(e.payload as Info)
    },
    onEventAnyClient: (name: string, cb: (p: { action: string }) => void) => { actions.set(name, cb) }
  }
  const log: string[] = []
  const updater = new AppUpdater(server as never, { write: (l: string) => { log.push(l) } } as never)
  const click = (action: string) => actions.get('CLIENT->MAIN::user-action')!({ action })
  return { updater, sent, log, click, last: () => sent[sent.length - 1] }
}

let installer: string
beforeEach(() => {
  vi.useFakeTimers()
  autoUpdater.removeAllListeners()
  autoUpdater.quitAndInstallCalled = false
  h.skipped = null
  h.restartHook = null
  h.whilePlaying = false
  h.auto = true
  h.lastUse = null
  h.failed = null
  installer = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'woke-updater-')), 'setup.exe')
  fs.writeFileSync(installer, 'MZ')
  autoUpdater.installerPath = installer
})
afterEach(() => {
  vi.useRealTimers()
  vi.restoreAllMocks()
})

describe('what the overlay is told', () => {
  it('follows a check: checking, available, then none', () => {
    const u = makeUpdater()
    autoUpdater.emit('checking-for-update')
    expect(u.last()).toEqual({ state: 'checking-for-update' })
    autoUpdater.emit('update-available', { version: '1.330.5' })
    expect(u.last()).toMatchObject({ state: 'update-available', version: '1.330.5' })
    autoUpdater.emit('update-not-available')
    expect(u.last()).toMatchObject({ state: 'update-not-available' })
  })

  it('a downloaded update stays on show through a later failed check', () => {
    const u = makeUpdater()
    autoUpdater.emit('update-downloaded', { version: '1.330.5' })
    expect(u.last()).toMatchObject({ state: 'update-downloaded', version: '1.330.5' })
    autoUpdater.emit('checking-for-update')
    autoUpdater.emit('error', new Error('net::ERR_INTERNET_DISCONNECTED'))
    expect(u.last()).toMatchObject({ state: 'update-downloaded', version: '1.330.5' })
    expect(u.log.some(l => l.includes('net::ERR_INTERNET_DISCONNECTED'))).toBe(true)
  })

  it('an error with nothing downloaded shows as an error', () => {
    const u = makeUpdater()
    autoUpdater.emit('error', new Error('404'))
    expect(u.last()).toMatchObject({ state: 'error' })
  })
})

describe('a version gone back from', () => {
  it('stays skipped, and a newer one downloads by hand', () => {
    h.skipped = '1.330.5'
    const download = vi.spyOn(autoUpdater, 'downloadUpdate')
    const u = makeUpdater()
    expect(autoUpdater.autoDownload).toBe(false)
    autoUpdater.emit('update-available', { version: '1.330.5' })
    expect(u.last()).toMatchObject({ state: 'update-not-available' })
    expect(download).not.toHaveBeenCalled()
    autoUpdater.emit('update-available', { version: '1.330.6' })
    expect(u.last()).toMatchObject({ state: 'update-available', version: '1.330.6' })
    expect(download).toHaveBeenCalledTimes(1)
  })
})

describe('switching automatic updates on', () => {
  // downloadUpdate is the stand-in above, so nothing is ever fetched.
  it('downloads the version already found right away, and says so', () => {
    h.auto = false
    const download = vi.spyOn(autoUpdater, 'downloadUpdate')
    const u = makeUpdater()
    autoUpdater.emit('update-available', { version: '1.330.5' })
    expect(u.last()).toMatchObject({ state: 'update-available', noDownloadReason: 'disabled-by-flag' })
    expect(download).not.toHaveBeenCalled()
    u.updater.setAutoDownload(true)
    expect(download).toHaveBeenCalledTimes(1)
    expect(u.last()).toEqual({ state: 'update-available', version: '1.330.5', noDownloadReason: null })
  })

  it('also after a later check failed', () => {
    h.auto = false
    const download = vi.spyOn(autoUpdater, 'downloadUpdate')
    const u = makeUpdater()
    autoUpdater.emit('update-available', { version: '1.330.5' })
    autoUpdater.emit('checking-for-update')
    autoUpdater.emit('error', new Error('net::ERR_INTERNET_DISCONNECTED'))
    u.updater.setAutoDownload(true)
    expect(download).toHaveBeenCalledTimes(1)
  })

  it('installs it on quit, never by itself this run, even just after the app opened', () => {
    h.auto = false
    const install = vi.spyOn(autoUpdater, 'quitAndInstall')
    const u = makeUpdater()
    u.updater.checkAtStartup()
    autoUpdater.emit('update-available', { version: '1.330.5' })
    u.updater.setAutoDownload(true)
    autoUpdater.emit('update-downloaded', { version: '1.330.5' })
    vi.advanceTimersByTime(20 * 60_000)
    expect(install).not.toHaveBeenCalled()
    expect(u.last()).toMatchObject({ state: 'update-downloaded', whenClosed: false, whenIdle: false })
    expect(autoUpdater.autoInstallOnAppQuit).toBe(true)
    expect(u.log.some(l => l.includes('automatic updates were just switched on, installs on quit'))).toBe(true)
    // Install now in Settings still does.
    u.click('update-and-restart')
    expect(install).toHaveBeenCalledTimes(1)
  })

  it('a failed download is tried again by switching off and on, and a check that finds it twice changes nothing', () => {
    h.auto = false
    const download = vi.spyOn(autoUpdater, 'downloadUpdate')
    const install = vi.spyOn(autoUpdater, 'quitAndInstall')
    const u = makeUpdater()
    autoUpdater.emit('update-available', { version: '1.330.5' })
    u.updater.setAutoDownload(true)
    autoUpdater.emit('error', new Error('net::ERR_CONNECTION_RESET'))
    u.updater.setAutoDownload(false)
    expect(download).toHaveBeenCalledTimes(1)
    u.updater.setAutoDownload(true)
    expect(download).toHaveBeenCalledTimes(2)
    autoUpdater.emit('checking-for-update')
    autoUpdater.emit('update-available', { version: '1.330.5' })
    autoUpdater.emit('update-downloaded', { version: '1.330.5' })
    u.updater.setAutoDownload(true)
    vi.advanceTimersByTime(20 * 60_000)
    expect(download).toHaveBeenCalledTimes(2)
    expect(install).not.toHaveBeenCalled()
    expect(u.last()).toMatchObject({ state: 'update-downloaded', version: '1.330.5' })
  })

  it('with Restart to update while playing on, it may install this run', () => {
    h.auto = false
    h.whilePlaying = true
    const u = makeUpdater()
    autoUpdater.emit('update-available', { version: '1.330.5' })
    u.updater.setAutoDownload(true)
    autoUpdater.emit('update-downloaded', { version: '1.330.5' })
    expect(u.last()).toMatchObject({ state: 'update-downloaded', whenIdle: true })
    expect(u.log.some(l => l.includes('just switched on'))).toBe(false)
  })

  it('downloads nothing with no version found, a skipped one, one downloaded, or when switched off', () => {
    const download = vi.spyOn(autoUpdater, 'downloadUpdate')
    h.auto = false
    const none = makeUpdater()
    none.updater.setAutoDownload(true)
    autoUpdater.emit('update-available', { version: '1.330.5' })
    autoUpdater.emit('update-not-available')
    none.updater.setAutoDownload(true)
    none.updater.setAutoDownload(false)
    autoUpdater.removeAllListeners()
    h.skipped = '1.330.5'
    const skipped = makeUpdater()
    autoUpdater.emit('update-available', { version: '1.330.5' })
    skipped.updater.setAutoDownload(true)
    autoUpdater.removeAllListeners()
    h.skipped = null
    const ready = makeUpdater()
    autoUpdater.emit('update-available', { version: '1.330.5' })
    autoUpdater.emit('update-downloaded', { version: '1.330.5' })
    ready.updater.setAutoDownload(true)
    expect(download).not.toHaveBeenCalled()
  })
})

describe('installing from the overlay', () => {
  it('starts the installer once, however many clicks', () => {
    const u = makeUpdater()
    const install = vi.spyOn(autoUpdater, 'quitAndInstall')
    autoUpdater.emit('update-downloaded', { version: '1.330.5' })
    u.click('update-and-restart')
    u.click('update-and-restart')
    expect(install).toHaveBeenCalledTimes(1)
    expect(install).toHaveBeenCalledWith(false, false)
  })

  it('does nothing with no update downloaded', () => {
    const u = makeUpdater()
    const install = vi.spyOn(autoUpdater, 'quitAndInstall')
    u.click('update-and-restart')
    expect(install).not.toHaveBeenCalled()
  })

  it('refuses an installer it can\'t read, and says why', () => {
    const u = makeUpdater()
    const install = vi.spyOn(autoUpdater, 'quitAndInstall')
    autoUpdater.emit('update-downloaded', { version: '1.330.5' })
    fs.writeFileSync(installer, '')
    u.click('update-and-restart')
    expect(install).not.toHaveBeenCalled()
    expect(u.log.some(l => l.includes('Not installing 1.330.5: installer is empty'))).toBe(true)
  })

  it('a restart from Settings installs the update and starts it again', () => {
    makeUpdater()
    const install = vi.spyOn(autoUpdater, 'quitAndInstall')
    autoUpdater.emit('update-downloaded', { version: '1.330.5' })
    expect(h.restartHook!()).toBe(true)
    expect(install).toHaveBeenCalledWith(true, true)
  })

  it('a restart with nothing downloaded is a plain restart', () => {
    makeUpdater()
    const install = vi.spyOn(autoUpdater, 'quitAndInstall')
    expect(h.restartHook!()).toBe(false)
    expect(install).not.toHaveBeenCalled()
  })

  it('quitting for an elevated copy installs nothing on the way out', () => {
    makeUpdater()
    const install = vi.spyOn(autoUpdater, 'quitAndInstall')
    autoUpdater.emit('update-downloaded', { version: '1.330.5' })
    h.plainQuit!()
    vi.runOnlyPendingTimers()
    expect(autoUpdater.autoInstallOnAppQuit).toBe(false)
    expect(h.restartHook!()).toBe(true)
    expect(install).not.toHaveBeenCalled()
  })
})

describe('installing with the game running', () => {
  it('an update ready on opening the app installs and starts again at once', () => {
    const u = makeUpdater()
    const install = vi.spyOn(autoUpdater, 'quitAndInstall')
    u.updater.checkAtStartup()
    autoUpdater.emit('update-downloaded', { version: '1.330.5' })
    expect(install).toHaveBeenCalledWith(true, true)
    expect(u.log.some(l => l.includes('Installing 1.330.5: the app just opened'))).toBe(true)
  })

  it('not once a hotkey was pressed: never mid price check', () => {
    const u = makeUpdater()
    const install = vi.spyOn(autoUpdater, 'quitAndInstall')
    u.updater.checkAtStartup()
    h.lastUse = Date.now()
    autoUpdater.emit('update-downloaded', { version: '1.330.5' })
    expect(install).not.toHaveBeenCalled()
  })

  it('not while the overlay has the mouse or keyboard', () => {
    const u = makeUpdater()
    u.updater.overlayInUse = () => true
    const install = vi.spyOn(autoUpdater, 'quitAndInstall')
    u.updater.checkAtStartup()
    autoUpdater.emit('update-downloaded', { version: '1.330.5' })
    expect(install).not.toHaveBeenCalled()
  })

  it('not a version that was installed by itself last run and didn\'t take', () => {
    h.failed = '1.330.5'
    const u = makeUpdater()
    u.updater.showUpdateNote()
    const install = vi.spyOn(autoUpdater, 'quitAndInstall')
    u.updater.checkAtStartup()
    autoUpdater.emit('update-downloaded', { version: '1.330.5' })
    expect(install).not.toHaveBeenCalled()
    // Nor does the overlay promise it.
    expect(u.last()).toMatchObject({ state: 'update-downloaded', whenClosed: false, whenIdle: false })
    // A newer one still does.
    autoUpdater.emit('update-available', { version: '1.330.6' })
    autoUpdater.emit('update-downloaded', { version: '1.330.6' })
    expect(install).toHaveBeenCalledWith(true, true)
  })

  it('later on, only with Restart to update while playing, once the overlay sat unused', () => {
    const u = makeUpdater()
    const install = vi.spyOn(autoUpdater, 'quitAndInstall')
    h.lastUse = Date.now()
    autoUpdater.emit('update-downloaded', { version: '1.330.5' })
    expect(u.last()).toMatchObject({ state: 'update-downloaded', whenIdle: false })
    vi.advanceTimersByTime(10 * 60_000)
    expect(install).not.toHaveBeenCalled()
    h.whilePlaying = true
    h.lastUse = Date.now()
    u.updater.refreshDownloaded()
    expect(u.last()).toMatchObject({ state: 'update-downloaded', whenIdle: true })
    vi.advanceTimersByTime(60_000)
    expect(install).not.toHaveBeenCalled()
    vi.advanceTimersByTime(3 * 60_000)
    expect(install).toHaveBeenCalledWith(true, true)
  })
})
