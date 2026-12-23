// Pages and files main downloads as text: the lab layout page, shared builds
// and the PoE 2 filter levels.
import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { site } from '../fake-host/stubs/electron'
import { labLayoutImage } from '../../main/src/woke/lab-layout'
import { importBuild } from '../../main/src/woke/pob-builds'
import { setActiveGame, type Game } from '../../main/src/woke/game'

const FIXTURES = path.join(__dirname, '../fixtures')
const encode = (text: string) => zlib.deflateSync(Buffer.from(text)).toString('base64').replace(/\+/g, '-').replace(/\//g, '_')
const LAB = 'https://www.poelab.com/wfbra/'
const LAB_PAGE = '<img src="/logo.png"><img id="notesImg" src="/wp-content/labfiles/2026-12-23_uber.jpg">'

const BUILD: Record<Game, { link: string, asks: string, file: string[] }> = {
  poe1: { link: 'https://pobb.in/abc', asks: 'https://pobb.in/pob/abc', file: ['pob', 'Showcase.xml'] },
  poe2: { link: 'https://poe.ninja/poe2/pob/abc', asks: 'https://poe.ninja/poe2/pob/raw/abc', file: ['pob-poe2', 'Flameblast Gemling.xml'] }
}

let dir = ''
beforeEach(() => {
  dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-downloads-'))
  process.env.WOKE_FAKE_USER_DATA = dir
})
afterEach(() => {
  vi.useRealTimers()
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
  site.reply = null
  setActiveGame('poe1')
  fs.rmSync(dir, { recursive: true, force: true })
})

describe('downloads', () => {
  it('finds the lab layout picture on its page', async () => {
    site.reply = () => ({ status: 200, body: LAB_PAGE })
    expect(await labLayoutImage({ url: LAB })).toBe('https://www.poelab.com/wp-content/labfiles/2026-12-23_uber.jpg')
    site.reply = () => ({ status: 503, body: 'busy' })
    await expect(labLayoutImage({ url: LAB })).rejects.toThrow('poelab answered 503')
  })

  for (const game of ['poe1', 'poe2'] as const) {
    it(`${game}: imports a real build from its link`, async () => {
      setActiveGame(game)
      const { link, asks, file } = BUILD[game]
      const xml = fs.readFileSync(path.join(FIXTURES, ...file), 'utf8')
      const asked: string[] = []
      vi.stubGlobal('fetch', async (url: string, init: { headers: Record<string, string> }) => {
        asked.push(url)
        expect(init.headers['User-Agent']).toBe('woke-poe-trade')
        return new Response(encode(xml))
      })
      const { relPath } = await importBuild({ dir, input: link, name: 'Shared' })
      expect(asked).toEqual([asks])
      expect(fs.readFileSync(path.join(dir, relPath), 'utf8')).toBe(xml)
      vi.stubGlobal('fetch', async () => new Response('gone', { status: 404 }))
      await expect(importBuild({ dir, input: link })).rejects.toThrow("Couldn't download the build (404)")
    })
  }
})
