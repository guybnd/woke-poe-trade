// main/src/host-files: where the game's own files are looked for, what is read
// from its config, and what Client.txt lines reach the page.
import { afterEach, beforeEach, describe, expect, it } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { GameConfig } from '../../../main/src/host-files/GameConfig'
import { GameLogWatcher, possibleLogPaths } from '../../../main/src/host-files/GameLogWatcher'
import { guessFileLocation } from '../../../main/src/host-files/utils'
import { ConfigStore } from '../../../main/src/host-files/ConfigStore'
import { setActiveGame } from '../../../main/src/woke/game'
import { on, pin } from './pin'

const FIXTURES = path.resolve(__dirname, '../../fixtures')
let dir: string
beforeEach(() => {
  dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-own-'))
  process.env.WOKE_FAKE_USER_DATA = dir
})
afterEach(() => {
  setActiveGame('poe1')
  fs.rmSync(dir, { recursive: true, force: true })
})
const tidy = (s: string) => s.replace(/\\/g, '/').replaceAll(dir.replace(/\\/g, '/'), '<data>')
const put = (file: string, text = 'x') => { fs.mkdirSync(path.dirname(file), { recursive: true }); fs.writeFileSync(file, text) }

function config () {
  const out: string[] = []
  const server = { onEventAnyClient () {}, sendEventTo (to: string, e: { name: string, payload: unknown }) { out.push(`${to} ${e.name} ${JSON.stringify(e.payload)}`) } }
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  return { c: new GameConfig(server as any, { write: (m: string) => { out.push(m) } } as any), out }
}

describe('finding files', () => {
  it('one match is taken; none or several are not guessed between', async () => {
    const [a, b, none] = ['a', 'b', 'none'].map(n => path.join(dir, n))
    put(a); put(b)
    expect(await guessFileLocation([])).toBeNull()
    expect(await guessFileLocation([none])).toBeNull()
    expect(await guessFileLocation([none, a])).toBe(a)
    expect(await guessFileLocation([a, none])).toBe(a)
    expect(await guessFileLocation([a, b])).toBeNull()
    expect(await guessFileLocation(new Set([b]))).toBe(b)
  })

  it('Client.txt\'s usual places, per system and game', async () => {
    const all: Record<string, string[]> = {}
    for (const platform of ['win32', 'linux', 'darwin', 'freebsd']) {
      for (const game of ['poe1', 'poe2'] as const) {
        setActiveGame(game)
        all[`${platform} ${game}`] = (await on(platform, () => possibleLogPaths())).map(tidy)
      }
    }
    pin('log-paths', all)
  })

  it('the game\'s config, per system and game', async () => {
    const places: Record<string, string> = {
      'win32 poe1': 'Documents/My Games/Path of Exile/production_Config.ini',
      'win32 poe2': 'Documents/My Games/Path of Exile 2/poe2_production_Config.ini',
      'win32 poe2, old name': 'Documents/My Games/Path of Exile 2/production_Config.ini',
      'linux poe1': 'Documents/My Games/Path of Exile/production_Config.ini',
      'linux poe1, Proton': 'home/.local/share/Steam/steamapps/compatdata/238960/pfx/drive_c/users/steamuser/Documents/My Games/Path of Exile/production_Config.ini',
      'linux poe2, Proton': 'home/.local/share/Steam/steamapps/compatdata/2694490/pfx/drive_c/users/steamuser/Documents/My Games/Path of Exile 2/poe2_production_Config.ini',
      'darwin poe1': 'appData/Path of Exile/Preferences/production_Config.ini',
      'darwin poe2': 'appData/Path of Exile 2/Preferences/poe2_production_Config.ini'
    }
    for (const [name, place] of Object.entries(places)) {
      const [platform, game] = name.replace(',', '').split(' ')
      const file = path.join(dir, ...place.split('/'))
      put(file, '[ACTION_KEYS]\nopen_atlas_screen=71\n')
      setActiveGame(game as 'poe1' | 'poe2')
      const { c } = config()
      await on(platform, () => c.readConfig(''))
      expect(c.actualPath && tidy(c.actualPath), name).toBe(`<data>/${place}`)
      fs.rmSync(file)
    }
    const { c, out } = config()
    await c.readConfig('')
    expect([c.actualPath, out]).toEqual([null, ['error [GameConfig] Failed to find game configuration file in the default location.']])
  })
})

describe('the game\'s config', () => {
  it('reads the keys, and says what it could not', async () => {
    const all: Record<string, unknown> = {}
    const bodies: Record<string, string> = {
      'plain keys': '[ACTION_KEYS]\nopen_atlas_screen=71\nzoom_in=33 2\nuse_flask_in_slot1=49\nx=88 1\ny=89 3\n',
      'mouse and unknown keys': '[ACTION_KEYS]\nuse_bound_skill1=1\nz=300\nw=87 9\n',
      'a BOM and Windows lines': '\uFEFF[ACTION_KEYS]\r\nopen_atlas_screen=71\r\n[DISPLAY]\r\nfullscreen=true\r\nborderless_windowed_fullscreen=false\r\n',
      'no keys at all': '[DISPLAY]\nfullscreen=false\n',
      'empty': ''
    }
    for (const [name, body] of Object.entries(bodies)) {
      const file = path.join(dir, 'c.ini')
      fs.writeFileSync(file, body)
      const { c, out } = config()
      await c.readConfig(file)
      all[name] = { out: out.map(tidy), found: c.actualPath === file, binds: c.binds, fullscreen: c.isExclusiveFullscreen }
    }
    const { c, out } = config()
    await c.readConfig(path.join(dir, 'missing.ini'))
    all.missing = { out: [...out], found: c.actualPath }
    // The same path again isn't read again; another one is.
    const file = path.join(dir, 'c.ini')
    fs.writeFileSync(file, bodies['plain keys'])
    await c.readConfig(path.join(dir, 'missing.ini'))
    await c.readConfig(file)
    fs.writeFileSync(file, bodies.empty)
    await c.readConfig(file)
    all['path set later, then unchanged'] = { out, found: c.actualPath === file, binds: c.binds.length }
    pin('game-config', all)
  })
})

describe('Client.txt', () => {
  const until = async (check: () => boolean) => {
    const end = Date.now() + 20_000
    while (!check() && Date.now() < end) await new Promise(resolve => setTimeout(resolve, 25))
    expect(check()).toBe(true)
  }

  it.each([['poe1', 'mapping-session.txt'], ['poe2', 'poe2-real-nights.txt']] as const)('a real %s log arrives whole, line by line and in order', async (game, name) => {
    setActiveGame(game)
    const log = fs.readFileSync(path.join(FIXTURES, 'client-logs', name), 'utf8')
    // Longer than the reader's buffer, so lines are cut across reads.
    const text = log.repeat(Math.ceil(200_000 / log.length))
    const want = text.split('\n').map(l => l.trim()).filter(Boolean)
    const file = path.join(dir, 'Client.txt')
    fs.writeFileSync(file, 'before\n')
    const sent: Array<{ to: string, name: string, payload: { lines?: string[], path?: string } }> = []
    const side: string[] = []
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const w = new GameLogWatcher({ onEventAnyClient () {}, sendEventTo (to: string, e: any) { sent.push({ to, ...e }) } } as any, { write () {} } as any)
    w.onLines = (l) => { side.push(...l) }
    await w.restart(file)
    expect(w.actualPath).toBe(file)
    const lines = () => sent.flatMap(e => e.payload.lines ?? [])
    try {
      // watchFile takes its first look a moment after it's asked.
      await new Promise(resolve => setTimeout(resolve, 700))
      fs.appendFileSync(file, text)
      await until(() => lines().length >= want.length)
    } finally { await w.stop() }
    expect(lines()).toEqual(want)
    expect(side).toEqual(want)
    expect(sent[0]).toEqual({ to: 'broadcast', name: 'MAIN->CLIENT::game-log-opened', payload: { path: file } })
    expect(new Set(sent.slice(1).map(e => `${e.to} ${e.name}`))).toEqual(new Set(['broadcast MAIN->CLIENT::game-log']))
    expect(w.actualPath).toBeNull()
  })
})

describe('saving settings', () => {
  it('tells every page, except for a quiet save', async () => {
    const sent: unknown[] = []
    let save!: (e: unknown) => void
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const store = new ConfigStore({ onEventAnyClient (n: string, fn: any) { sent.push(n); save = fn }, sendEventTo (...a: unknown[]) { sent.push(a) } } as any)
    save({ contents: '{"widgets":[1]}', isTemporary: false })
    save({ contents: '{"widgets":[2]}', isTemporary: false, quiet: true })
    save({ contents: '{"widgets":[3]}', isTemporary: true })
    await store.flushed()
    const files = fs.readdirSync(path.join(dir, 'apt-data')).sort().map(f => [f, fs.readFileSync(path.join(dir, 'apt-data', f), 'utf8')])
    pin('config-save', { sent, files })
  })
})
