import fs from 'fs/promises'
import path from 'path'
import ini from 'ini'
import { app } from 'electron'
import { hotkeyToString, CodeToKey } from '../../../ipc/KeyToCode'
import { guessFileLocation } from './utils'
import type { Logger } from '../RemoteLogger'
import type { ServerEvents } from '../server'
import { gameInfo } from '../woke/game'

// woke: the active game's folder and file names (game.ts).
function possiblePaths (): string[] {
  const { folder, configFiles, steamId } = gameInfo()
  const dirs = (process.platform === 'win32') ? [
    path.join(app.getPath('documents'), 'My Games', folder)
  ] : (process.platform === 'linux') ? [
    path.join(app.getPath('documents'), 'My Games', folder),
    path.join(app.getPath('home'), `.local/share/Steam/steamapps/compatdata/${steamId}/pfx/drive_c/users/steamuser/Documents/My Games/${folder}`)
  ] : (process.platform === 'darwin') ? [
    path.join(app.getPath('appData'), folder, 'Preferences')
  ] : []
  return dirs.flatMap(dir => configFiles.map(name => path.join(dir, name)))
}

export interface GameBind {
  hotkey: string
  action: string
}

// production_Config.ini's values read as strings or booleans, depending on them.
const isTrue = (value: unknown) => value === true || value === 'true'

export function readGameSettings (parsed: Record<string, Record<string, unknown> | undefined>) {
  const binds: GameBind[] = []
  for (const [name, value] of Object.entries(parsed['ACTION_KEYS'] ?? {})) {
    const [code, mod] = String(value).split(' ')
    const key = CodeToKey[code]
    // Mouse buttons and keys with no name here can't clash with a hotkey.
    if (!key || (mod && !['1', '2', '3'].includes(mod))) continue
    const action = name.replace(/_/g, ' ')
    binds.push({
      hotkey: hotkeyToString([key], mod === '2', mod === '1', mod === '3'),
      action: action[0].toUpperCase() + action.slice(1)
    })
  }
  const display = parsed['DISPLAY'] ?? {}
  return {
    binds,
    isExclusiveFullscreen: isTrue(display['fullscreen']) && !isTrue(display['borderless_windowed_fullscreen'])
  }
}

export class GameConfig {
  private _wantedPath: string | null = null
  private _actualPath: string | null = null
  get actualPath () { return this._actualPath }

  private _showModsKey: string | null = null
  get showModsKeyNullable () { return this._showModsKey }
  get showModsKey () { return this._showModsKey ?? 'Alt' }

  // woke: the game's own keys, to warn when a hotkey here takes one of them.
  binds: GameBind[] = []
  // True fullscreen, where no window can draw over the game.
  isExclusiveFullscreen = false

  // woke: the game rewrites its config while running, so look again when it starts.
  async refresh () {
    // The game can attach while the first read is still going.
    await this.reading
    if (!this._actualPath) {
      // Not found or not readable at the start (the game's first run): look again.
      const wanted = this._wantedPath
      if (wanted == null) return
      this._wantedPath = null
      await this.readConfig(wanted)
      return
    }
    try {
      const contents = await fs.readFile(this._actualPath, { encoding: 'utf-8', flag: 'r' })
      const parsed = ini.parse(contents.trimStart())
      // The game is writing it right now (empty, or cut off before the keys):
      // what was read before stands.
      const keys = parsed['ACTION_KEYS']
      if (!keys) return
      const showMods = this._showModsKey
      this.useGameSettings(parsed)
      if (keys['show_advanced_item_descriptions'] == null) this._showModsKey = showMods
    } catch {
      this.logger.write('error [GameConfig] Failed to read game configuration file.')
    }
  }

  constructor (
    private server: ServerEvents,
    private logger: Logger
  ) {}

  private reading: Promise<void> = Promise.resolve()

  private useGameSettings (parsed: Record<string, Record<string, unknown> | undefined>) {
    const { binds, isExclusiveFullscreen } = readGameSettings(parsed)
    this.binds = binds
    this._showModsKey = this.parseConfigHotkey(parsed['ACTION_KEYS']?.['show_advanced_item_descriptions'] as string | undefined)
    this.isExclusiveFullscreen = isExclusiveFullscreen
    // The page asks before the first read has finished, so it's told as well.
    this.server.sendEventTo('broadcast', { name: 'MAIN->CLIENT::woke-event', payload: { topic: 'game-binds', data: binds } })
  }

  readConfig (filePath: string) {
    this.reading = this.read(filePath)
    return this.reading
  }

  private async read (filePath: string) {
    if (this._wantedPath !== filePath) {
      this._wantedPath = filePath
      this._actualPath = null
    } else {
      return
    }

    if (!filePath.length) {
      const guessedPath = await guessFileLocation(possiblePaths())
      if (guessedPath != null) {
        filePath = guessedPath
      } else {
        this.logger.write('error [GameConfig] Failed to find game configuration file in the default location.')
        return
      }
    }

    try {
      let contents = await fs.readFile(filePath, { encoding: 'utf-8', flag: 'r' })
      contents = contents.trimStart() // remove BOM
      const parsed = ini.parse(contents)

      this.useGameSettings(parsed)

      this._actualPath = filePath
    } catch {
      this.logger.write('error [GameConfig] Failed to read game configuration file.')
    }
  }

  private parseConfigHotkey (cfgKey?: string): string | null {
    if (!cfgKey) return null

    const [keyMain, keyMod] = cfgKey.split(' ')

    let key1: string
    if (CodeToKey[keyMain]) {
      key1 = CodeToKey[keyMain]
    } else {
      this.logger.write(`error [GameConfig] Failed to read key: ${cfgKey}.`)
      return null
    }

    let key2: string | undefined
    if (keyMod) {
      if (keyMod === '1') {
        key2 = 'Shift'
      } else if (keyMod === '2') {
        key2 = 'Ctrl'
      } else if (keyMod === '3') {
        key2 = 'Alt'
      } else {
        this.logger.write(`error [GameConfig] Failed to read modifier key: ${cfgKey}.`)
        return null
      }
    }

    return hotkeyToString(
      [key1],
      key2 === 'Ctrl',
      key2 === 'Shift',
      key2 === 'Alt'
    )
  }
}
