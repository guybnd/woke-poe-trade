// Where the OCR data (opencv + tesseract) lives. Files the player put in the
// config folder win (other languages, newer data); otherwise the copy that
// ships with the installer is used. When neither folder is complete (an
// antivirus took the installer's copy, an old partial folder), the files are
// downloaded once into the config folder.
import { app, net } from 'electron'
import { createHash } from 'crypto'
import fs from 'fs'
import path from 'path'
import { promisify } from 'util'
import { brotliDecompress } from 'zlib'
import { files as OCR_MANIFEST } from '../../ocr-files/manifest.json'
import { move } from './live-data'

const unpack = promisify(brotliDecompress)
type OcrFile = typeof OCR_MANIFEST[number]

export const USER_OCR_DIR = () => path.join(app.getPath('userData'), 'apt-data/cv-ocr')
export const BUNDLED_OCR_DIR = () => app.isPackaged ? path.join(process.resourcesPath, 'cv-ocr') : path.join(__dirname, '../build/cv-ocr')

// Everything the OCR worker loads; the .wasm files sit next to their .js.
export const OCR_FILES = OCR_MANIFEST.filter(f => f.needed).map(f => f.name)

export const OCR_GUIDE_URL = 'https://guybnd.github.io/woke-poe-trade/ocr-guide'

export function missingOcrFiles (dir: string): string[] {
  try {
    const have = new Set(fs.readdirSync(dir))
    return OCR_FILES.filter(f => !have.has(f))
  } catch {
    return [...OCR_FILES]
  }
}

export function ocrDir (): string {
  const user = USER_OCR_DIR()
  if (!missingOcrFiles(user).length) return user
  const bundled = BUNDLED_OCR_DIR()
  if (!missingOcrFiles(bundled).length) return bundled
  return user
}

let fetching: Promise<void> | null = null
let lastFailure: { at: number, error: string } | null = null
// After a failed download, wait this long before trying again on the next check.
const RETRY_MS = 5 * 60 * 1000

export function lastOcrDownloadError (): string | null {
  return lastFailure?.error ?? null
}

export function ocrDownloading (): boolean {
  return fetching != null
}

// Makes sure some folder has every OCR file, downloading them into the config
// folder when none does. Resolves either way; read ocrDir() afterwards.
// With waitMs, gives up waiting after that long (the download goes on).
export async function ensureOcrFiles (waitMs?: number): Promise<void> {
  if (!missingOcrFiles(ocrDir()).length) return
  if (process.platform !== 'win32') return
  if (lastFailure && Date.now() - lastFailure.at < RETRY_MS) return
  if (!fetching) {
    fetching = downloadOcrFiles(USER_OCR_DIR())
      .then(() => { lastFailure = null })
      .catch((err: unknown) => {
        lastFailure = { at: Date.now(), error: err instanceof Error ? err.message : String(err) }
      })
      .finally(() => { fetching = null })
  }
  if (waitMs == null) {
    await fetching
    return
  }
  let timer: ReturnType<typeof setTimeout> | undefined
  await Promise.race([fetching, new Promise<void>(resolve => { timer = setTimeout(resolve, waitMs) })])
  clearTimeout(timer)
}

// Where this version's packed files are on GitHub. The release tag holds
// exactly what this version shipped, whatever master has by then; master
// covers builds that have no tag (a dev build).
const packedUrls = (name: string) => [`v${app.getVersion()}`, 'master']
  .map(ref => `https://raw.githubusercontent.com/guybnd/woke-poe-trade/${ref}/main/ocr-files/${name}.br`)

function hasFile (file: string, sha256: string): boolean {
  try {
    return createHash('sha256').update(fs.readFileSync(file)).digest('hex') === sha256
  } catch {
    return false
  }
}

async function fetchOcrFile (file: OcrFile): Promise<Buffer> {
  let reason = ''
  for (const url of packedUrls(file.name)) {
    try {
      // net.fetch goes through the system proxy, like the app's other requests.
      const res = await net.fetch(url, { signal: AbortSignal.timeout(60_000) })
      if (!res.ok) throw new Error(`HTTP ${res.status}`)
      const plain = await unpack(Buffer.from(await res.arrayBuffer()), { maxOutputLength: file.bytes })
      if (createHash('sha256').update(plain).digest('hex') !== file.sha256) throw new Error('not the expected file')
      return plain
    } catch (err) {
      reason = err instanceof Error ? err.message : String(err)
    }
  }
  throw new Error(`${file.name}: ${reason}`)
}

// Fills `dest` with the files the OCR worker loads: from the installer's copy
// where that one is intact, the rest from GitHub. The player's other files
// (more languages) stay.
async function downloadOcrFiles (dest: string): Promise<void> {
  const absent = new Set(missingOcrFiles(dest))
  const wanted = OCR_MANIFEST.filter(f => f.needed && !hasFile(path.join(dest, f.name), f.sha256))
  // Everything is in hand and checked before the first file is written.
  const ready = await Promise.all(wanted.map(async (file) => {
    const shipped = path.join(BUNDLED_OCR_DIR(), file.name)
    const data = hasFile(shipped, file.sha256) ? fs.readFileSync(shipped) : await fetchOcrFile(file)
    return { name: file.name, data }
  }))
  // The absent ones last: the folder counts as complete only once every
  // replaced file is in place too.
  ready.sort((a, b) => Number(absent.has(a.name)) - Number(absent.has(b.name)))
  fs.mkdirSync(dest, { recursive: true })
  const part = (name: string) => path.join(dest, `${name}.part`)
  try {
    for (const { name, data } of ready) fs.writeFileSync(part(name), data)
    for (const { name } of ready) await move(part(name), path.join(dest, name))
  } finally {
    for (const { name } of ready) fs.rmSync(part(name), { force: true })
  }
}
