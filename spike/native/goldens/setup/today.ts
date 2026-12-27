// Today's side of the comparison: the real code from main/, one bundle loaded
// afresh for every run of the app (host.cjs). Same commands and messages as
// crates/setup/examples/serve.rs.
import http from 'http'
import { app, fake, say, windows } from './electron'
import { clients, connect } from './ws'
import { handlers } from './index-stub'
import { eventPipe, freshConfig, startServer, configFlushed } from '../../../../main/src/server'
import { appPrefs, appPrefsRead, setAppPrefs } from '../../../../main/src/woke/app-prefs'
import { activeGame, pathForActiveGame, pickGame, setActiveGame } from '../../../../main/src/woke/game'
import { GameConfig } from '../../../../main/src/host-files/GameConfig'
import { initSetup, maybeOpenSetup } from '../../../../main/src/woke/setup'
import { browsePath, openTextFile, pathStat, saveTextFile } from '../../../../main/src/woke/settings-files'
import { hotkeyFailures, noteHotkeyFailures } from '../../../../main/src/woke/hotkey-failures'
import { saveBeforeQuit } from '../../../../main/src/woke/quit-flush'

const logger: any = { history: '', write (line: string) { say('log', line) } }
const updater: any = {
  info: { state: 'initial' },
  setAutoDownload (on: boolean) { say('desk', { autoUpdate: on }) },
  refreshDownloaded () { say('desk', 'refresh update') }
}
const gameConfig = new GameConfig(eventPipe, logger)
let port = 0
let toMain: (m: unknown) => void

export async function hear (m: any) {
  if (m.start) {
    fake.packaged = m.start.packaged === true
    await appPrefsRead()
    // main.ts, on ready.
    const choice = appPrefs().game
    setActiveGame(pickGame(choice, choice === 'auto' ? m.start.running : [], appPrefs().lastGame))
    if (appPrefs().lastGame !== activeGame()) setAppPrefs({ lastGame: activeGame() })
    // As registered in main.ts and woke/index.ts.
    Object.assign(handlers, {
      'config-fresh': async (args: any) => await freshConfig(typeof args?.waitMs === 'number' ? args.waitMs : undefined),
      'game-binds': async () => gameConfig.binds,
      'game': async () => ({ game: activeGame(), choice: appPrefs().game }),
      'game-files': async () => ({ log: null, config: gameConfig.actualPath }),
      'hotkey-failures': async () => hotkeyFailures(),
      'path-stat': pathStat,
      'browse-path': browsePath,
      'text-file-save': saveTextFile,
      'text-file-open': openTextFile
    })
    initSetup(updater)
    saveBeforeQuit(eventPipe, configFlushed)
    eventPipe.onEventAnyClient('CLIENT->MAIN::update-host-config', (cfg) => { void gameConfig.readConfig(pathForActiveGame(cfg.gameConfig)) })
    port = await startServer(updater, logger)
    toMain = connect((text) => { const e = JSON.parse(text); if (e.name !== 'MAIN->CLIENT::log-entry') say(e.name, e.payload) })
    say('ready', activeGame())
  } else if (m.answers) {
    fake.answers = m.answers
  } else if (m.event) {
    toMain(m.event)
  } else if (m.config) {
    http.get({ host: '127.0.0.1', port, path: '/config' }, (res) => {
      let text = ''
      res.setEncoding('utf8').on('data', (d) => { text += d }).on('end', () => { say('config', JSON.parse(text)) })
    })
  } else if (m.flushed) {
    await configFlushed()
    say('flushed', null)
  } else if (m.settled) {
    // The game's file has been read.
    await (gameConfig as any).reading
    say('settled', null)
  } else if (m.prefs) {
    say('prefs', appPrefs())
  } else if (m.setPrefs) {
    say('prefs', setAppPrefs(m.setPrefs))
  } else if (m.gameStarted) {
    await gameConfig.refresh()
    say('game', { binds: gameConfig.binds, path: gameConfig.actualPath, showMods: gameConfig.showModsKeyNullable, fullscreen: gameConfig.isExclusiveFullscreen })
  } else if (m.maybeSetup) {
    process.argv = [...process.argv.filter(a => a !== '--setup'), ...(m.maybeSetup.forced ? ['--setup'] : [])]
    maybeOpenSetup(port)
    say('maybe', null)
  } else if (m.setupClosed) {
    if (m.setupClosed.quitting) { app.removeAllListeners('before-quit'); initSetup(updater); app.emit('before-quit', { preventDefault () {} }) }
    const w = windows[windows.length - 1]
    // Restarting also quits: the comparison counts the restart.
    if (w && !w.gone) { w.gone = true; w.emit('closed') }
    say('closed', null)
  } else if (m.hotkeys) {
    noteHotkeyFailures(eventPipe, m.hotkeys)
  } else if (m.quit) {
    app.emit('before-quit', { preventDefault () {} })
  } else if (m.ask) {
    const { id, op, args } = m.ask
    try {
      if (!handlers[op]) throw new Error(`Unknown op: ${op}`)
      say('answer', { id, ok: true, data: await handlers[op](args) ?? null })
    } catch (e) {
      say('answer', { id, ok: false, error: e instanceof Error ? e.message : String(e) })
    }
  }
}
export { clients }
