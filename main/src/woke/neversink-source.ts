// One NeverSink repo on GitHub: every strictness level of one style, cached
// per version in the app's own folder (never the game's filter folder, so the
// game's filter list doesn't fill up with copies). PoE 1 (neversink.ts) and
// PoE 2 (poe2/neversink.ts) each make one with their repo, file names, styles
// and cache folder; the download, cache and changelog code is shared.
import { promises as fs } from 'fs'
import path from 'path'
import { app, net } from 'electron'

export const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']

const HEADERS = { 'User-Agent': 'woke-poe-trade (loot filter editor)' }
const MAX_BYTES = 8 * 1024 * 1024

export interface NeverSinkRepo {
  // "owner/name" on GitHub.
  repo: string
  // The branch used when GitHub says nothing about releases.
  fallbackRef: string
  // The file name before " - <LEVEL>", e.g. "NeverSink's filter".
  fileStem: string
  // Styles as NeverSink names their folders; '' is the default look.
  styles: string[]
  // Folder under <userData>/woke.
  cacheDir: string
  // What marks this version's section in CHANGELOG.md.
  changelogMark: (version: string) => string
  // Name used in the "no version line" error.
  label: string
}

export function versionOf (text: string): string | null {
  return /^#\s*VERSION:\s*(\S+)/m.exec(text.slice(0, 4096))?.[1] ?? null
}

export function compareVersions (a: string, b: string): number {
  return a.localeCompare(b, 'en', { numeric: true, sensitivity: 'base' })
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

export function neverSinkSource (src: NeverSinkRepo) {
  const RAW = `https://raw.githubusercontent.com/${src.repo}/`
  const LATEST_RELEASE = `https://api.github.com/repos/${src.repo}/releases/latest`

  const cacheRoot = (): string => path.join(app.getPath('userData'), 'woke', src.cacheDir)

  function checkStyle (style: unknown): string {
    const s = typeof style === 'string' ? style.toUpperCase() : ''
    if (!src.styles.includes(s)) throw new Error(`Unknown NeverSink style: ${String(style)}`)
    return s
  }

  function remoteName (ref: string, level: number, style: string): string {
    const file = style
      ? `(STYLE) ${style}/${src.fileStem} - ${LEVELS[level]} (${style.toLowerCase()}) .filter`
      : `${src.fileStem} - ${LEVELS[level]}.filter`
    return `${RAW}${encodeURIComponent(ref)}/${file.split('/').map(encodeURIComponent).join('/')}`
  }

  // woke: the latest release, not whatever the default branch holds right now,
  // so an unfinished commit never reaches a player. With no answer, that branch.
  async function releaseRef (): Promise<string> {
    try {
      const res = await net.fetch(LATEST_RELEASE, { headers: { ...HEADERS, Accept: 'application/vnd.github+json' } })
      if (!res.ok) return src.fallbackRef
      const tag = (await res.json() as { tag_name?: unknown }).tag_name
      return typeof tag === 'string' && tag ? tag : src.fallbackRef
    } catch {
      return src.fallbackRef
    }
  }

  const localFile = (version: string, style: string, level: number): string =>
    path.join(cacheRoot(), version, style || 'DEFAULT', `${LEVELS[level]}.filter`)

  async function get (url: string, range?: string): Promise<string> {
    const res = await net.fetch(url, { headers: range ? { ...HEADERS, Range: range } : HEADERS })
    if (!res.ok) throw new Error(`GitHub answered ${res.status} for ${decodeURIComponent(url.slice(RAW.length))}`)
    const text = await res.text()
    if (text.length > MAX_BYTES) throw new Error('Download too large')
    return text
  }

  // The newest version on GitHub and the top of its changelog.
  async function latest (): Promise<{ version: string, changes: string }> {
    const ref = await releaseRef()
    const head = await get(remoteName(ref, 1, ''), 'bytes=0-4095')
    const version = versionOf(head)
    if (!version) throw new Error(`No version line in ${src.label}`)
    let changes = ''
    try {
      const log = await get(`${RAW}${encodeURIComponent(ref)}/CHANGELOG.md`, 'bytes=0-6143')
      // The first version section only.
      const parts = log.split(/^-{10,}\s*$/m)
      const at = parts.findIndex(p => p.includes(src.changelogMark(version)))
      changes = (at >= 0 ? parts.slice(at, at + 2).join('\n') : '').replace(/^#\s*/gm, '').replace(/\*\*/g, '').trim().slice(0, 1500)
    } catch {}
    return { version, changes }
  }

  // Downloads all strictness levels of a style into the cache. Returns the
  // version actually downloaded (the repo can move on between check and download).
  async function download (args: { style?: string }): Promise<{ version: string }> {
    const style = checkStyle(args?.style ?? '')
    const ref = await releaseRef()
    const texts = await Promise.all(LEVELS.map((_, i) => get(remoteName(ref, i, style))))
    const version = versionOf(texts[1])
    if (!version) throw new Error('Downloaded filter has no version line')
    if (texts.some(t => versionOf(t) !== version)) throw new Error('GitHub changed while downloading, try again')
    const dir = path.dirname(localFile(version, style, 0))
    await fs.mkdir(dir, { recursive: true })
    await Promise.all(texts.map(async (t, i) => {
      const file = localFile(version, style, i)
      await fs.writeFile(file + '.tmp', t, 'utf8')
      await fs.rename(file + '.tmp', file)
    }))
    return { version }
  }

  async function read (args: { version: string, style?: string, level: number }): Promise<{ text: string }> {
    const file = localFile(checkVersion(args?.version), checkStyle(args?.style ?? ''), checkLevel(args?.level))
    return { text: await fs.readFile(file, 'utf8') }
  }

  // Cached versions (newest first) with the styles each has.
  async function cached (): Promise<Array<{ version: string, styles: string[] }>> {
    let versions: string[]
    try {
      versions = (await fs.readdir(cacheRoot(), { withFileTypes: true })).filter(d => d.isDirectory()).map(d => d.name)
    } catch {
      return []
    }
    const out: Array<{ version: string, styles: string[] }> = []
    for (const version of versions) {
      try {
        const styles = (await fs.readdir(path.join(cacheRoot(), version))).map(s => s === 'DEFAULT' ? '' : s)
        out.push({ version, styles })
      } catch {}
    }
    // woke: numeric compare, so a hotfix letter sorts inside its version
    // (8.20.1e before 8.20.2). Padding made "1e" sort above "2", and pruning
    // then deleted the newest version.
    return out.sort((a, b) => compareVersions(b.version, a.version))
  }

  // Keeps the newest `keep` versions so the cache doesn't grow forever.
  async function prune (args: { keep?: number }): Promise<void> {
    const keep = Math.max(2, Number(args?.keep) || 3)
    for (const old of (await cached()).slice(keep)) {
      await fs.rm(path.join(cacheRoot(), old.version), { recursive: true, force: true })
    }
  }

  return { remoteName, latest, download, read, cached, prune }
}
