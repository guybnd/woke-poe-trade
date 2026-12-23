// Files main writes whole or not at all, through data-files.ts: the loot
// filter, the live PoB build, the PoE 2 filter cache, the update note, the
// Claude link's key and the character record. Real filters and builds from
// both games.
import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { site } from '../fake-host/stubs/electron'
import { defaultFilterDir, listFilters, readFilter, writeFilter } from '../../main/src/woke/loot-filter'
import { LIVE_FOLDER, saveLiveBuild } from '../../main/src/woke/pob-builds'
import { cachedNeverSink2, downloadNeverSink2, readNeverSink2 } from '../../main/src/woke/poe2/neversink'
import { pointPobAtBuild } from '../../main/src/woke/pob-launch'
import { pobFlavour } from '../../main/src/woke/pob-game'
import { takeUpdateNote, writeUpdateNote } from '../../main/src/woke/rollback'
import { initClaudeLink } from '../../main/src/woke/claude-link'
import { fileStore } from '../../main/src/woke/personal/character-sync'
import type { CharacterSnapshot } from '../../main/src/woke/personal/character-sync'
import { LEVELS } from '../../main/src/woke/neversink'
import { setActiveGame, type Game } from '../../main/src/woke/game'

const FIXTURES = path.join(__dirname, '../fixtures')
const gunzip = (...parts: string[]) => zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, ...parts))).toString('utf8')
const userData = () => process.env.WOKE_FAKE_USER_DATA!
const LIVE_NOTE = 'Woke PoE Trade writes this file again on each read'

// Antivirus or a sync tool holding the file for a moment.
const busy = () => Object.assign(new Error('EPERM: operation not permitted'), { code: 'EPERM' })

const REAL: Record<Game, { filter: string[], build: string[] }> = {
  poe1: { filter: ['filters', 'neversink', '1-REGULAR.filter.gz'], build: ['pob', 'Showcase.xml'] },
  poe2: { filter: ['filters', 'neversink2-1.0', '1-REGULAR.filter.gz'], build: ['pob-poe2', 'Flameblast Gemling.xml'] }
}

beforeEach(() => {
  process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-safe-writes-'))
})
afterEach(() => {
  vi.restoreAllMocks()
  site.reply = null
  setActiveGame('poe1')
  fs.rmSync(userData(), { recursive: true, force: true })
})

for (const game of ['poe1', 'poe2'] as const) {
  describe(`${game}: the loot filter file`, () => {
    beforeEach(() => { setActiveGame(game) })

    it('is replaced whole, with nothing left beside it', async () => {
      const text = gunzip(...REAL[game].filter)
      const dir = defaultFilterDir()
      fs.mkdirSync(dir, { recursive: true })
      const first = await writeFilter({ name: 'Woke.filter', text: 'Show\n' })
      expect(first.path).toBe(path.join(dir, 'Woke.filter'))
      await writeFilter({ name: 'Woke.filter', text })
      expect((await readFilter({ name: 'Woke.filter' })).text).toBe(text)
      expect((await listFilters({})).files.map(f => f.name)).toEqual(['Woke.filter'])
      expect(fs.readdirSync(dir)).toEqual(['Woke.filter'])
    })

    // A folder that isn't there is a wrong folder: the game would never see a
    // filter saved into one made up for it.
    it('fails in a folder that is not there, and makes none', async () => {
      const dir = path.join(userData(), 'gone')
      await expect(writeFilter({ dir, name: 'Woke.filter', text: 'Show\n' })).rejects.toThrow('ENOENT')
      expect(fs.existsSync(dir)).toBe(false)
    })
  })

  describe(`${game}: the live PoB build`, () => {
    beforeEach(() => { setActiveGame(game) })
    const live = () => fs.readFileSync(path.join(FIXTURES, ...REAL[game].build), 'utf8') + `<!-- ${LIVE_NOTE} -->`

    it('is written over by each read, with nothing left beside it', async () => {
      const dir = path.join(userData(), 'Builds')
      const xml = live()
      await saveLiveBuild({ dir, name: 'SlayMe', xml: xml + '<!-- before -->' })
      expect(await saveLiveBuild({ dir, name: 'SlayMe', xml })).toEqual({ relPath: 'Live/SlayMe.xml' })
      expect(fs.readFileSync(path.join(dir, LIVE_FOLDER, 'SlayMe.xml'), 'utf8')).toBe(xml)
      expect(fs.readdirSync(path.join(dir, LIVE_FOLDER))).toEqual(['SlayMe.xml'])
    })

    it('waits while another program holds the file', async () => {
      const dir = path.join(userData(), 'Builds')
      const xml = live()
      vi.spyOn(fs.promises, 'rename').mockRejectedValueOnce(busy()).mockRejectedValueOnce(busy())
      await saveLiveBuild({ dir, name: 'SlayMe', xml })
      expect(fs.readFileSync(path.join(dir, LIVE_FOLDER, 'SlayMe.xml'), 'utf8')).toBe(xml)
      expect(fs.readdirSync(path.join(dir, LIVE_FOLDER))).toEqual(['SlayMe.xml'])
    })

    it("leaves the player's own file of that name alone", async () => {
      const dir = path.join(userData(), 'Builds')
      const file = path.join(dir, LIVE_FOLDER, 'SlayMe.xml')
      fs.mkdirSync(path.dirname(file), { recursive: true })
      fs.writeFileSync(file, '<PathOfBuilding/>')
      await expect(saveLiveBuild({ dir, name: 'SlayMe', xml: live() })).rejects.toThrow("isn't a file this app wrote")
      expect(fs.readFileSync(file, 'utf8')).toBe('<PathOfBuilding/>')
    })
  })
}

for (const game of ['poe1', 'poe2'] as const) {
  describe(`${game}: PoB's Settings.xml`, () => {
    const setUp = () => {
      setActiveGame(game)
      const { root } = pobFlavour()
      const dir = path.join(userData(), 'PoB')
      const file = path.join(dir, 'Settings.xml')
      fs.mkdirSync(dir)
      fs.writeFileSync(file, `<${root}>\n\t<Mode mode="LIST"/>\n\t<Misc buildPath="D:/B"/>\n</${root}>\n`)
      return { dir, file, exe: path.join(dir, 'PoB.exe') }
    }

    it('is never written over in place, so a crash leaves it whole', async () => {
      const { dir, file, exe } = setUp()
      const written = vi.spyOn(fs.promises, 'writeFile')
      await pointPobAtBuild(exe, 'D:/B/a.xml')
      expect(written).not.toHaveBeenCalled()
      expect(fs.readFileSync(file, 'utf8')).toMatch(/<Arg string="D:\/B\/a\.xml"\/>[\s\S]*<Misc buildPath="D:\/B"\/>/)
      expect(fs.readdirSync(dir)).toEqual(['Settings.xml'])
    })

    it('is still pointed at the build while a program keeps it open', async () => {
      const { dir, file, exe } = setUp()
      vi.spyOn(fs.promises, 'rename').mockRejectedValue(busy())
      await pointPobAtBuild(exe, 'D:/B/a.xml')
      expect(fs.readFileSync(file, 'utf8')).toContain('<Arg string="D:/B/a.xml"/>')
      expect(fs.readdirSync(dir)).toEqual(['Settings.xml'])
    })
  })
}

// PoE 2's filter releases, answered from the fixtures.
const levelTexts = LEVELS.map(name => gunzip('filters', 'neversink2-1.0', `${name}.filter.gz`))
const filterSite = (url: string) => {
  if (url.includes('api.github.com')) return { status: 200, body: JSON.stringify({ tag_name: '1.0' }) }
  const level = LEVELS.findIndex(name => decodeURIComponent(url).endsWith(`- ${name}.filter`))
  return level < 0 ? null : { status: 200, body: levelTexts[level] }
}

describe("poe2: the filter author's levels", () => {
  it('are cached whole, one file a level', async () => {
    site.reply = filterSite
    const { version } = await downloadNeverSink2({})
    expect(await cachedNeverSink2()).toEqual([version])
    for (let level = 0; level < LEVELS.length; level++) {
      expect((await readNeverSink2({ version, level })).text).toBe(levelTexts[level])
    }
    const dir = path.join(userData(), 'woke', 'neversink-poe2', version, 'DEFAULT')
    expect(fs.readdirSync(dir).sort()).toEqual(LEVELS.map(l => `${l}.filter`).sort())
  })

  it('wait while another program holds one', async () => {
    site.reply = filterSite
    vi.spyOn(fs.promises, 'rename').mockRejectedValueOnce(busy())
    const { version } = await downloadNeverSink2({})
    expect((await readNeverSink2({ version, level: 0 })).text).toBe(levelTexts[0])
  })
})

describe('small files kept beside the settings', () => {
  const aptData = () => path.join(userData(), 'apt-data')

  it('the update note is shown once, on the version it names', () => {
    writeUpdateNote('1.330.46')
    expect(JSON.parse(fs.readFileSync(path.join(aptData(), 'woke-update-note.json'), 'utf8'))).toEqual({ version: '1.330.46' })
    expect(takeUpdateNote('1.330.46')).toEqual({ shown: '1.330.46', failed: null })
    expect(takeUpdateNote('1.330.46')).toEqual({ shown: null, failed: null })
    expect(fs.readdirSync(aptData())).toEqual([])
  })

  it("the Claude link's new key is the one on disk", async () => {
    const ops = new Map<string, (args: unknown) => Promise<unknown>>()
    initClaudeLink({
      server: { sendEventTo () {} } as never,
      logger: { write () {} } as never,
      op: async () => null,
      register: ((op: string, fn: never) => { ops.set(op, fn) }) as never
    })
    await ops.get('claude-link-new-key')!({})
    const { token } = JSON.parse(fs.readFileSync(path.join(aptData(), 'woke-claude-link.json'), 'utf8'))
    expect(token).toMatch(/^[\w-]{32}$/)
    expect(fs.readdirSync(aptData())).toEqual(['woke-claude-link.json'])
  })

  it('the character record is written over whole', async () => {
    const dir = path.join(userData(), 'woke-character')
    const store = fileStore(dir)
    const snapshot = (level: number) => ({ version: 3, account: 'guy', readAt: 5000, character: { name: 'SlayMe', league: 'Covens', class: 'Slayer', level }, gear: [], gems: [], tree: { nodes: [], clusterNodes: [], masteries: {}, jewels: [] } }) as CharacterSnapshot
    await store.save(snapshot(90))
    await store.save(snapshot(91))
    expect((await store.load())?.character.level).toBe(91)
    expect(fs.readdirSync(dir).sort()).toEqual(['characters', 'current.json'])
    expect(fs.readdirSync(path.join(dir, 'characters'))).toEqual(['SlayMe.json'])
  })
})
