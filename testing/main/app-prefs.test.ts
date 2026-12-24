// App preferences (main/src/woke/app-prefs.ts): graphics-card drawing is on by
// default from 1.330.10, unless the player chose otherwise.
import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'

const prefsFile = () => path.join(process.env.WOKE_FAKE_USER_DATA!, 'apt-data', 'woke-app.json')
const write = (o: object) => { fs.mkdirSync(path.dirname(prefsFile()), { recursive: true }); fs.writeFileSync(prefsFile(), JSON.stringify(o)) }
const load = async () => { vi.resetModules(); return await import('../../main/src/woke/app-prefs') }

describe('graphics-card drawing default', () => {
  beforeEach(() => {
    process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-prefs-'))
  })

  it('is off for a fresh install', async () => {
    expect((await load()).appPrefs().gpuDrawing).toBe(false)
  })

  it('turns off for a file that only holds an old default, either one', async () => {
    write({ autoUpdate: true, gpuDrawing: true })
    expect((await load()).appPrefs().gpuDrawing).toBe(false)
    write({ autoUpdate: true, gpuDrawing: false })
    expect((await load()).appPrefs().gpuDrawing).toBe(false)
  })

  it('keeps on for a player who turned it on', async () => {
    write({ gpuDrawing: true, gpuDrawingChosen: true })
    expect((await load()).appPrefs().gpuDrawing).toBe(true)
  })

  it('keeps a choice the player made, across starts', async () => {
    const first = await load()
    first.setAppPrefs({ gpuDrawing: false })
    first.setAppPrefs({ autoUpdate: false })
    const again = await load()
    expect(again.appPrefs().gpuDrawing).toBe(false)
    again.setAppPrefs({ gpuDrawing: true })
    expect((await load()).appPrefs().gpuDrawing).toBe(true)
  })
})

describe('stash reader (Net worth) default', () => {
  const config = (widgets: string[]) => {
    fs.mkdirSync(path.dirname(prefsFile()), { recursive: true })
    fs.writeFileSync(path.join(path.dirname(prefsFile()), 'config.json'), JSON.stringify({ widgets: widgets.map((wmType, i) => ({ wmId: i + 1, wmType })) }, null, 2))
  }
  beforeEach(() => {
    process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-prefs-'))
  })

  it('is on for a fresh install, not signed in', async () => {
    expect((await load()).appPrefs()).toMatchObject({ stashReader: true, stashReaderChosen: false, stashSignedIn: false, poe2StashSync: false })
  })

  it('turns on for an older file that only holds the old default', async () => {
    write({ autoUpdate: true, stashReader: false })
    config(['woke-search'])
    expect((await load()).appPrefs()).toMatchObject({ stashReader: true, stashSignedIn: false })
  })

  it('stays off for a player who had it on once and turned it off', async () => {
    write({ autoUpdate: true, stashReader: false })
    config(['woke-search', 'woke-net-worth'])
    expect((await load()).appPrefs().stashReader).toBe(false)
  })

  it('a player who had it on keeps it, signed in or not', async () => {
    write({ stashReader: true })
    expect((await load()).appPrefs()).toMatchObject({ stashReader: true, stashReaderChosen: true, stashSignedIn: true })
  })

  it('opening Net worth after the update is not taken for turning it off', async () => {
    write({ autoUpdate: true, stashReader: false })
    expect((await load()).appPrefs().stashReader).toBe(true)
    config(['woke-net-worth'])
    expect((await load()).appPrefs().stashReader).toBe(true)
  })

  it("off stays off while config.json can't be read, and is asked again at the next start", async () => {
    write({ autoUpdate: true, stashReader: false })
    const at = path.join(process.env.WOKE_FAKE_USER_DATA!, 'apt-data', 'config.json')
    fs.mkdirSync(at)
    expect((await load()).appPrefs().stashReader).toBe(false)
    fs.rmdirSync(at)
    config(['woke-search'])
    expect((await load()).appPrefs().stashReader).toBe(true)
  })

  it('off stays off across starts', async () => {
    (await load()).setAppPrefs({ stashReader: false })
    const again = await load()
    expect(again.appPrefs().stashReader).toBe(false)
    again.setAppPrefs({ autoUpdate: false })
    expect((await load()).appPrefs().stashReader).toBe(false)
  })
})

// The player's choices, in each game: a file that can't be read is never
// replaced with the defaults.
describe('a preferences file that cannot be read', () => {
  const MINE = {
    poe1: { wizardShown: true, autoUpdate: false, stashReader: true, game: 'poe1', gameChosen: true, lastGame: 'poe1' },
    poe2: { wizardShown: true, autoUpdate: false, poe2StashExclude: ['weapon'], poe2StashExcludeChosen: true, game: 'poe2', gameChosen: true, lastGame: 'poe2' }
  }
  const onDisk = () => JSON.parse(fs.readFileSync(prefsFile(), 'utf8'))
  const files = () => fs.readdirSync(path.dirname(prefsFile()))
  // Held open by antivirus or a sync tool, for this many reads.
  const holdFor = (reads: number) => {
    const real = fs.readFileSync
    let left = reads
    vi.spyOn(fs, 'readFileSync').mockImplementation(((file: fs.PathOrFileDescriptor, ...rest: unknown[]) => {
      if (file === prefsFile() && left-- > 0) throw Object.assign(new Error('EBUSY: resource busy or locked'), { code: 'EBUSY' })
      return (real as (...a: unknown[]) => unknown)(file, ...rest)
    }) as typeof fs.readFileSync)
  }

  beforeEach(() => {
    process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-prefs-'))
  })
  afterEach(() => { vi.restoreAllMocks() })

  for (const game of ['poe1', 'poe2'] as const) {
    it(`${game}: reads it when it is held only for a moment`, async () => {
      write(MINE[game])
      holdFor(2)
      expect((await load()).appPrefs()).toMatchObject(MINE[game])
    })

    it(`${game}: a change while it is held leaves the file as it was`, async () => {
      write(MINE[game])
      holdFor(Infinity)
      const p = await load()
      expect(p.appPrefs().game).toBe('auto')
      expect(p.setAppPrefs({ crashPrompt: false }).crashPrompt).toBe(false)
      expect(p.appPrefs().crashPrompt).toBe(false)
      vi.restoreAllMocks()
      expect(onDisk()).toEqual(MINE[game])
      expect(files()).toEqual(['woke-app.json'])
    })

    it(`${game}: changes go on top of the file once it reads`, async () => {
      write(MINE[game])
      holdFor(Infinity)
      const p = await load()
      p.setAppPrefs({ crashPrompt: false })
      vi.restoreAllMocks()
      const next = p.setAppPrefs({ alwaysAdmin: true })
      expect(next).toMatchObject({ ...MINE[game], crashPrompt: false, alwaysAdmin: true })
      expect(p.appPrefs()).toEqual(next)
      expect(onDisk()).toEqual(next)
    })

    // main.ts's start: the elevation question, then the game pick.
    it(`${game}: is waited for before the game is picked`, async () => {
      write(MINE[game])
      holdFor(6)
      const p = await load()
      const changes: unknown[] = []
      p.onAppPrefsChange(c => changes.push(c))
      expect(p.appPrefs().game).toBe('auto')
      const { startElevatedIfChosen } = await import('../../main/src/woke/run-as-admin')
      expect(await startElevatedIfChosen()).toBe(false)
      expect(p.appPrefs()).toMatchObject(MINE[game])
      expect(changes).toHaveLength(1)
    })

    it(`${game}: a game picked without it is not saved as the last one`, async () => {
      const other = game === 'poe1' ? 'poe2' : 'poe1'
      write({ game: 'auto', lastGame: game })
      holdFor(Infinity)
      const p = await load()
      p.setAppPrefs({ lastGame: other })
      expect(p.appPrefs().lastGame).toBe(other)
      vi.restoreAllMocks()
      p.setAppPrefs({ lastGame: other })
      p.setAppPrefs({ crashPrompt: false })
      expect(onDisk()).toMatchObject({ lastGame: game, crashPrompt: false })
    })

    it(`${game}: keeps a damaged file aside before starting over`, async () => {
      const damaged = JSON.stringify(MINE[game]).slice(0, -10)
      fs.mkdirSync(path.dirname(prefsFile()), { recursive: true })
      fs.writeFileSync(prefsFile(), damaged)
      const p = await load()
      p.setAppPrefs({ lastGame: game })
      const aside = files().filter(f => f.startsWith('woke-app.json.broken-'))
      expect(aside).toHaveLength(1)
      expect(fs.readFileSync(path.join(path.dirname(prefsFile()), aside[0]), 'utf8')).toBe(damaged)
      expect(onDisk()).toMatchObject({ autoUpdate: true, lastGame: game })
    })
  }
})

// Open in a program that lets others write to it but not replace it: Windows
// refuses the rename for as long as it's open.
it('saves a choice while another program keeps the file open', async () => {
  process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-prefs-'))
  write({ autoUpdate: true })
  const p = await load()
  const rename = vi.spyOn(fs, 'renameSync').mockImplementation(() => { throw Object.assign(new Error('EPERM: operation not permitted'), { code: 'EPERM' }) })
  p.setAppPrefs({ autoUpdate: false })
  rename.mockRestore()
  expect(JSON.parse(fs.readFileSync(prefsFile(), 'utf8')).autoUpdate).toBe(false)
  expect(fs.readdirSync(path.dirname(prefsFile()))).toEqual(['woke-app.json'])
})

describe('PoE 2 stash sync left-out list default', () => {
  beforeEach(() => {
    process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-prefs-'))
  })

  it('leaves out rare and magic gear on a fresh install', async () => {
    expect((await load()).appPrefs().poe2StashExclude).toEqual(['nonunique'])
  })

  it('gives an older file that saved the old empty default the new one', async () => {
    write({ poe2StashSync: true, poe2StashExclude: [] })
    expect((await load()).appPrefs().poe2StashExclude).toEqual(['nonunique'])
  })

  it('keeps a list the player picked before the default existed', async () => {
    write({ poe2StashExclude: ['weapon', 'armour', 'gem'] })
    const p = await load()
    expect(p.appPrefs().poe2StashExclude).toEqual(['weapon', 'armour', 'gem'])
    expect(p.appPrefs().poe2StashExcludeChosen).toBe(true)
  })

  it('a later save of another pref keeps the list the default, not a choice', async () => {
    const first = await load()
    first.setAppPrefs({ autoUpdate: false })
    const again = await load()
    expect(again.appPrefs().poe2StashExclude).toEqual(['nonunique'])
    expect(again.appPrefs().poe2StashExcludeChosen).toBe(false)
  })

  it('keeps an empty list once the player cleared it, across starts', async () => {
    const first = await load()
    first.setAppPrefs({ poe2StashExclude: [] })
    expect((await load()).appPrefs().poe2StashExclude).toEqual([])
  })
})
