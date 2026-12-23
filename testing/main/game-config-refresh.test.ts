// The game's own config file, read again when the game starts (GameConfig.refresh).
import { describe, it, expect, vi, afterEach } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { app } from 'electron'
import { GameConfig } from '../../main/src/host-files/GameConfig'
import { GAMES, type Game } from '../../main/src/woke/game'
import * as gameMod from '../../main/src/woke/game'

afterEach(() => { vi.restoreAllMocks() })
const cfg = (key: string) => `\uFEFF[ACTION_KEYS]\r\nshow_advanced_item_descriptions=${key}\r\nopen_inventory_panel=73\r\n[DISPLAY]\r\nfullscreen=true\r\nborderless_windowed_fullscreen=false\r\n`

function setup (game: Game) {
  const docs = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-cfg-'))
  vi.spyOn(app, 'getPath').mockReturnValue(docs)
  vi.spyOn(gameMod, 'gameInfo').mockReturnValue(GAMES[game])
  const dir = path.join(docs, 'My Games', GAMES[game].folder)
  fs.mkdirSync(dir, { recursive: true })
  const file = path.join(dir, GAMES[game].configFiles[0])
  return { file, config: new GameConfig({ sendEventTo () {} } as any, { write () {} } as any) }
}

describe.each<Game>(['poe1', 'poe2'])('%s', (game) => {
  it('the key and fullscreen are read at the start', async () => {
    const { file, config } = setup(game)
    fs.writeFileSync(file, cfg('18'))
    await config.readConfig('')
    expect(config.showModsKey).toBe('Alt')
    expect(config.isExclusiveFullscreen).toBe(true)
  })
  it('a rebound "show advanced item descriptions" key is used once the game starts again', async () => {
    const { file, config } = setup(game)
    fs.writeFileSync(file, cfg('18'))
    await config.readConfig('')
    fs.writeFileSync(file, cfg('90'))
    await config.refresh()
    expect(config.showModsKey).toBe('Z')
  })
  it('a config the game is writing right now (empty, or cut off) keeps the key read before', async () => {
    const { file, config } = setup(game)
    fs.writeFileSync(file, cfg('90'))
    await config.readConfig('')
    const binds = config.binds
    expect(binds.length).toBeGreaterThan(0)
    for (const half of ['', '\uFEFF[DISPLAY]\r\nfullscreen=']) {
      fs.writeFileSync(file, half)
      await config.refresh()
      expect({ key: config.showModsKey, full: config.isExclusiveFullscreen, binds: config.binds }).toEqual({ key: 'Z', full: true, binds })
    }
    // Cut off inside the keys.
    fs.writeFileSync(file, cfg('90').slice(0, 20))
    await config.refresh()
    expect(config.showModsKey).toBe('Z')
    fs.rmSync(file)
    await config.refresh()
    expect(config.showModsKey).toBe('Z')
  })
  it('a config the game wrote after Woke started (its first run) is read when the game starts', async () => {
    const { file, config } = setup(game)
    await config.readConfig('')
    fs.writeFileSync(file, cfg('90'))
    await config.refresh()
    expect({ path: config.actualPath, key: config.showModsKey, full: config.isExclusiveFullscreen }).toEqual({ path: file, key: 'Z', full: true })
  })
})
