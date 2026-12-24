// Where the OCR files are read from, and the download when no folder has
// them all (main/src/woke/ocr-dir.ts).
import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { brotliCompressSync } from 'zlib'
import { app, net } from 'electron'
import { PACKED_DIR, ocrManifest, sha256, unpackOcr } from '../../main/build/unpack-ocr.mjs'
import { OCR_FILES, USER_OCR_DIR, ocrDir, missingOcrFiles, ensureOcrFiles, lastOcrDownloadError } from '../../main/src/woke/ocr-dir'
import { checkOcr, ensureOcr } from '../../main/src/woke/map-scan'

const fakeNet = net as unknown as { fetch?: (url: string) => Promise<Response> }

let root: string
const prevUserData = process.env.WOKE_FAKE_USER_DATA

beforeEach(() => {
  root = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-ocr-dir-'))
  process.env.WOKE_FAKE_USER_DATA = root
})
afterEach(() => {
  process.env.WOKE_FAKE_USER_DATA = prevUserData
  delete fakeNet.fetch
  fs.rmSync(root, { recursive: true, force: true })
})

function fill (dir: string, names: string[]) {
  fs.mkdirSync(dir, { recursive: true })
  for (const n of names) fs.writeFileSync(path.join(dir, n), n)
}

describe('ocr dir', () => {
  it('uses the config folder when it has every file', () => {
    fill(USER_OCR_DIR(), OCR_FILES)
    expect(ocrDir()).toBe(USER_OCR_DIR())
    expect(missingOcrFiles(ocrDir())).toEqual([])
  })

  it('a config folder from an older version, with OpenCV in it, still counts', () => {
    fill(USER_OCR_DIR(), [...OCR_FILES, 'opencv.js', 'opencv_js.wasm'])
    expect(ocrDir()).toBe(USER_OCR_DIR())
  })

  it('lists what a partial folder lacks', () => {
    fill(USER_OCR_DIR(), ['tesseract-core-simd.js'])
    expect(missingOcrFiles(USER_OCR_DIR())).toEqual(OCR_FILES.filter(f => f !== 'tesseract-core-simd.js'))
  })

  it('the missing-files message points at our guide, not the original app', () => {
    const check = checkOcr()
    if (process.platform !== 'win32') return
    expect(check.ok).toBe(false)
    expect(check.message).toContain('guybnd.github.io/woke-poe-trade/ocr-guide')
    expect(check.message).not.toContain('Awakened')
  })
})

describe('packed OCR files', () => {
  it('every one unpacks to what the manifest says', () => {
    const out = path.join(root, 'out')
    const names = ocrManifest().map(f => f.name)
    expect(unpackOcr(out, { retired: true })).toEqual(names)
    expect(fs.readdirSync(out).sort()).toEqual([...names].sort())
    for (const f of ocrManifest()) expect(sha256(fs.readFileSync(path.join(out, f.name)))).toBe(f.sha256)
    expect(names).toEqual(expect.arrayContaining(OCR_FILES))
  })

  it('OpenCV is out of what ships and of what the app looks for, also in a build folder that had it', () => {
    const out = path.join(root, 'out')
    unpackOcr(out, { retired: true })
    expect(fs.readdirSync(out)).toContain('opencv.js')
    expect(unpackOcr(out)).toEqual([])
    expect(fs.readdirSync(out).sort()).toEqual([...OCR_FILES, 'heist-lock.bmp'].sort())
    expect(OCR_FILES.filter(f => f.includes('opencv'))).toEqual([])
  })

  it('OpenCV stays in the repo, packed, for the app versions that download it', () => {
    for (const name of ['opencv.js', 'opencv_js.wasm']) {
      expect(ocrManifest().find(f => f.name === name)).toMatchObject({ needed: false, retired: true })
      expect(fs.existsSync(path.join(PACKED_DIR, `${name}.br`))).toBe(true)
    }
  })

  it('unpacking again replaces only a file that changed', () => {
    const out = path.join(root, 'out')
    unpackOcr(out)
    expect(unpackOcr(out)).toEqual([])
    fs.writeFileSync(path.join(out, 'tesseract-core-simd.js'), 'damaged')
    expect(unpackOcr(out)).toEqual(['tesseract-core-simd.js'])
  })
})

describe('ocr download', () => {
  // The app only repairs on Windows; CI runs these on Linux.
  const platform = process.platform
  beforeEach(() => { Object.defineProperty(process, 'platform', { value: 'win32' }) })
  afterEach(() => { Object.defineProperty(process, 'platform', { value: platform }) })
  const RAW = 'https://raw.githubusercontent.com/guybnd/woke-poe-trade/'
  const packed = (name: string) => fs.readFileSync(path.join(PACKED_DIR, `${name}.br`))
  // GitHub, holding the packed files at the refs given.
  function serve (refs: string[], change: (name: string, bytes: Buffer) => Buffer = (_, b) => b) {
    const calls: string[] = []
    fakeNet.fetch = async (url) => {
      calls.push(url)
      const [ref, ...rest] = url.slice(RAW.length).split('/')
      const name = path.basename(rest.join('/'), '.br')
      if (!url.startsWith(RAW) || !refs.includes(ref) || rest.join('/') !== `main/ocr-files/${name}.br`) return new Response('404', { status: 404 })
      return new Response(new Uint8Array(change(name, packed(name))))
    }
    return calls
  }
  const isWhole = (dir: string) => ocrManifest().filter(f => f.needed).every(f => sha256(fs.readFileSync(path.join(dir, f.name))) === f.sha256)
  // Past the pause a failed download in an earlier test left behind.
  let ahead = 0
  const passRetryPause = () => {
    vi.useRealTimers()
    ahead += 10 * 60 * 1000
    vi.setSystemTime(Date.now() + ahead)
  }
  afterEach(() => { vi.useRealTimers() })

  it("downloads the needed files from this version's tag into the config folder", async () => {
    const calls = serve([`v${app.getVersion()}`])
    // A player's own extra language stays, a damaged file is replaced.
    fill(USER_OCR_DIR(), ['kor.traineddata', 'tesseract-core-simd.js'])

    await ensureOcrFiles()
    expect(calls.sort()).toEqual(OCR_FILES.map(f => `${RAW}v${app.getVersion()}/main/ocr-files/${f}.br`).sort())
    expect(isWhole(USER_OCR_DIR())).toBe(true)
    expect(fs.readdirSync(USER_OCR_DIR()).sort()).toEqual([...OCR_FILES, 'kor.traineddata'].sort())
    expect(ocrDir()).toBe(USER_OCR_DIR())

    // Complete now: no second download.
    await ensureOcrFiles()
    expect(calls).toHaveLength(OCR_FILES.length)
  })

  it('falls back to master for a version with no tag', async () => {
    serve(['master'])
    await ensureOcrFiles()
    expect(isWhole(USER_OCR_DIR())).toBe(true)
  })

  it("takes what the installer's copy still has and downloads the rest", async () => {
    const resources = path.join(root, 'resources')
    unpackOcr(path.join(resources, 'cv-ocr'))
    fs.rmSync(path.join(resources, 'cv-ocr', 'tesseract-core-simd.wasm'))
    const stub = app as unknown as { isPackaged: boolean }
    const proc = process as unknown as { resourcesPath?: string }
    const before = proc.resourcesPath
    stub.isPackaged = true
    proc.resourcesPath = resources
    try {
      const calls = serve(['master'])
      await ensureOcrFiles()
      expect(calls.every(u => u.endsWith('/tesseract-core-simd.wasm.br'))).toBe(true)
      expect(isWhole(USER_OCR_DIR())).toBe(true)
    } finally {
      stub.isPackaged = false
      proc.resourcesPath = before
    }
  })

  for (const [what, change] of [
    ['a changed file', () => brotliCompressSync(Buffer.from('something else'))],
    ['a cut-off file', (b: Buffer) => b.subarray(0, 1000)]
  ] as Array<[string, (b: Buffer) => Buffer]>) {
    it(`writes nothing at all over ${what}`, async () => {
      passRetryPause()
      serve(['master'], (name, b) => name === 'eng.traineddata' ? change(b) : b)
      fill(USER_OCR_DIR(), ['tesseract-core-simd.js'])
      await ensureOcrFiles()
      expect(lastOcrDownloadError()).toContain('eng.traineddata')
      expect(fs.readdirSync(USER_OCR_DIR())).toEqual(['tesseract-core-simd.js'])
      expect(fs.readFileSync(path.join(USER_OCR_DIR(), 'tesseract-core-simd.js'), 'utf8')).toBe('tesseract-core-simd.js')
    })
  }

  it('a slow download says so instead of holding the request', async () => {
    passRetryPause()
    let finish!: (r: Response) => void
    const answer = new Promise<Response>(resolve => { finish = resolve })
    fakeNet.fetch = async () => (await answer).clone()
    const check = await ensureOcr(50)
    expect(check.ok).toBe(false)
    expect(check.message).toContain('Downloading the OCR files')
    finish(new Response('nope', { status: 500 }))
    await ensureOcr(5_000)
  })

  it('a failed download is reported and not retried right away', async () => {
    passRetryPause()
    let calls = 0
    fakeNet.fetch = async () => { calls++; return new Response('nope', { status: 404 }) }
    await ensureOcrFiles()
    expect(lastOcrDownloadError()).toContain('404')
    expect(checkOcr().message).toContain('Downloading them failed')
    const asked = calls
    await ensureOcrFiles()
    expect(calls).toBe(asked)
  })
})
