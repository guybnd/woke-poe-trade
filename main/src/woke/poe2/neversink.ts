// NeverSink's PoE 2 filter straight from GitHub (NeverSink-Filter-for-PoE2):
// every strictness level of one style, cached per version in the app's own
// folder, beside PoE 1's cache and never mixed with it. Same shape as
// ../neversink.ts, which stays PoE 1's: only the repo, the file names and the
// styles differ.
import { promises as fs } from 'fs'
import path from 'path'
import { promisify } from 'util'
import { brotliDecompress } from 'zlib'
import { app, net } from 'electron'
import { LEVELS, compareVersions, versionOf } from '../neversink'
import { writeAtomic } from '../data-files'
import { fetchText } from '../fetch-text'

const REPO = 'NeverSinkDev/NeverSink-Filter-for-PoE2'
const RAW = `https://raw.githubusercontent.com/${REPO}/`
const LATEST_RELEASE = `https://api.github.com/repos/${REPO}/releases/latest`

// Styles as NeverSink names their folders; '' is the default look.
export const STYLES2 = ['', 'AURA', 'COBALT', 'CUSTOMSOUNDS', 'DARKMODE', 'MYTHIC', 'VAAL', 'ZEN']

const HEADERS = { 'User-Agent': 'woke-poe-trade (loot filter editor)' }
const SPARE_FILE = 'data/poe2/spare-filter.json.br'
const MAX_BYTES = 8 * 1024 * 1024

function cacheRoot (): string {
  return path.join(app.getPath('userData'), 'woke', 'neversink-poe2')
}

function checkStyle (style: unknown): string {
  const s = typeof style === 'string' ? style.toUpperCase() : ''
  if (!STYLES2.includes(s)) throw new Error(`Unknown NeverSink style: ${String(style)}`)
  return s
}

function checkLevel (level: unknown): number {
  const n = Number(level)
  if (!Number.isInteger(n) || n < 0 || n >= LEVELS.length) throw new Error(`Unknown strictness: ${String(level)}`)
  return n
}

function checkVersion (v: unknown): string {
  if (typeof v !== 'string' || !/^[0-9][0-9a-z.]{0,20}$/i.test(v)) throw new Error('Bad version')
  return v
}

export function remoteName2 (ref: string, level: number, style: string): string {
  const file = style
    ? `(STYLE) ${style}/NeverSink's filter 2 - ${LEVELS[level]} (${style.toLowerCase()}) .filter`
    : `NeverSink's filter 2 - ${LEVELS[level]}.filter`
  return `${RAW}${encodeURIComponent(ref)}/${file.split('/').map(encodeURIComponent).join('/')}`
}

const fetchGitHub = (url: string, headers: Record<string, string>) => fetchText((u, init) => net.fetch(u, init), url, headers)

// The latest release, not whatever master holds right now.
async function releaseRef (): Promise<string> {
  try {
    const res = await fetchGitHub(LATEST_RELEASE, { ...HEADERS, Accept: 'application/vnd.github+json' })
    if (!res.ok) return 'main'
    const tag = (JSON.parse(res.text) as { tag_name?: unknown }).tag_name
    return typeof tag === 'string' && tag ? tag : 'main'
  } catch {
    return 'main'
  }
}

function localFile (version: string, style: string, level: number): string {
  return path.join(cacheRoot(), version, style || 'DEFAULT', `${LEVELS[level]}.filter`)
}

async function get (url: string, range?: string): Promise<string> {
  const res = await fetchGitHub(url, range ? { ...HEADERS, Range: range } : HEADERS)
  if (!res.ok) throw new Error(`GitHub answered ${res.status} for ${decodeURIComponent(url.slice(RAW.length))}`)
  if (res.text.length > MAX_BYTES) throw new Error('Download too large')
  return res.text
}

// The newest version on GitHub and the top of its changelog.
export async function latestNeverSink2 (): Promise<{ version: string, changes: string }> {
  const ref = await releaseRef()
  const head = await get(remoteName2(ref, 1, ''), 'bytes=0-4095')
  const version = versionOf(head)
  if (!version) throw new Error('No version line in NeverSink\'s PoE 2 filter')
  let changes = ''
  try {
    const log = await get(`${RAW}${encodeURIComponent(ref)}/CHANGELOG.md`, 'bytes=0-6143')
    const parts = log.split(/^-{10,}\s*$/m)
    const at = parts.findIndex(p => p.includes(version))
    changes = (at >= 0 ? parts.slice(at, at + 2).join('\n') : '').replace(/^#\s*/gm, '').replace(/\*\*/g, '').trim().slice(0, 1500)
  } catch {}
  return { version, changes }
}

// Downloads all strictness levels of a style into the cache. With `spare`, a
// download that fails answers with what's on this PC instead: the newer of
// the last whole copy downloaded and the one that ships with the app.
export async function downloadNeverSink2 (args: { style?: string, spare?: boolean }): Promise<{ version: string, spare?: true }> {
  const style = checkStyle(args?.style ?? '')
  try {
    return { version: await downloadStyle(style) }
  } catch (err) {
    const version = args?.spare ? await spareStyle(style) : null
    if (!version) throw err
    return { version, spare: true }
  }
}

async function downloadStyle (style: string): Promise<string> {
  const ref = await releaseRef()
  const texts = await Promise.all(LEVELS.map((_, i) => get(remoteName2(ref, i, style))))
  const version = versionOf(texts[1])
  if (!version) throw new Error('Downloaded filter has no version line')
  if (texts.some(t => versionOf(t) !== version)) throw new Error('GitHub changed while downloading, try again')
  await store(version, style, texts)
  return version
}

async function store (version: string, style: string, texts: string[]): Promise<void> {
  await Promise.all(texts.map((t, i) => writeAtomic(localFile(version, style, i), t)))
}

// The newest version the cache has every level of in this style.
async function cachedStyle (style: string): Promise<string | null> {
  for (const version of await cachedNeverSink2()) {
    const whole = await Promise.all(LEVELS.map((_, i) => fs.access(localFile(version, style, i)))).then(() => true, () => false)
    if (whole) return version
  }
  return null
}

// The copy shipped with the app (renderer/scripts/build-spare-filter2.mjs),
// put in the cache like a download.
async function spareStyle (style: string): Promise<string | null> {
  const cached = await cachedStyle(style)
  return await unpackSpare(style, cached).catch(() => cached)
}

// Unless `cached` is at least as new: then that one stands.
async function unpackSpare (style: string, cached: string | null): Promise<string> {
  // The overlay's files sit in the packaged app's root; in dev they're the renderer's.
  const packed = await fs.readFile(path.join(app.getAppPath(), app.isPackaged ? '' : '../renderer/public', SPARE_FILE))
  const { version, styles } = JSON.parse((await promisify(brotliDecompress)(packed)).toString('utf8')) as { version: string, styles: Record<string, string[]> }
  if (cached && compareVersions(cached, version) >= 0) return cached
  await store(checkVersion(version), style, styles[style])
  return version
}

export async function readNeverSink2 (args: { version: string, style?: string, level: number }): Promise<{ text: string }> {
  const file = localFile(checkVersion(args?.version), checkStyle(args?.style ?? ''), checkLevel(args?.level))
  return { text: await fs.readFile(file, 'utf8') }
}

// Cached versions, newest first.
export async function cachedNeverSink2 (): Promise<string[]> {
  try {
    const versions = (await fs.readdir(cacheRoot(), { withFileTypes: true })).filter(d => d.isDirectory()).map(d => d.name)
    return versions.sort((a, b) => compareVersions(b, a))
  } catch {
    return []
  }
}

// Keeps the newest few versions so the cache doesn't grow forever.
export async function pruneNeverSink2 (args: { keep?: number }): Promise<void> {
  const keep = Math.max(2, Number(args?.keep) || 3)
  for (const old of (await cachedNeverSink2()).slice(keep)) {
    await fs.rm(path.join(cacheRoot(), old), { recursive: true, force: true })
  }
}
