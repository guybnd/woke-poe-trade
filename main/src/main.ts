'use strict'

// woke: must stay the first import (pins the data folder, migrates old data).
import './woke/user-data'
import { app, powerMonitor, session, shell } from 'electron'
import { uIOhook } from '../native/uiohook'
import os from 'node:os'
import { startServer, eventPipe, httpRoutes, configFlushed, appPageCookie, browserLink, browserLinkFromAfar } from './server'
import { docWritesDone } from './woke/data-files'
import { deathWritesDone } from './woke/death-recap-store'
import { Logger } from './RemoteLogger'
import { GameWindow } from './windowing/GameWindow'
import { OverlayWindow } from './windowing/OverlayWindow'
import { GameConfig } from './host-files/GameConfig'
import { Shortcuts } from './shortcuts/Shortcuts'
import { AppUpdater } from './AppUpdater'
import { AppTray, DEFAULT_OVERLAY_KEY } from './AppTray'
import { OverlayVisibility } from './windowing/OverlayVisibility'
import { GameLogWatcher } from './host-files/GameLogWatcher'
import { HttpProxy } from './proxy'
import { initWoke, initWokeOverlay, registerWokeHandler } from './woke'
import { gameFilterSetting } from './woke/neversink'
import { gameSoundGain } from './woke/sound-volume'
import { perfMark } from './woke/perf'
import { startCrashReporting, attachCrashLogger } from './woke/crash-reports'
import { initSetup, isSetupOpen, maybeOpenSetup, openSetupWindow, refreshSetupIcon, savedAppIcon } from './woke/setup'
import { setAppIcon } from './woke/app-icon'
import { saveBeforeQuit } from './woke/quit-flush'
import { guardWebContents } from './woke/web-guard'
import { appPrefs, setAppPrefs, restartApp, canRestartApp } from './woke/app-prefs'
import { activeGame, GAMES, pathForActiveGame, pickGame, runningGames, setActiveGame, watchForOtherGame, windowTitleFor } from './woke/game'
import { setRunAsAdminLog, startElevatedIfChosen } from './woke/run-as-admin'
import { lockAfterWait } from './woke/wait-starter'
import { appUserModelId } from './woke/app-id'

// woke: an elevated copy (run-as-admin.ts) retries while the old one lets go.
if (!lockAfterWait(() => app.requestSingleInstanceLock())) {
  app.exit()
}

// woke: crash reports (saved locally, offered for reporting next launch).
startCrashReporting()

// woke: the graphics card draws the overlay only when chosen (app-prefs.ts).
// Read once here: switching needs a restart.
if (process.platform !== 'darwin' && !appPrefs().gpuDrawing) {
  app.disableHardwareAcceleration()
}
app.enableSandbox()

// woke: run under the Start menu shortcut's app id, so a pin made from the
// running window survives updates (app-id.ts).
const appId = appUserModelId({ platform: process.platform, packaged: app.isPackaged, portable: !!process.env.PORTABLE_EXECUTABLE_DIR })
if (appId) app.setAppUserModelId(appId)

// woke: documents written on the way out (the loot filter's history) too.
saveBeforeQuit(eventPipe, async () => { await Promise.all([configFlushed(), docWritesDone(), deathWritesDone()]) })

let tray: AppTray | undefined

app.on('second-instance', () => { tray?.notifyAlreadyRunning() })

app.on('ready', async () => {
  perfMark('app ready')
  // woke: "Always start as admin" asks for elevation before anything opens.
  if (await startElevatedIfChosen()) return
  // woke: which game this start is for (game.ts), before anything reads a
  // game folder or attaches to a window. Auto asks which game is running.
  const gameChoice = appPrefs().game
  setActiveGame(pickGame(gameChoice, gameChoice === 'auto' ? await runningGames(4000) : [], appPrefs().lastGame))
  if (appPrefs().lastGame !== activeGame()) setAppPrefs({ lastGame: activeGame() })
  perfMark(`game ${activeGame()}`)
  // woke: before any window: webviews locked down, links only to the browser.
  guardWebContents(app, session.defaultSession, (url) => shell.openExternal(url))
  setAppIcon(savedAppIcon())
  const appTray = new AppTray(eventPipe)
  tray = appTray
  const logger = new Logger(eventPipe)
  setRunAsAdminLog((line) => { logger.write(line) })
  attachCrashLogger(logger)
  const gameLogWatcher = new GameLogWatcher(eventPipe, logger)
  const gameConfig = new GameConfig(eventPipe, logger)
  const poeWindow = new GameWindow()
  const appUpdater = new AppUpdater(eventPipe, logger)
  appUpdater.watchGame(poeWindow)
  const _httpProxy = new HttpProxy(httpRoutes, logger)
  initWoke(eventPipe, logger, poeWindow, gameLogWatcher)
  registerWokeHandler('game-binds', async () => gameConfig.binds)
  registerWokeHandler('game', async () => ({ game: activeGame(), choice: appPrefs().game }))
  registerWokeHandler('game-files', async () => ({ log: gameLogWatcher.actualPath, config: gameConfig.actualPath }))
  // woke: what the tray says, and the one thing a player has to change themselves.
  let warnedFullscreen = false
  poeWindow.onAttach((hasAccess) => {
    appTray.setStatus(hasAccess === false ? 'needs-admin' : 'attached')
    gameConfig.refresh().then(() => {
      if (!gameConfig.isExclusiveFullscreen || warnedFullscreen) return
      warnedFullscreen = true
      appTray.notify('The overlay can\'t show over this game', 'Path of Exile is in Fullscreen. Switch to Windowed Fullscreen in its Options, under Graphics.')
    }).catch(() => {})
  })
  poeWindow.onDetach(() => { appTray.setStatus('waiting') })
  // woke: on auto, the other game starting while this one isn't running
  // restarts the app for it (the overlay attaches to one window for good).
  watchForOtherGame({
    // Not under an open setup window: the restart would end it half done.
    wanted: () => appPrefs().game === 'auto' && !isSetupOpen(),
    onAttach: (cb) => { poeWindow.onAttach(cb) },
    onDetach: (cb) => { poeWindow.onDetach(cb) },
    onOther: (game) => {
      setAppPrefs({ lastGame: game })
      if (canRestartApp()) {
        logger.write(`info [game] ${GAMES[game].title} is running: restarting for it`)
        appTray.notify(`Switching to ${GAMES[game].title}`, 'The overlay restarts for the game you started.')
        restartApp()
      } else {
        logger.write(`info [game] ${GAMES[game].title} is running; this copy can't restart itself`)
        appTray.notify(`${GAMES[game].title} is running`, 'Quit and start the app again to use the overlay with it.')
      }
    }
  })
  // Says it worked only once the page has actually taken the new key.
  let resetWaiting: ReturnType<typeof setTimeout> | undefined
  eventPipe.onEventAnyClient('CLIENT->MAIN::update-host-config', (cfg) => {
    if (!resetWaiting || cfg.overlayKey !== DEFAULT_OVERLAY_KEY) return
    clearTimeout(resetWaiting)
    resetWaiting = undefined
    appTray.notify('Overlay key reset', `Press ${DEFAULT_OVERLAY_KEY} in game to open the overlay.`)
  })
  appTray.onResetOverlayKey = () => {
    clearTimeout(resetWaiting)
    resetWaiting = setTimeout(() => {
      resetWaiting = undefined
      appTray.notify('Overlay key not reset', 'The overlay isn\'t responding. Quit and start the app again, then try this again.')
    }, 3000)
    eventPipe.sendEventTo('broadcast', { name: 'MAIN->CLIENT::woke-event', payload: { topic: 'reset-overlay-key', data: { key: DEFAULT_OVERLAY_KEY } } })
  }
  registerWokeHandler('game-filter', async () => await gameFilterSetting(gameConfig.actualPath))
  registerWokeHandler('filter-sound-gain', async () => await gameSoundGain(gameConfig.actualPath))
  initSetup(appUpdater)
  appTray.onRunSetup = openSetupWindow
  // woke: going back, from the tray too (a broken overlay can't reach About),
  // and "Updated to X" after an update installed by itself.
  appUpdater.notify = (title, body) => { appTray.notify(title, body) }
  appUpdater.onTrayChange = () => { appTray.rebuildMenu() }
  appTray.rollbackItem = () => appUpdater.trayRollbackItem()
  appTray.rebuildMenu()
  appUpdater.showUpdateNote()

  setTimeout(
    async () => {
      const overlay = new OverlayWindow(eventPipe, logger, poeWindow)
      perfMark('overlay window created')
      new OverlayVisibility(eventPipe, overlay, gameConfig)
      // woke: an update never restarts the app while the overlay is in use.
      appUpdater.overlayInUse = () => overlay.isInteractable || overlay.isMouseTaken
      initWokeOverlay(eventPipe, overlay)
      const shortcuts = await Shortcuts.create(logger, overlay, poeWindow, gameConfig, eventPipe)
      perfMark('hotkeys ready')
      eventPipe.onEventAnyClient('CLIENT->MAIN::update-host-config', (cfg) => {
        overlay.updateOpts(cfg.overlayKey, windowTitleFor(cfg.windowTitle))
        shortcuts.updateActions(cfg.shortcuts, cfg.stashScroll, cfg.logKeys, cfg.restoreClipboard)
        if (cfg.wokeGameLog === false) gameLogWatcher.stop()
        // woke: a path saved for the other game reads as "find it" (game.ts).
        else gameLogWatcher.restart(pathForActiveGame(cfg.clientLog))
        gameConfig.readConfig(pathForActiveGame(cfg.gameConfig))
        appUpdater.checkAtStartup()
        appTray.overlayKey = cfg.overlayKey
        if (setAppIcon(cfg.appIcon)) {
          appTray.refreshIcon()
          overlay.refreshIcon()
          refreshSetupIcon()
        }
      })
      uIOhook.start()
      // woke: after sleep the keyboard and mouse hook can be dead, which stops
      // the dock, Alt to hide and everything else watching input.
      const restartHook = (triesLeft: number) => {
        try {
          uIOhook.stop()
          uIOhook.start()
        } catch (e) {
          logger.write(`error [main] Couldn't restart the input hook: ${String(e)}`)
          if (triesLeft > 0) setTimeout(() => { restartHook(triesLeft - 1) }, 5000)
        }
      }
      powerMonitor.on('resume', () => {
        logger.write('info [main] Back from sleep, restarting the input hook.')
        restartHook(3)
      })
      const port = await startServer(appUpdater, logger)
      perfMark('server listening')
      // TODO: move up (currently crashes)
      logger.write(`info ${os.type()} ${os.release} / v${app.getVersion()}`)
      // woke: the app's own windows are let in by this; see server.ts.
      await session.defaultSession.cookies.set(appPageCookie())
      overlay.loadAppPage(port, browserLink)
      perfMark('overlay page requested')
      appTray.browserLink = browserLink
      appTray.browserLinkFromAfar = browserLinkFromAfar
      maybeOpenSetup(port)
    },
    // fixes(linux): window is black instead of transparent
    process.platform === 'linux' ? 1000 : 0
  )
})
