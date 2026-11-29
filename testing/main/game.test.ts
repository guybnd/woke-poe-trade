// Which game the overlay is for (main/src/woke/game.ts, WOKEPOET-730).
import { describe, it, expect, beforeEach, vi } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { gameOfPath, gameOfTitle, gamesInTasklist, pathForActiveGame, pickGame, setActiveGame, windowTitleFor } from '../../main/src/woke/game'

describe('game of a window title or path', () => {
  it('tells the two windows apart by their exact titles', () => {
    expect(gameOfTitle('Path of Exile')).toBe('poe1')
    expect(gameOfTitle('Path of Exile 2')).toBe('poe2')
    expect(gameOfTitle('Path of Exile Wiki - Chrome')).toBeNull()
  })

  it('reads either game from its folder, and knows a renamed one isn\'t plain', () => {
    expect(gameOfPath('D:\\SteamLibrary\\steamapps\\common\\Path of Exile 2\\PathOfExileSteam.exe')).toBe('poe2')
    expect(gameOfPath('C:\\Program Files (x86)\\Grinding Gear Games\\Path of Exile\\logs\\Client.txt')).toBe('poe1')
    expect(gameOfPath('E:\\Games\\PoE\\PathOfExile.exe')).toBeNull()
  })
})

describe('tasklist', () => {
  const line = (exe: string, title: string) => `"${exe}","1234","Console","1","2,000,000 K","Running","PC\\Guy","0:10:00","${title}"`

  it('lists the games with a window open', () => {
    const out = [line('PathOfExileSteam.exe', 'Path of Exile 2'), line('PathOfExile_x64.exe', 'Path of Exile')].join('\r\n')
    expect(gamesInTasklist(out).sort()).toEqual(['poe1', 'poe2'])
  })

  it('skips a game still starting (no title yet) and other programs', () => {
    expect(gamesInTasklist([line('PathOfExile.exe', 'N/A'), line('notepad.exe', 'Path of Exile')].join('\n'))).toEqual([])
    expect(gamesInTasklist('INFO: No tasks are running which match the specified criteria.')).toEqual([])
  })
})

describe('picking the game for a start', () => {
  it('keeps a fixed choice whatever is running', () => {
    expect(pickGame('poe1', ['poe2'], 'poe2')).toBe('poe1')
    expect(pickGame('poe2', [], null)).toBe('poe2')
  })

  it('auto takes the running game, else the last one, else PoE 1', () => {
    expect(pickGame('auto', ['poe2'], 'poe1')).toBe('poe2')
    expect(pickGame('auto', [], 'poe2')).toBe('poe2')
    expect(pickGame('auto', ['poe1', 'poe2'], 'poe2')).toBe('poe2')
    expect(pickGame('auto', [], null)).toBe('poe1')
  })
})

describe('paths and titles follow the active game', () => {
  beforeEach(() => { setActiveGame('poe1') })

  it('turns the PoE 1 default title into PoE 2\'s, and keeps a typed one', () => {
    expect(windowTitleFor('Path of Exile', 'poe2')).toBe('Path of Exile 2')
    expect(windowTitleFor('Path of Exile 2', 'poe1')).toBe('Path of Exile')
    expect(windowTitleFor('流亡黯道', 'poe2')).toBe('流亡黯道')
    expect(windowTitleFor('', 'poe1')).toBe('Path of Exile')
  })

  it('drops a saved Client.txt of the other game', () => {
    const poe1 = 'C:\\Games\\Path of Exile\\logs\\Client.txt'
    const poe2 = 'C:\\Games\\Path of Exile 2\\logs\\Client.txt'
    expect(pathForActiveGame(poe1)).toBe(poe1)
    expect(pathForActiveGame(poe2)).toBe('')
    setActiveGame('poe2')
    expect(pathForActiveGame(poe2)).toBe(poe2)
    expect(pathForActiveGame(poe1)).toBe('')
    expect(pathForActiveGame(null)).toBe('')
    // A folder of the player's own naming is kept in either game.
    expect(pathForActiveGame('D:\\Games\\PoE2\\logs\\Client.txt')).toBe('D:\\Games\\PoE2\\logs\\Client.txt')
  })
})

describe('saved game choice', () => {
  const prefsFile = () => path.join(process.env.WOKE_FAKE_USER_DATA!, 'apt-data', 'woke-app.json')
  const load = async () => { vi.resetModules(); return await import('../../main/src/woke/app-prefs') }
  beforeEach(() => {
    process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-game-'))
  })

  it('starts on PoE 1, and keeps a choice and the last game across starts', async () => {
    const first = await load()
    expect(first.appPrefs().game).toBe('poe1')
    first.setAppPrefs({ game: 'auto', lastGame: 'poe2' })
    const again = await load()
    expect(again.appPrefs().game).toBe('auto')
    expect(again.appPrefs().lastGame).toBe('poe2')
  })

  it('ignores a hand-edited value it doesn\'t know', async () => {
    fs.mkdirSync(path.dirname(prefsFile()), { recursive: true })
    fs.writeFileSync(prefsFile(), JSON.stringify({ game: 'poe3', lastGame: true, autoUpdate: false }))
    const p = (await load()).appPrefs()
    expect(p.game).toBe('poe1')
    expect(p.lastGame).toBeNull()
    expect(p.autoUpdate).toBe(false)
  })
})
