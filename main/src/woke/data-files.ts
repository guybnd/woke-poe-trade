// Shared file helpers for the toolkit's data in the app's user data folder
// (market history, sessions, the sales log, and small keyed documents), so
// every store writes the same safe way.
import fsSync, { promises as fs } from 'fs'
import path from 'path'
import { app } from 'electron'
import type { WokeHandlers } from '../../../ipc/woke-ops'
import { activeGame, type Game } from './game'

export const dataDir = (name: string) => path.join(app.getPath('userData'), name)

// A store kept per game (market history, sessions, trades, net worth): PoE 1
// keeps the folder it always had, PoE 2 gets its own beside it
// ("woke-market-poe2"), so neither game's data mixes into the other's.
// The renderer's gameStoreName (web/woke/game-profile.ts) names it the same.
export function gameStoreName (name: string, game: Game): string {
  return game === 'poe1' ? name : `${name}-${game}`
}
export const gameDataDir = (name: string, game: Game = activeGame()) => dataDir(gameStoreName(name, game))

// League names (and ids) as file names: short words with spaces.
export function safeName (s: string): string {
  const name = s.replace(/[^\w .-]/g, '_').slice(0, 80)
  // "." and ".." would point at the folder itself or the one above it.
  return !name || /^\.+$/.test(name) ? '_' : name
}

export function leagueName (league: unknown): string {
  return safeName(typeof league === 'string' && league ? league : 'Unknown league')
}

const heldOpen = (e: unknown) => ['EPERM', 'EBUSY', 'EACCES'].includes((e as NodeJS.ErrnoException).code ?? '')

// Windows refuses to replace a file another program (antivirus, a sync tool,
// the game reading its filter) has open for a moment: try again a few times.
export async function renameRetrying (from: string, to: string, waits = [50, 150, 400, 1000]): Promise<void> {
  for (const wait of waits) {
    try {
      await fs.rename(from, to)
      return
    } catch (e) {
      if (!heldOpen(e)) throw e
      await new Promise(resolve => setTimeout(resolve, wait))
    }
  }
  await fs.rename(from, to)
}

// Write to a temp file, flush it to disk, and rename, so neither a crash nor
// a power cut leaves half a file (or an empty one) behind. A rename that
// antivirus blocks for a moment is retried instead of losing the save.
export async function writeAtomic (file: string, data: string, opts: {
  // false: a missing folder fails the write (it's the player's to make).
  makeDir?: boolean
  // For a file another running copy of the app may write too (a dev build
  // beside the installed one): this copy's temp file is its own.
  ownTmp?: boolean
  // Written in place when it can't be replaced: a program that keeps the file
  // open can refuse the rename for good and still let others write.
  orInPlace?: boolean
} = {}) {
  if (opts.makeDir !== false) await fs.mkdir(path.dirname(file), { recursive: true })
  const tmp = opts.ownTmp ? `${file}.${process.pid}.tmp` : `${file}.tmp`
  try {
    const handle = await fs.open(tmp, 'w')
    try {
      await handle.writeFile(data, 'utf8')
      await handle.sync()
    } finally {
      await handle.close()
    }
    await renameRetrying(tmp, file)
  } catch (e) {
    await fs.rm(tmp, { force: true }).catch(() => {})
    if (!opts.orInPlace || !heldOpen(e)) throw e
    await fs.writeFile(file, data, 'utf8')
  }
}

// Nothing else runs in the main process meanwhile: short waits only.
const SYNC_WAITS = [20, 60, 120]
function retryingSync<T> (fn: () => T, waits: number[]): T {
  for (const wait of waits) {
    try {
      return fn()
    } catch (e) {
      if (!heldOpen(e)) throw e
      Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, wait)
    }
  }
  return fn()
}

// writeAtomic for the small files read and written before anything can wait
// (app preferences, the update note written on the way out). In place when the
// file can't be replaced (writeAtomic's orInPlace).
export function writeAtomicSync (file: string, data: string) {
  fsSync.mkdirSync(path.dirname(file), { recursive: true })
  const tmp = `${file}.tmp`
  try {
    const fd = fsSync.openSync(tmp, 'w')
    try {
      fsSync.writeFileSync(fd, data, 'utf8')
      fsSync.fsyncSync(fd)
    } finally {
      fsSync.closeSync(fd)
    }
    retryingSync(() => { fsSync.renameSync(tmp, file) }, SYNC_WAITS)
  } catch (e) {
    try { fsSync.rmSync(tmp, { force: true }) } catch {}
    if (!heldOpen(e)) throw e
    fsSync.writeFileSync(file, data, 'utf8')
  }
}

// JSON from a file, null when missing or unreadable.
export async function readJson<T> (file: string): Promise<T | null> {
  try {
    return JSON.parse(await fs.readFile(file, 'utf8')) as T
  } catch {
    return null
  }
}

// Only a missing file means "nothing yet": a file that can't be read right
// now (locked by antivirus or a sync tool) throws, so a read-change-write
// never replaces data with nothing. A file that isn't valid JSON is moved
// aside, kept for the player, and starts over.
export async function readJsonStrict<T> (file: string, empty: T): Promise<T> {
  let text: string
  try {
    text = await fs.readFile(file, 'utf8')
  } catch (e) {
    if ((e as NodeJS.ErrnoException).code === 'ENOENT') return empty
    throw e
  }
  try {
    return JSON.parse(text) as T
  } catch {
    await fs.rename(file, `${file}.broken-${Date.now()}`)
    return empty
  }
}

// readJsonStrict for a file read before anything can wait. A file held open
// for a moment is tried again (`waits`) before it throws.
export function readJsonStrictSync<T> (file: string, empty: T, waits = SYNC_WAITS): T {
  let text: string
  try {
    text = retryingSync(() => fsSync.readFileSync(file, 'utf8'), waits)
  } catch (e) {
    if ((e as NodeJS.ErrnoException).code === 'ENOENT') return empty
    throw e
  }
  try {
    return JSON.parse(text) as T
  } catch {
    retryingSync(() => { fsSync.renameSync(file, `${file}.broken-${Date.now()}`) }, waits)
    return empty
  }
}

export async function listDir (dir: string): Promise<string[]> {
  try {
    return await fs.readdir(dir)
  } catch {
    return []
  }
}

// Runs writes one at a time, so two saves never interleave.
export function writeQueue () {
  let queue: Promise<unknown> = Promise.resolve()
  return function queued<T> (fn: () => Promise<T>): Promise<T> {
    const next = queue.catch(() => {}).then(fn)
    queue = next
    return next
  }
}

// Keyed JSON documents for modules with small data (imported league
// histories, the price check log): <userData>/woke-docs/<collection>/<key>.json.
// They used to live in the overlay's IndexedDB / localStorage, which belong to
// the overlay's port and looked empty when the port changed.
const docsRoot = () => dataDir('woke-docs')
const docFile = (collection: unknown, key: unknown) => {
  if (typeof collection !== 'string' || !collection || typeof key !== 'string' || !key) throw new Error('No collection or key given.')
  return path.join(docsRoot(), safeName(collection), `${safeName(key)}.json`)
}
const queued = writeQueue()

// Resolves once every document write asked for so far is on disk (quitting).
export async function docWritesDone (): Promise<void> {
  await queued(async () => {})
}

export const docHandlers: Partial<WokeHandlers> = {
  'doc-get': async ({ collection, key }) => await readJson(docFile(collection, key)),
  'doc-get-strict': async ({ collection, key }) => await readJsonStrict<unknown>(docFile(collection, key), null),
  'doc-list': async ({ collection }) => {
    if (typeof collection !== 'string' || !collection) throw new Error('No collection given.')
    const dir = path.join(docsRoot(), safeName(collection))
    const out: unknown[] = []
    for (const name of await listDir(dir)) {
      if (!name.endsWith('.json')) continue
      const doc = await readJson(path.join(dir, name))
      if (doc != null) out.push(doc)
    }
    return out
  },
  'doc-put': async ({ collection, key, value }) => {
    const file = docFile(collection, key)
    return await queued(async () => { await writeAtomic(file, JSON.stringify(value)); return true })
  },
  'doc-exists': async ({ collection, key }) => {
    try {
      await fs.stat(docFile(collection, key))
      return true
    } catch (e) {
      if ((e as NodeJS.ErrnoException).code === 'ENOENT') return false
      throw e
    }
  },
  'doc-delete': async ({ collection, key }) => {
    const file = docFile(collection, key)
    return await queued(async () => { await fs.rm(file, { force: true }); return true })
  }
}
