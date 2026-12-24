// Newer item and stat data from this repo, so a league's new items work without a
// release. Fixed address, fixed languages and every file checked against the
// hashes in the version file. The page decides whether to use what's here.
import { createHash } from 'crypto'
import { promises as fs } from 'fs'
import path from 'path'
import { dataDir } from './data-files'

const RAW = 'https://raw.githubusercontent.com/guybnd/woke-poe-trade/master/renderer/public/data'
const FORMAT = 1
const LANGUAGES = ['en', 'ru', 'cmn-Hant', 'ko']
const FILES = ['items', 'stats'] as const
// Data every language shares: item tooltips and the passive tree. Only these
// names are ever fetched, and only when they differ from the app's own copy.
export const SHARED_FILES = ['tips/bases.json', 'tips/base-extras.json', 'tips/drops.json', 'tips/gems.json', 'tips/items.json', 'tips/uniques.json', 'tips/unique-extras.json', 'tips/vestigial.json',
  'tips/essences.json', 'tips/corpses.json', 'tips/unique-drop-tiers.json', 'tree/passive-tree.json', 'tree/timeless.json', 'league/viscera.json', 'mod-tiers.json', 'craft-mods.json', 'corrupted-implicits.json', 'league/ninja-icons.json', 'league/vaults.json', 'map-bonuses.json', 'league/patches.json', 'tips/keywords.json']
// PoE 2's: its own tables, and the patch list both games use. A PoE 2 app
// downloads these and PoE 2's items and stats, into a folder of their own,
// and never PoE 1's files.
export const POE2_FILES = ['poe2/affinities.json', 'poe2/bespoke-pools.json', 'poe2/areas.json', 'poe2/base-drops.json', 'poe2/bosses.json', 'poe2/campaign-route.json', 'poe2/corruption.json', 'poe2/forgemarks.json', 'poe2/emotions.json', 'poe2/corruption-special.json', 'poe2/expedition-mods.json', 'poe2/filter-names.json', 'poe2/gem-levels.json', 'poe2/item-text.json',
  'poe2/maps.json', 'poe2/mod-tiers.json', 'poe2/explicit-pools.json', 'poe2/passive-tree.json', 'poe2/trials.json', 'poe2/uniques.json', 'poe2/waystone-mods.json', 'league/patches.json', 'poe2/day1-prices.json', 'poe2/exchange-groups.json', 'poe2/unique-no-trade.json', 'poe2/quest-items.json', 'poe2/keywords.json']
export const POE2_DIR = 'poe2'
// PoE 2's items and stats in the version file and on GitHub: English only.
const POE2_LANG = 'poe2/en'
// Raised with formats.poe2 in the version file when PoE 2's data needs a newer
// app, without stopping PoE 1's updates.
const POE2_FORMAT = 1
// Where a PoE 2 app before this kept the patch list.
const OLD_POE2_DIR = 'all-games'
const MAX_FILE_BYTES = 32 * 1024 * 1024
// A stalled download must not hold up every later check.
const DOWNLOAD_TIMEOUT_MS = 90_000

export type Fetcher = (url: string, signal: AbortSignal) => Promise<{ ok: boolean, status: number, text: () => Promise<string> }>

interface Manifest {
  format: number
  version: number
  files: Record<string, Record<string, string>>
  // Hashes of SHARED_FILES and POE2_FILES. Older apps ignore those they don't know.
  shared?: Record<string, string>
  formats?: { poe2?: number }
}

// What a game's download is: its folder, its item files' key, its other files.
interface Source { dir: string, lang: string, names: readonly string[], poe2: boolean }

const sourceOf = (args: { game?: unknown, language: unknown }): Source => {
  if (args.game === 'poe2') return { dir: POE2_DIR, lang: POE2_LANG, names: POE2_FILES, poe2: true }
  const lang = language(args.language)
  return { dir: lang, lang, names: SHARED_FILES, poe2: false }
}

export interface CheckArgs {
  language: unknown
  // 'poe2': PoE 2's items, stats and POE2_FILES, whatever the language.
  game?: unknown
  bundled: number
  // The app's own hashes of the shared files, from its data-version.json.
  bundledShared?: unknown
  // The app's own items/stats hashes for this language: a file the same as
  // the app's isn't downloaded (a version bump for the patch list alone
  // fetches no item data, and the page rebuilds nothing).
  bundledFiles?: unknown
}

function sharedHashes (value: unknown, names: readonly string[]): Record<string, string> {
  const out: Record<string, string> = {}
  if (value && typeof value === 'object') {
    for (const name of names) {
      const hash = (value as Record<string, unknown>)[name]
      if (typeof hash === 'string') out[name] = hash
    }
  }
  return out
}

export const liveDataRoot = () => dataDir('live-data')

function language (value: unknown): string {
  if (typeof value !== 'string' || !LANGUAGES.includes(value)) throw new Error('Unknown language')
  return value
}

// Without carriage returns, as bump-data-version.mjs hashes them.
function hashOf (text: string): string {
  return createHash('sha256').update(text.replace(/\r\n/g, '\n')).digest('hex')
}

async function cachedVersion (lang: string): Promise<number | null> {
  try {
    const { version } = JSON.parse(await fs.readFile(path.join(liveDataRoot(), lang, 'version.json'), 'utf8')) as { version: unknown }
    return typeof version === 'number' ? version : null
  } catch {
    return null
  }
}

async function getText (fetcher: Fetcher, url: string): Promise<string> {
  const res = await fetcher(url, AbortSignal.timeout(DOWNLOAD_TIMEOUT_MS))
  if (!res.ok) throw new Error(`GitHub answered ${res.status}`)
  const text = await res.text()
  if (text.length > MAX_FILE_BYTES) throw new Error('Download too large')
  return text
}

// The version to use for this language, if it's newer than the app's own data.
// An app update can bring newer data than the download, which then just goes.
export async function cachedLiveData (args: { language: unknown, bundled: number, game?: unknown }): Promise<number | null> {
  return await cachedFor(sourceOf(args), args.bundled)
}

async function cachedFor (source: Source, bundled: number): Promise<number | null> {
  if (source.poe2) await fs.rm(path.join(liveDataRoot(), OLD_POE2_DIR), { recursive: true, force: true }).catch(() => {})
  const version = await cachedVersion(source.dir)
  if (version == null) return null
  if (version > bundled) return version
  await fs.rm(path.join(liveDataRoot(), source.dir), { recursive: true, force: true })
  return null
}

const checking = new Map<string, Promise<number | null>>()

function isManifest (value: Manifest | null, lang: string): value is Manifest {
  return value != null && Number.isInteger(value.format) && Number.isInteger(value.version) &&
    FILES.every(name => typeof value.files?.[lang]?.[name] === 'string')
}

// Windows refuses to move a folder while antivirus reads the files just written
// in it, usually for well under a second.
export async function move (from: string, to: string) {
  for (let wait = 50; ; wait *= 2) {
    try {
      await fs.rename(from, to)
      return
    } catch (e) {
      const { code } = e as NodeJS.ErrnoException
      if (wait > 800 || (code !== 'EPERM' && code !== 'EBUSY' && code !== 'EACCES')) throw e
      await new Promise(resolve => { setTimeout(resolve, wait) })
    }
  }
}

// Into place by renames: anything failing, even a file antivirus has open, leaves
// the old set whole.
async function moveIntoPlace (fresh: string, target: string) {
  const old = `${target}.old`
  await fs.rm(old, { recursive: true, force: true }).catch(() => {})
  let hadOld = true
  try {
    await move(target, old)
  } catch (e) {
    if ((e as NodeJS.ErrnoException).code !== 'ENOENT') throw e
    hadOld = false
  }
  try {
    await move(fresh, target)
  } catch (e) {
    if (hadOld) await move(old, target).catch(() => {})
    throw e
  }
  await fs.rm(old, { recursive: true, force: true }).catch(() => {})
}

async function readIfHash (file: string, hash: string): Promise<string | null> {
  try {
    const text = await fs.readFile(file, 'utf8')
    return hashOf(text) === hash ? text : null
  } catch {
    return null
  }
}

function fileHashes (value: unknown): Partial<Record<typeof FILES[number], string>> {
  const out: Partial<Record<typeof FILES[number], string>> = {}
  if (value && typeof value === 'object') {
    for (const name of FILES) {
      const hash = (value as Record<string, unknown>)[name]
      if (typeof hash === 'string') out[name] = hash
    }
  }
  return out
}

async function download (source: Source, bundled: number, bundledShared: Record<string, string>, bundledFiles: Partial<Record<typeof FILES[number], string>>, fetcher: Fetcher): Promise<number | null> {
  const manifest = JSON.parse(await getText(fetcher, `${RAW}/data-version.json`)) as Manifest | null
  const { dir, lang } = source
  if (!isManifest(manifest, lang)) throw new Error('The version file is not usable')
  const have = Math.max(bundled, await cachedVersion(dir) ?? 0)
  // A new format needs a new app: leave it to the next release.
  const readable = manifest.format === FORMAT && (!source.poe2 || (manifest.formats?.poe2 ?? POE2_FORMAT) === POE2_FORMAT)
  if (!readable || !(manifest.version > have)) return await cachedFor(source, bundled)

  const hashes = manifest.files[lang]
  const root = liveDataRoot()
  const target = path.join(root, dir)
  // Items and stats: only those that differ from the app's own, taken from
  // the last download when it already has them.
  const itemFiles = FILES.filter(name => bundledFiles[name] !== hashes[name])
  const texts = await Promise.all(itemFiles.map(async (name) => {
    const text = await readIfHash(path.join(target, `${name}.ndjson`), hashes[name]) ?? await getText(fetcher, `${RAW}/${lang}/${name}.ndjson`)
    if (hashOf(text) !== hashes[name]) throw new Error(`${name}.ndjson doesn't match its hash`)
    return text
  }))

  // Tooltips and the tree: only those that differ from the app's own, taken
  // from the last download when it already has them.
  const shared = sharedHashes(manifest.shared, source.names)
  const sharedTexts = await Promise.all(Object.entries(shared)
    .filter(([name, hash]) => bundledShared[name] !== hash)
    .map(async ([name, hash]) => {
      const text = await readIfHash(path.join(target, name), hash) ?? await getText(fetcher, `${RAW}/${name}`)
      if (hashOf(text) !== hash) throw new Error(`${name} doesn't match its hash`)
      return [name, text] as const
    }))

  const fresh = path.join(root, `${dir}.new`)
  await fs.rm(fresh, { recursive: true, force: true })
  await fs.mkdir(fresh, { recursive: true })
  await Promise.all(itemFiles.map(async (name, i) => { await fs.writeFile(path.join(fresh, `${name}.ndjson`), texts[i]) }))
  // Which item files the download has, by hash: the page reloads item data
  // only when these change. Older downloads have no list and both files.
  await fs.writeFile(path.join(fresh, 'files.json'), JSON.stringify(Object.fromEntries(itemFiles.map(name => [name, hashes[name]]))))
  for (const [name, text] of sharedTexts) {
    await fs.mkdir(path.dirname(path.join(fresh, name)), { recursive: true })
    await fs.writeFile(path.join(fresh, name), text)
  }
  await fs.writeFile(path.join(fresh, 'shared.json'), JSON.stringify(sharedTexts.map(([name]) => name)))
  await fs.writeFile(path.join(fresh, 'version.json'), JSON.stringify({ version: manifest.version }))
  await moveIntoPlace(fresh, target)
  return manifest.version
}

// Returns the version to use, newly downloaded or not, or null for the bundled data.
export function checkLiveData (args: CheckArgs, fetcher: Fetcher): Promise<number | null> {
  const source = sourceOf(args)
  let running = checking.get(source.dir)
  if (!running) {
    running = download(source, args.bundled, sharedHashes(args.bundledShared, source.names), fileHashes(args.bundledFiles), fetcher).finally(() => { checking.delete(source.dir) })
    checking.set(source.dir, running)
  }
  return running
}
