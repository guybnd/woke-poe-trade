// PoE 2's filter download, and what stands in when it fails
// (main/src/woke/poe2/neversink.ts).
import { describe, it, expect, beforeEach, afterEach } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { net } from 'electron'
import { LEVELS, versionOf } from '../../main/src/woke/neversink'
import { STYLES2, cachedNeverSink2, downloadNeverSink2, readNeverSink2 } from '../../main/src/woke/poe2/neversink'

const fake = net as unknown as { fetch: (url: string) => Promise<Response> }
const realFetch = fake.fetch
const prevUserData = process.env.WOKE_FAKE_USER_DATA
let root: string
let calls: string[]

// GitHub with one version, or gone (null).
function github (version: string | null) {
  calls = []
  fake.fetch = async (url) => {
    calls.push(url)
    if (!version) return new Response('', { status: 404 })
    if (url.includes('/releases/latest')) return new Response(JSON.stringify({ tag_name: version }))
    return new Response(`# VERSION: ${version}\n# ${decodeURIComponent(url)}\nShow\n`)
  }
}

beforeEach(() => {
  root = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-ns2-'))
  process.env.WOKE_FAKE_USER_DATA = root
})
afterEach(() => {
  process.env.WOKE_FAKE_USER_DATA = prevUserData
  fake.fetch = realFetch
  fs.rmSync(root, { recursive: true, force: true })
})

describe("PoE 2's filter download", () => {
  it('a download that works is used, spare or not', async () => {
    github('9.9.9')
    expect(await downloadNeverSink2({ style: '', spare: true })).toEqual({ version: '9.9.9' })
    expect(calls).toHaveLength(1 + LEVELS.length)
    expect((await readNeverSink2({ version: '9.9.9', style: '', level: 3 })).text).toContain('3-STRICT.filter')
  })

  for (const style of STYLES2) {
    it(`GitHub gone, nothing downloaded before: the shipped copy (${style || 'default'} style)`, async () => {
      github(null)
      const got = await downloadNeverSink2({ style, spare: true })
      expect(got.spare).toBe(true)
      const texts = await Promise.all(LEVELS.map(async (_, level) => (await readNeverSink2({ version: got.version, style, level })).text))
      expect(new Set(texts).size).toBe(LEVELS.length)
      for (const t of texts) {
        expect(versionOf(t)).toBe(got.version)
        expect(t.match(/^Show/gm)!.length).toBeGreaterThan(100)
      }
    })
  }

  it('GitHub gone: the newest whole copy downloaded before comes first', async () => {
    github('8.0.0')
    await downloadNeverSink2({ style: '' })
    github('9.9.9')
    await downloadNeverSink2({ style: '' })
    github('9.10.0')
    await downloadNeverSink2({ style: '' })
    fs.rmSync(path.join(root, 'woke/neversink-poe2/9.10.0/DEFAULT', `${LEVELS[4]}.filter`))
    github(null)
    expect(await downloadNeverSink2({ style: '', spare: true })).toEqual({ version: '9.9.9', spare: true })
  })

  it('GitHub gone: a copy older than the shipped one gives way to it', async () => {
    github('0.0.1')
    await downloadNeverSink2({ style: '' })
    github(null)
    const got = await downloadNeverSink2({ style: '', spare: true })
    expect(got.spare).toBe(true)
    expect(got.version).not.toBe('0.0.1')
    expect(versionOf((await readNeverSink2({ version: got.version, style: '', level: 2 })).text)).toBe(got.version)
  })

  it('an update you ask for still fails when GitHub does', async () => {
    github(null)
    await expect(downloadNeverSink2({ style: '' })).rejects.toThrow('404')
    expect(await cachedNeverSink2()).toEqual([])
  })
})
