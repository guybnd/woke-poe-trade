import { app, BrowserWindow, net } from 'electron'
import { autoUpdater } from 'electron-updater'
import type { UpdateInfo } from '../../ipc/types'
import type { Logger } from './RemoteLogger'
import type { ServerEvents } from './server'
import type { GameWindow } from './windowing/GameWindow'
import { appPrefs, canRestartApp, onPlainQuit, onRestartWithUpdate } from './woke/app-prefs'
import {
  GAME_CLOSED_GRACE_MS, NO_AUTO_INSTALL_ARG, RECHECK_MS, VERDICT_TEXT, afterEvent, describeUpdateError,
  installGate, installVerdict, installerLogFailure, installerProblem, isGameRunning, isSpawnFailure, quitInstallAllowed, relaunchArgs, restartVerdict, stillClosed,
  type InstallVerdict, type RestartVerdict, type UpdaterEvent
} from './woke/update-install'
import { lastOverlayUse } from './woke/overlay-use'
import { Rollback, clearUpdateNote, isSkipped, takeUpdateNote, trayEntry, writeUpdateNote } from './woke/rollback'
import type { WokeRollbackState, WokeUpdateCheck } from '../../ipc/woke-ops'
import { checkLatestRelease, fromUpdaterInfo } from './woke/update-check'

// electron-updater keeps these protected; read only, for the checks below.
interface UpdaterInternals { installerPath?: string | null, quitAndInstallCalled?: boolean }
const internals = () => autoUpdater as unknown as UpdaterInternals

/** Finds, downloads and installs new versions, and tells the pages how far it is. */
export class AppUpdater {
  private _info: UpdateInfo = { state: 'initial' }
  private isRestarting = false
  private checkedAtStartup = false
  // What the updater was doing, and towards which version, for the log.
  private stage = 'checking for updates'
  private target: string | null = null
  // Installing while the game is closed (update-install.ts).
  private gameAttached = false
  private gameSeenAt = Date.now()
  private recheck: ReturnType<typeof setInterval> | undefined
  private lastVerdict: InstallVerdict | 'blocked' | 'failed-before' | 'next-start' | null = null
  // The version downloaded and waiting to install. Kept apart from
  // info, so a later failed check doesn't hide it (afterEvent).
  private downloaded: string | null = null
  // An install has started and the app is quitting for it.
  private quitPending = false
  // An installer failed to start last run: install on quit only.
  private autoInstallBlocked = process.argv.includes(NO_AUTO_INSTALL_ARG)
  // The player's automatic updates (setup, --no-updates, portable).
  // autoUpdater.autoDownload is this, except while a version is skipped:
  // then each newer version is downloaded by hand (onAvailable).
  private autoWanted = false
  private loggedSkip: string | null = null
  // A plain restart was chosen; nothing installs on this quit.
  private plainRestart = false
  // When the startup check began: an update ready soon after installs
  // straight away, before the overlay is used (restartVerdict).
  private launchAt: number | null = null
  // A version installed by itself last run that didn't take: not
  // installed by itself again this run (else every start would try it).
  private failedAuto: string | null = null
  // A newer version the last check found, not downloaded yet.
  private available: string | null = null
  // The version downloading because automatic updates were just switched
  // on (setAutoDownload). It installs on quit, never by itself this run:
  // turning a switch on mustn't restart the app a minute later.
  private nextStart: string | null = null
  // Going back to the previous release (rollback.ts).
  readonly rollback: Rollback
  // The tray's notifications and menu (set in main.ts).
  notify: (title: string, body: string) => void = () => {}
  onTrayChange: () => void = () => {}
  // The overlay has the mouse or keyboard (set in main.ts).
  overlayInUse: () => boolean = () => false

  public noAutoUpdatesReason:
    // This copy can't replace itself (portable, Mac).
    | 'not-supported'
    // Turned off: --no-updates, or in setup.
    | 'disabled-by-flag'
    | null = null

  get info () { return this._info }
  private set info (info: UpdateInfo) {
    this._info = info
    this.server.sendEventTo('broadcast', { name: 'MAIN->CLIENT::updater-state', payload: info })
  }

  constructor (
    private server: ServerEvents,
    private logger: Logger
  ) {
    // Every 6 hours; the feed is this fork's GitHub releases
    // (publish settings in electron-builder.yml).
    setInterval(() => { this.check() }, 6 * 60 * 60 * 1000)
    server.onEventAnyClient('CLIENT->MAIN::user-action', ({ action }) => {
      if (action === 'check-for-update') {
        this.check()
      } else if (action === 'update-and-restart') {
        // Quitting now waits for a save, so a second click can land before
        // it's done, and would start the installer twice.
        if (!this.downloaded || !this.gate('update')) return
        if (!this.installerOk()) return
        this.isRestarting = true
        this.logger.write(`info [AppUpdater] Installing ${this.downloaded}: asked from the overlay.`)
        this.install(false, false)
      }
    })

    // Electron-updater's own steps (feed, download, installer) in the
    // app's log. Its errors come with the stack.
    autoUpdater.logger = {
      info: (m?: unknown) => {
        this.logger.write(`info [AppUpdater] ${String(m)}`)
        if (this.stage === 'installing' && installerLogFailure(String(m))) this.installFailed()
      },
      warn: (m?: unknown) => { this.logger.write(`warn [AppUpdater] ${String(m)}`) },
      error: (m?: unknown) => { this.logger.write(`error [AppUpdater] ${String(m)}`) },
      debug: () => {}
    }

    // Who updates by itself.
    this.autoWanted = !process.env.PORTABLE_EXECUTABLE_DIR

    if (!this.autoWanted || process.platform === 'darwin') {
      this.noAutoUpdatesReason = 'not-supported'
    } else if (process.argv.includes('--no-updates') || !appPrefs().autoUpdate) {
      // Also off when the player turned automatic updates off in setup.
      this.autoWanted = false
      this.noAutoUpdatesReason = 'disabled-by-flag'
    }
    this.rollback = new Rollback(
      (line) => { this.logger.write(line) },
      () => { this.rollbackChanged() },
      canRestartApp() && !process.env.PORTABLE_EXECUTABLE_DIR
    )
    this.applyAutoDownload()
    // A rollback waiting for the game to close installs on quit too, like an update.
    // Registered before electron-updater's own quit handler (added at the first
    // download), so this runs first: install-on-quit is settled here, at the
    // moment of quitting, and never runs alongside a rollback's installer.
    app.once('quit', () => {
      this.syncQuitInstall()
      if (this.rollback.readyFile && !this.isRestarting && !this.plainRestart) void this.rollback.install(false)
    })

    autoUpdater.on('checking-for-update', () => {
      if (!this.apply({ type: 'checking' })) return
      this.stage = 'checking for updates'
      this.info = { state: 'checking-for-update' }
    })
    autoUpdater.on('update-available', (info) => {
      // The version gone back from (and older) stays skipped.
      const skip = this.rollback.skipped
      if (isSkipped(info.version, skip)) {
        if (this.loggedSkip !== info.version) {
          this.loggedSkip = info.version
          this.logger.write(`info [AppUpdater] Skipping ${info.version}: went back from it.`)
        }
        if (!this.downloaded) this.info = { state: 'update-not-available', checkedAt: Date.now() }
        return
      }
      if (!this.apply({ type: 'available', version: info.version })) return
      this.target = info.version
      this.available = info.version
      if (this.autoWanted) this.stage = 'downloading'
      // No progress while it downloads: electron-builder reports none (its issue 2521).
      this.info = { state: 'update-available', version: info.version, noDownloadReason: this.noAutoUpdatesReason }
      // Newer than the skipped version: downloads as usual, started here
      // since autoDownload is off while skipping.
      if (skip && this.autoWanted) autoUpdater.downloadUpdate().catch(() => {})
    })
    autoUpdater.on('update-not-available', () => {
      this.available = null
      if (!this.apply({ type: 'not-available' })) return
      this.info = { state: 'update-not-available', checkedAt: Date.now() }
    })
    autoUpdater.on('error', (err: Error) => {
      const failedInstall = this.stage === 'installing' && isSpawnFailure(err, internals().installerPath)
      this.logger.write(`error [AppUpdater] ${describeUpdateError(err, this.stage, app.getVersion(), this.target)}`)
      if (failedInstall) this.installFailed()
      if (!this.apply({ type: 'error', installing: failedInstall })) {
        // A failed check: the downloaded update is still there to install.
        if (!this.quitPending) this.stage = 'waiting to install'
        return
      }
      this.info = { state: 'error', checkedAt: Date.now() }
    })
    autoUpdater.on('update-downloaded', (info) => {
      this.downloaded = info.version
      this.available = null
      // On while electron-updater registers its quit handler, right after
      // this event; then settled (off while a rollback is under way). The
      // quit listener above settles it again at the moment of quitting.
      autoUpdater.autoInstallOnAppQuit = true
      setImmediate(() => { this.syncQuitInstall() })
      this.target = info.version
      this.stage = 'waiting to install'
      this.info = this.downloadedInfo(info.version)
      this.waitForGameClosed()
    })
    // A restart asked for in Settings or the tray installs the update and
    // starts the new version, instead of racing the installer.
    // An installer that can't be read means a plain restart instead, with
    // install-on-quit off so electron-updater can't start it under the new copy.
    onRestartWithUpdate(() => {
      if (this.rollback.readyFile) {
        if (this.isRestarting) return true
        this.isRestarting = true
        this.logger.write('info [AppUpdater] Going back: restart asked for.')
        void this.installRollback(true).then((ok) => {
          if (ok) return
          // A plain restart: nothing may install under the new copy, and
          // tryInstall must not start anything while it quits.
          this.isRestarting = true
          this.plainRestart = true
          this.syncQuitInstall()
          app.relaunch({ args: relaunchArgs(process.argv, false) })
          app.quit()
        })
        return true
      }
      if (this.isRestarting) return true
      // No update, or a rollback still downloading: a plain restart.
      if (!this.downloaded || !this.gate('update')) {
        this.isRestarting = true
        this.plainRestart = true
        this.syncQuitInstall()
        return false
      }
      if (!this.installerOk()) {
        this.isRestarting = true
        this.plainRestart = true
        this.syncQuitInstall()
        return false
      }
      this.isRestarting = true
      this.logger.write(`info [AppUpdater] Installing ${this.downloaded}: restart asked for.`)
      this.install(true, true)
      return true
    })
    // An elevated copy takes over (run-as-admin.ts): quit without installing.
    // It installs on its own quit instead.
    onPlainQuit(() => {
      this.isRestarting = true
      this.plainRestart = true
      this.syncQuitInstall()
    })
  }

  // The setup window's "Install updates automatically" switch.
  setAutoDownload (on: boolean) {
    if (this.noAutoUpdatesReason === 'not-supported' || process.argv.includes('--no-updates')) return
    this.autoWanted = on
    this.applyAutoDownload()
    this.noAutoUpdatesReason = on ? null : 'disabled-by-flag'
    this.refreshDownloaded()
    if (on) this.downloadFound()
  }

  // The version already found downloads now, not at the next check up to 6
  // hours later (Guy's pick, 2026-12-23).
  private downloadFound () {
    const version = this.available
    if (!version || this.downloaded || this.quitPending) return
    this.nextStart = version
    this.target = version
    this.stage = 'downloading'
    this.info = { state: 'update-available', version, noDownloadReason: null }
    // One already under way is joined, not started twice (electron-updater).
    autoUpdater.downloadUpdate().catch(() => {}) // handled by the error event
  }

  // Settings' "Restart to update while playing" changed.
  refreshDownloaded () {
    if (this.downloaded && this._info.state === 'update-downloaded') this.info = this.downloadedInfo(this.downloaded)
    if (this.downloaded && this.selfInstall(this.downloaded)) this.waitForGameClosed()
  }

  // electron-updater installs the downloaded update on quit only with this on.
  // Never while a rollback is under way: two installers would run at once.
  private syncQuitInstall () {
    autoUpdater.autoInstallOnAppQuit = quitInstallAllowed({
      downloaded: this.downloaded != null,
      rollbackActive: this.rollback.active,
      plainRestart: this.plainRestart
    })
  }

  // Update notice E: what the overlay says about a downloaded update. It only
  // installs by itself while the game is closed when automatic updates are on
  // and this run may install by itself; otherwise it says "when you quit".
  private downloadedInfo (version: string): UpdateInfo {
    return {
      state: 'update-downloaded',
      version,
      whenClosed: this.selfInstall(version),
      whenIdle: this.selfInstall(version) && appPrefs().updateWhilePlaying === true,
      // Restart now / Install now are hidden while going back.
      blocked: this.rollback.active
    }
  }

  // This run may install the version by itself (else only on quit or Restart now).
  private selfInstall (version: string): boolean {
    return this.autoWanted && !this.autoInstallBlocked && canRestartApp() && version !== this.failedAuto && !this.waitsForStart(version)
  }

  // Switched on this run, so it waits for the next start, unless you also
  // asked for restarts while playing.
  private waitsForStart (version: string | null): boolean {
    return version != null && version === this.nextStart && !appPrefs().updateWhilePlaying
  }

  private gate (job: 'update' | 'rollback'): boolean {
    const open = installGate({ job, restarting: this.isRestarting, plainRestart: this.plainRestart, rollbackActive: this.rollback.active })
    if (!open && job === 'update' && this.rollback.active && !this.isRestarting) {
      this.logger.write('info [AppUpdater] Not installing the update: going back to the previous version.')
    }
    return open
  }

  private applyAutoDownload () {
    autoUpdater.autoDownload = this.autoWanted && !this.rollback.skipped
  }

  // Update notice E. Once, on the first start after an update that
  // installed by itself.
  showUpdateNote () {
    const { shown, failed } = takeUpdateNote(app.getVersion())
    if (shown) this.notify(`Updated to ${shown}`, 'Installed by itself. Release notes are in Settings › About.')
    if (failed) {
      this.failedAuto = failed
      this.logger.write(`warn [AppUpdater] ${failed} was installed by itself last run but ${app.getVersion()} is running: not installing it by itself again this run.`)
    }
  }

  // ---------- Going back (Settings › About, tray) ----------

  async rollbackState (): Promise<WokeRollbackState> {
    await this.rollback.refresh()
    return this.rollback.state
  }

  startRollback (fromTray = false): WokeRollbackState {
    const target = this.rollback.previous
    const current = app.getVersion()
    if (fromTray && target) this.notify(`Going back to ${target}`, `Installs when Path of Exile is closed. ${current} will be skipped.`)
    void this.rollback.start().then(() => {
      const s = this.rollback.state
      if (s.phase === 'failed') this.notify(`Couldn't go back to ${s.target ?? 'the previous version'}`, s.error ?? '')
    })
    return this.rollback.state
  }

  cancelRollback (): WokeRollbackState {
    this.rollback.cancel()
    return this.rollback.state
  }

  undoSkip (): WokeRollbackState {
    this.rollback.undoSkip()
    this.check()
    return this.rollback.state
  }

  // The tray's entry: "Go back to X" or "Stop going back to X".
  trayRollbackItem (): { label: string, click: () => void } | null {
    const entry = trayEntry(this.rollback.state)
    if (!entry) return null
    return {
      label: entry.label,
      click: () => { if (entry.action === 'cancel') this.cancelRollback(); else this.startRollback(true) }
    }
  }

  private rollbackChanged () {
    this.applyAutoDownload()
    const ready = this.rollback.readyFile != null
    this.syncQuitInstall()
    if (this.downloaded && this._info.state === 'update-downloaded' && this._info.blocked !== this.rollback.active) {
      this.info = this.downloadedInfo(this.downloaded)
    }
    this.server.sendEventTo('broadcast', {
      name: 'MAIN->CLIENT::woke-event',
      payload: { topic: 'rollback-state', data: this.rollback.state }
    })
    this.onTrayChange()
    if (ready) this.waitForGameClosed()
  }

  // Starts the rollback's installer and quits; false (and the app keeps
  // running) when it didn't start.
  private async installRollback (runAfter: boolean): Promise<boolean> {
    this.stopWaiting()
    this.syncQuitInstall()
    const ok = await this.rollback.install(runAfter)
    if (ok) {
      app.quit()
      return true
    }
    this.isRestarting = false
    const s = this.rollback.state
    this.notify(`Couldn't go back to ${s.target ?? 'the previous version'}`, s.error ?? '')
    this.syncQuitInstall()
    if (this.downloaded) this.waitForGameClosed()
    return false
  }

  // The game window, the quick signal that the game is open. The process
  // check below still runs, since the window is only found by its title.
  watchGame (poeWindow: GameWindow) {
    poeWindow.onAttach(() => {
      this.gameAttached = true
      this.gameSeenAt = Date.now()
    })
    poeWindow.onDetach(() => {
      this.gameAttached = false
      this.gameSeenAt = Date.now()
      if (this.downloaded || this.rollback.readyFile) {
        setTimeout(() => { void this.tryInstall() }, GAME_CLOSED_GRACE_MS + 5_000)
      }
    })
  }

  // Applies an updater event to the waiting download; false when the event
  // mustn't replace what the overlay shows (the update is still ready).
  private apply (ev: UpdaterEvent): boolean {
    const next = afterEvent(this.downloaded, ev)
    if (this.downloaded && !next.downloaded) {
      this.logger.write(`info [AppUpdater] ${this.downloaded} no longer waits to install.`)
      if (!this.rollback.readyFile) this.stopWaiting()
    }
    this.downloaded = next.downloaded
    // Nor on quit: a pulled release, a failed install. A newer download turns it back on.
    this.syncQuitInstall()
    return next.show
  }

  private installerOk (): boolean {
    const problem = installerProblem(internals().installerPath)
    if (problem) this.logger.write(`error [AppUpdater] Not installing ${this.downloaded ?? 'the update'}: ${problem}.`)
    return problem == null
  }

  // electron-updater spawns the installer without waiting and quits right
  // away, so a failed spawn arrives as an error while the app is quitting.
  private install (silent: boolean, runAfter: boolean) {
    this.stage = 'installing'
    this.quitPending = false
    try {
      autoUpdater.quitAndInstall(silent, runAfter)
    } catch (e) {
      this.logger.write(`error [AppUpdater] ${describeUpdateError(e, this.stage, app.getVersion(), this.target)}`)
    }
    // Set only once the installer has been started; a refusal before that
    // (no installer) doesn't quit.
    this.quitPending = internals().quitAndInstallCalled === true
    if (!this.quitPending) {
      this.isRestarting = false
      this.stage = this.downloaded ? 'waiting to install' : 'checking for updates'
    }
  }

  // The installer didn't start: a spawn error event, or electron-updater's
  // ENOENT log line (installerLogFailure). An EACCES/UNKNOWN start is retried
  // through elevate.exe and counts only if that spawn fails too; a UAC prompt
  // the player declines can't be seen from here, and leaves the app closed.
  // If the app is already quitting for it, start
  // the app again (no installer runs, so nothing races it), without automatic
  // installs this time, so a blocked installer can't loop.
  private installFailed () {
    if (!this.quitPending && !this.isRestarting) return
    this.logger.write(`error [AppUpdater] The installer didn't start: ${internals().installerPath ?? 'no installer path'}`)
    if (this.quitPending) {
      // The app is quitting: it stays "restarting", and as a plain restart
      // nothing else (a rollback's installer on quit, tryInstall) starts
      // under the relaunched copy.
      this.plainRestart = true
      this.syncQuitInstall()
      if (canRestartApp()) {
        this.logger.write('info [AppUpdater] Starting the app again without the update.')
        app.relaunch({ args: relaunchArgs(process.argv, true) })
      }
    } else {
      this.isRestarting = false
    }
    this.quitPending = false
  }

  private waitForGameClosed () {
    if (this.recheck) return
    this.recheck = setInterval(() => { void this.tryInstall() }, RECHECK_MS)
    void this.tryInstall()
  }

  // Installs a waiting rollback (first) or downloaded update if the game is
  // closed and nobody is using the overlay; otherwise logs why not (once per
  // reason) and waits.
  private tryInstall = async () => {
    if (this.isRestarting || this.plainRestart) return
    const job = this.rollback.readyFile ? 'rollback' : this.downloaded ? 'update' : null
    if (!job || !installGate({ job, restarting: this.isRestarting, plainRestart: this.plainRestart, rollbackActive: this.rollback.active })) return
    if (job === 'update' && this.autoInstallBlocked) {
      this.logVerdict('blocked')
      return
    }
    if (job === 'update' && this.downloaded === this.failedAuto) {
      this.logVerdict('failed-before')
      return
    }
    if (job === 'update' && this.waitsForStart(this.downloaded)) {
      this.logVerdict('next-start')
      return
    }
    if (job === 'update') {
      const restart = this.restartNow()
      if (restart) {
        await this.installUpdate(restart)
        return
      }
    }
    const gameRunning = this.gameAttached ? true : await isGameRunning()
    if (gameRunning !== false) this.gameSeenAt = Date.now()
    const verdict = installVerdict({
      updateReady: true,
      // A rollback was asked for by the player.
      autoUpdate: job === 'rollback' || this.autoWanted,
      canRestart: canRestartApp(),
      installing: this.isRestarting,
      gameRunning,
      gameSeenAt: this.gameSeenAt,
      appFocused: BrowserWindow.getFocusedWindow() != null,
      now: Date.now()
    })
    this.logVerdict(verdict)
    if (verdict !== 'install') return
    // Once more, right before: the game may have started in the meantime.
    const again = await isGameRunning()
    if (!stillClosed(gameRunning, again, this.gameAttached)) {
      this.gameSeenAt = Date.now()
      this.logVerdict('game-running')
      return
    }
    if (!installGate({ job, restarting: this.isRestarting, plainRestart: this.plainRestart, rollbackActive: this.rollback.active })) return
    if (job === 'rollback') {
      if (!this.rollback.readyFile) return
      this.isRestarting = true
      this.logger.write(`info [AppUpdater] Going back to ${this.rollback.state.target ?? ''}: Path of Exile is closed.`)
      await this.installRollback(true)
      return
    }
    if (this.downloaded === this.failedAuto) return
    await this.installUpdate('closed')
  }

  // Launch or idle restart, or null (restartVerdict). Cheap: no process check.
  private restartNow (): RestartVerdict | null {
    if (!this.downloaded || this.downloaded === this.failedAuto) return null
    return restartVerdict({
      autoUpdate: this.autoWanted,
      whilePlaying: appPrefs().updateWhilePlaying === true,
      canRestart: canRestartApp(),
      blocked: this.autoInstallBlocked,
      launchAt: this.launchAt,
      lastUseAt: lastOverlayUse(),
      inUse: this.overlayInUse() || BrowserWindow.getFocusedWindow() != null,
      now: Date.now()
    })
  }

  private async installUpdate (why: RestartVerdict | 'closed') {
    if (!this.downloaded) return
    this.stopWaiting()
    // Left for the next normal start (or quit), which checks again.
    if (!this.installerOk()) return
    this.isRestarting = true
    const reason = why === 'closed'
      ? 'Path of Exile is closed'
      : why === 'launch' ? 'the app just opened, overlay not used yet' : 'overlay unused for a while (restart while playing is on)'
    this.logger.write(`info [AppUpdater] Installing ${this.downloaded}: ${reason}.`)
    if (why !== 'closed') this.notify(`Updating to ${this.downloaded}`, 'The overlay closes and starts again once it has installed.')
    // Update notice E: "Updated to X" on the next start, if it ran.
    writeUpdateNote(this.downloaded)
    this.install(true, true)
    if (!this.quitPending) clearUpdateNote()
  }

  private stopWaiting () {
    clearInterval(this.recheck)
    this.recheck = undefined
  }

  private logVerdict (verdict: InstallVerdict | 'blocked' | 'failed-before' | 'next-start') {
    if (verdict === this.lastVerdict) return
    this.lastVerdict = verdict
    const text = verdict === 'blocked'
      ? 'the installer failed to start last time, installs on quit'
      : verdict === 'failed-before'
        ? 'installing it by itself didn\'t take last run, installs on quit or Restart now'
        : verdict === 'next-start'
          ? 'automatic updates were just switched on, installs on quit or Restart now'
          : VERDICT_TEXT[verdict]
    const what = this.rollback.readyFile ? `Going back to ${this.rollback.state.target ?? ''}` : `${this.downloaded ?? 'Update'} downloaded`
    this.logger.write(`info [AppUpdater] ${what}: ${text}.`)
  }

  /** The page has loaded. It says so with every change of settings: only the first counts. */
  checkAtStartup () {
    if (!this.checkedAtStartup) {
      this.checkedAtStartup = true
      this.launchAt = Date.now()
      this.check()
    }
  }

  // "Check for updates". An installed build asks electron-updater now
  // (its events set info); a portable or development build, which updates by
  // hand, asks GitHub for the latest release.
  async checkNow (): Promise<WokeUpdateCheck> {
    const current = app.getVersion()
    if (!app.isPackaged || this.noAutoUpdatesReason === 'not-supported') {
      return await checkLatestRelease(current, async (url, init) => await net.fetch(url, init))
    }
    await this.check()
    // The version this check skipped, while it is still skipped.
    const skipped = this.loggedSkip != null && isSkipped(this.loggedSkip, this.rollback.skipped) ? this.loggedSkip : null
    return fromUpdaterInfo(this._info, current, skipped)
  }

  private readonly check = async () => {
    // A check that fails also comes as an 'error' event, which says so.
    try { await autoUpdater.checkForUpdates() } catch {}
    // What "Go back to X" offers.
    await this.rollback.refresh(true)
  }
}
