// Pages and files main downloads as text: the lab layout page, shared builds
// and the PoE 2 filter levels.
import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { net, site } from '../fake-host/stubs/electron'
import { labLayoutImage } from '../../main/src/woke/lab-layout'
import { importBuild } from '../../main/src/woke/pob-builds'
import { latestNeverSink2 } from '../../main/src/woke/poe2/neversink'
import { setActiveGame, type Game } from '../../main/src/woke/game'

const FIXTURES = path.join(__dirname, '../fixtures')
const encode = (text: string) => zlib.deflateSync(Buffer.from(text)).toString('base64').replace(/\+/g, '-').replace(/\//g, '_')
const LAB = 'https://www.poelab.com/wfbra/'
const LAB_PAGE = '<img src="/logo.png"><img id="notesImg" src="/wp-content/labfiles/2026-12-23_uber.jpg">'

const BUILD: Record<Game, { link: string, asks: string, file: string[] }> = {
  poe1: { link: 'https://pobb.in/abc', asks: 'https://pobb.in/pob/abc', file: ['pob', 'Showcase.xml'] },
  poe2: { link: 'https://poe.ninja/poe2/pob/abc', asks: 'https://poe.ninja/poe2/pob/raw/abc', file: ['pob-poe2', 'Flameblast Gemling.xml'] }
}

// A site that takes the request and never answers, or stops halfway.
const silent = () => new Promise<Response>(() => {})
const halfway = async () => new Response(new ReadableStream({ start (c) { c.enqueue(new TextEncoder().encode('Show')) } }))

// How a download ended once this much time went by ('waiting': it hasn't).
async function after (ms: number, run: () => Promise<unknown>): Promise<string> {
  vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] })
  let end = 'waiting'
  run().then(() => { end = 'done' }, (e: Error) => { end = e.message })
  await vi.advanceTimersByTimeAsync(ms)
  vi.useRealTimers()
  return end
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

    it(`${game}: gives up on a build site that stops answering`, async () => {
      setActiveGame(game)
      const { link, asks } = BUILD[game]
      for (const fetch of [silent, halfway]) {
        vi.stubGlobal('fetch', fetch)
        expect(await after(16_000, () => importBuild({ dir, input: link }))).toBe(`${new URL(asks).hostname} stopped answering. Try again later.`)
      }
    })
  }

  it('gives up on a lab page that stops answering', async () => {
    for (const fetch of [silent, halfway]) {
      vi.spyOn(net, 'fetch').mockImplementation(fetch)
      expect(await after(16_000, () => labLayoutImage({ url: LAB }))).toBe('www.poelab.com stopped answering. Try again later.')
    }
  })

  // Two requests in turn: the release, then the filter itself.
  it('poe2: gives up on the filter download when GitHub stops answering', async () => {
    vi.spyOn(net, 'fetch').mockImplementation(silent)
    expect(await after(31_000, () => latestNeverSink2())).toBe('raw.githubusercontent.com stopped answering. Try again later.')
  })

  it('lets a slow page that keeps coming finish', async () => {
    const parts = LAB_PAGE.match(/.{1,20}/g)!
    vi.spyOn(net, 'fetch').mockImplementation(async () => new Response(new ReadableStream({
      async pull (c) {
        await new Promise(resolve => setTimeout(resolve, 10_000))
        const part = parts.shift()
        if (part) c.enqueue(new TextEncoder().encode(part))
        else c.close()
      }
    })))
    expect(await after(100_000, () => labLayoutImage({ url: LAB }))).toBe('done')
  })
})
