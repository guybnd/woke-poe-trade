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
  'tips/essences.json', 'tips/corpses.json', 'tips/unique-drop-tiers.json', 'tree/passive-tree.json', 'league/viscera.json', 'mod-tiers.json', 'league/ninja-icons.json', 'league/vaults.json', 'map-bonuses.json', 'league/patches.json']
// Of those, the ones that apply to PoE 2 too. A PoE 2 app downloads only
// these (no items, stats or PoE 1 league files), into a folder of their own.
export const BOTH_GAMES_FILES = ['league/patches.json']
export const BOTH_GAMES_DIR = 'all-games'
const MAX_FILE_BYTES = 32 * 1024 * 1024
// A stalled download must not hold up every later check.
const DOWNLOAD_TIMEOUT_MS = 90_000

export type Fetcher = (url: string, signal: AbortSignal) => Promise<{ ok: boolean, status: number, text: () => Promise<string> }>

interface Manifest {
  format: number
  version: number
  files: Record<string, Record<string, string>>
  // Hashes of SHARED_FILES. Older apps ignore it.
  shared?: Record<string, string>
}

export interface CheckArgs {
  language: unknown
  // 'poe2': only BOTH_GAMES_FILES, for an app on PoE 2's data.
  game?: unknown
  bundled: number
  // The app's own hashes of SHARED_FILES, from its data-version.json.
  bundledShared?: unknown
  // The app's own items/stats hashes for this language: a file the same as
  // the app's isn't downloaded (a version bump for the patch list alone
  // fetches no item data, and the page rebuilds nothing).
  bundledFiles?: unknown
}

function sharedHashes (value: unknown, names: readonly string[] = SHARED_FILES): Record<string, string> {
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
  const lang = args.game === 'poe2' ? BOTH_GAMES_DIR : language(args.language)
  const version = await cachedVersion(lang)
  if (version == null) return null
  if (version > args.bundled) return version
  await fs.rm(path.join(liveDataRoot(), lang), { recursive: true, force: true })
  return null
}

const checking = new Map<string, Promise<number | null>>()

function isManifest (value: Manifest | null, lang: string): value is Manifest {
  return value != null && Number.isInteger(value.format) && Number.isInteger(value.version) &&
    FILES.every(name => typeof value.files?.[lang]?.[name] === 'string')
}

// Into place by renames: anything failing, even a file antivirus has open, leaves
// the old set whole.
async function moveIntoPlace (fresh: string, target: string) {
  const old = `${target}.old`
  await fs.rm(old, { recursive: true, force: true }).catch(() => {})
  let hadOld = true
  try {
    await fs.rename(target, old)
  } catch (e) {
    if ((e as NodeJS.ErrnoException).code !== 'ENOENT') throw e
    hadOld = false
  }
  try {
    await fs.rename(fresh, target)
  } catch (e) {
    if (hadOld) await fs.rename(old, target).catch(() => {})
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

async function download (lang: string, bundled: number, bundledShared: Record<string, string>, bundledFiles: Partial<Record<typeof FILES[number], string>>, fetcher: Fetcher): Promise<number | null> {
  const manifest = JSON.parse(await getText(fetcher, `${RAW}/data-version.json`)) as Manifest | null
  if (!isManifest(manifest, lang)) throw new Error('The version file is not usable')
  const have = Math.max(bundled, await cachedVersion(lang) ?? 0)
  // A new format needs a new app: leave it to the next release.
  if (manifest.format !== FORMAT || !(manifest.version > have)) {
    return await cachedLiveData({ language: lang, bundled })
  }

  const hashes = manifest.files[lang]
  const root = liveDataRoot()
  const target = path.join(root, lang)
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
  const shared = sharedHashes(manifest.shared)
  const sharedTexts = await Promise.all(Object.entries(shared)
    .filter(([name, hash]) => bundledShared[name] !== hash)
    .map(async ([name, hash]) => {
      const text = await readIfHash(path.join(target, name), hash) ?? await getText(fetcher, `${RAW}/${name}`)
      if (hashOf(text) !== hash) throw new Error(`${name} doesn't match its hash`)
      return [name, text] as const
    }))

  const fresh = path.join(root, `${lang}.new`)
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

// PoE 2: the same version file and hashes, but only the files both games use.
async function downloadBothGames (bundled: number, bundledShared: Record<string, string>, fetcher: Fetcher): Promise<number | null> {
  const manifest = JSON.parse(await getText(fetcher, `${RAW}/data-version.json`)) as Manifest | null
  if (manifest == null || !Number.isInteger(manifest.format) || !Number.isInteger(manifest.version)) throw new Error('The version file is not usable')
  const have = Math.max(bundled, await cachedVersion(BOTH_GAMES_DIR) ?? 0)
  if (manifest.format !== FORMAT || !(manifest.version > have)) {
    return await cachedLiveData({ language: null, bundled, game: 'poe2' })
  }
  const root = liveDataRoot()
  const target = path.join(root, BOTH_GAMES_DIR)
  const shared = sharedHashes(manifest.shared, BOTH_GAMES_FILES)
  const sharedTexts = await Promise.all(Object.entries(shared)
    .filter(([name, hash]) => bundledShared[name] !== hash)
    .map(async ([name, hash]) => {
      const text = await readIfHash(path.join(target, name), hash) ?? await getText(fetcher, `${RAW}/${name}`)
      if (hashOf(text) !== hash) throw new Error(`${name} doesn't match its hash`)
      return [name, text] as const
    }))
  const fresh = path.join(root, `${BOTH_GAMES_DIR}.new`)
  await fs.rm(fresh, { recursive: true, force: true })
  await fs.mkdir(fresh, { recursive: true })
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
  const poe2 = args.game === 'poe2'
  const lang = poe2 ? BOTH_GAMES_DIR : language(args.language)
  let running = checking.get(lang)
  if (!running) {
    running = (poe2
      ? downloadBothGames(args.bundled, sharedHashes(args.bundledShared, BOTH_GAMES_FILES), fetcher)
      : download(lang, args.bundled, sharedHashes(args.bundledShared), fileHashes(args.bundledFiles), fetcher)).finally(() => { checking.delete(lang) })
    checking.set(lang, running)
  }
  return running
}
