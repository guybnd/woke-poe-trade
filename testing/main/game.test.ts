// Which game the overlay is for (main/src/woke/game.ts, WOKEPOET-730).
import { describe, it, expect, beforeEach, vi } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { gameAfterSetup, gameOfPath, gameOfTitle, gamesInProcessList, gameStartIn, PROCESS_LIST_COMMAND, PROCESS_START_COMMAND, pathForActiveGame, pickGame, setActiveGame, windowTitleFor } from '../../main/src/woke/game'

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

describe('running games', () => {
  const line = (exe: string, title: string) => `${exe}\t${title}`

  it('tells the games apart (both ship PathOfExileSteam.exe)', () => {
    const out = [
      line('F:\\SteamLibrary\\steamapps\\common\\Path of Exile 2\\PathOfExileSteam.exe', 'Path of Exile 2'),
      line('C:\\Program Files (x86)\\Steam\\steamapps\\common\\Path of Exile\\PathOfExileSteam.exe', 'Path of Exile')
    ].join('\r\n')
    expect(gamesInProcessList(out).sort()).toEqual(['poe1', 'poe2'])
  })

  it('finds a game still loading (no window yet) by its folder', () => {
    expect(gamesInProcessList(line('D:\\Games\\Path of Exile 2\\PathOfExile.exe', ''))).toEqual(['poe2'])
  })

  it('trusts the window title over the folder, for a hidden path or an odd folder', () => {
    expect(gamesInProcessList(line('', 'Path of Exile 2'))).toEqual(['poe2'])
    expect(gamesInProcessList(line('E:\\PoE\\PathOfExile.exe', 'Path of Exile'))).toEqual(['poe1'])
    expect(gamesInProcessList(line('D:\\Path of Exile\\PoE2\\PathOfExileSteam.exe', 'Path of Exile 2'))).toEqual(['poe2'])
  })

  it('skips what it can\'t place, and empty output', () => {
    expect(gamesInProcessList(line('E:\\PoE\\PathOfExile.exe', ''))).toEqual([])
    expect(gamesInProcessList('')).toEqual([])
  })

  it('asks PowerShell without double quotes (they break on the way through execFile)', () => {
    expect(PROCESS_LIST_COMMAND).not.toContain('"')
  })

  it('reads when each game started', () => {
    const out = 'D:\\Steam\\Path of Exile 2\\PathOfExileSteam.exe\tPath of Exile 2\t2026-12-23T10:44:38.0000000Z\r\nC:\\GGG\\Path of Exile\\PathOfExile.exe\t\t\r\n'
    expect(gameStartIn(out, 'poe2')).toBe(Date.UTC(2026, 11, 23, 10, 44, 38))
    expect(gameStartIn(out, 'poe1')).toBeNaN()
    expect(gameStartIn('', 'poe1')).toBeNull()
    expect(PROCESS_START_COMMAND).not.toContain('"')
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

describe('the game after setup', () => {
  it('Finish on the other game starts again for it, whichever was picked', () => {
    expect(gameAfterSetup('poe2', 'poe2', 'poe1')).toBe('poe2')
    expect(gameAfterSetup('poe1', 'poe1', 'poe2')).toBe('poe1')
    expect(gameAfterSetup('poe2', 'auto', 'poe1')).toBe('poe2')
    expect(gameAfterSetup('poe1', 'poe1', 'poe1')).toBeNull()
    expect(gameAfterSetup('poe2', 'auto', 'poe2')).toBeNull()
  })

  it('closed without Finish: a fixed pick still counts, Automatic stays put', () => {
    expect(gameAfterSetup(null, 'poe2', 'poe1')).toBe('poe2')
    expect(gameAfterSetup(null, 'poe1', 'poe2')).toBe('poe1')
    expect(gameAfterSetup(null, 'auto', 'poe1')).toBeNull()
    expect(gameAfterSetup(null, 'auto', 'poe2')).toBeNull()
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

  it('starts on auto, and keeps a choice and the last game across starts', async () => {
    const first = await load()
    expect(first.appPrefs().game).toBe('auto')
    first.setAppPrefs({ game: 'auto', lastGame: 'poe2' })
    const again = await load()
    expect(again.appPrefs().game).toBe('auto')
    expect(again.appPrefs().lastGame).toBe('poe2')
  })

  it('ignores a hand-edited value it doesn\'t know', async () => {
    fs.mkdirSync(path.dirname(prefsFile()), { recursive: true })
    fs.writeFileSync(prefsFile(), JSON.stringify({ game: 'poe3', lastGame: true, autoUpdate: false }))
    const p = (await load()).appPrefs()
    expect(p.game).toBe('auto')
    expect(p.lastGame).toBeNull()
    expect(p.autoUpdate).toBe(false)
  })

  it('reads a file saved before auto was the default as auto, and a picked game as picked', async () => {
    fs.mkdirSync(path.dirname(prefsFile()), { recursive: true })
    fs.writeFileSync(prefsFile(), JSON.stringify({ game: 'poe1', lastGame: 'poe1' }))
    const old = await load()
    expect(old.appPrefs().game).toBe('auto')
    old.setAppPrefs({ game: 'poe1' })
    expect((await load()).appPrefs().game).toBe('poe1')
  })

  it('keeps a PoE 2 saved before auto was the default: it was always a pick', async () => {
    fs.mkdirSync(path.dirname(prefsFile()), { recursive: true })
    fs.writeFileSync(prefsFile(), JSON.stringify({ game: 'poe2' }))
    expect((await load()).appPrefs().game).toBe('poe2')
  })
})
