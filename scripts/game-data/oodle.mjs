// The one place a third-party decompressor is used. The game's bundles are
// packed with Oodle (Kraken and friends), a closed format; the open decoder
// (ooz, wrapped for Node as `ooz-wasm`) is GPL-3.0, so this MIT repo neither
// carries it nor a rewrite of it. It is a build-time package only: nothing of
// it ships in the app.
//
// Everything else in scripts/game-data sees `decompress(packed, size)` and
// nothing more, so another decoder can take its place here.
//
// Where the decoder comes from, first hit wins:
//   1. GAME_DATA_OOZ: a folder holding a copy of the package
//   2. the package installed by `npm ci --prefix scripts/game-data` (exact
//      version and hash in package-lock.json)
//   3. the kept copy in .game-data-cache/ooz-wasm-<version>, for the day npm no
//      longer has it. Make one with
//        node scripts/game-data/oodle.mjs --keep [folder]
//      It copies the whole package, licence included. The folder is gitignored
//      on purpose: a private copy is fine under the GPL, handing the compiled
//      file out from this repo would oblige us to hand out its source as well.
//
// A copy (1 and 3) is only loaded when its files hash to the ones below.
import fs from 'node:fs/promises'
import path from 'node:path'
import { createHash } from 'node:crypto'
import { fileURLToPath, pathToFileURL } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const PACKAGE = 'ooz-wasm'
export const PINNED = {
  version: '2.0.0',
  sha256: {
    'index.js': '042a89949156d960ccb4ab67026edb35fd9f116b78852d44c7d92889685f4562',
    'build/ooz.js': '5aed30da1da505793fd1e3383db4572797bcce8a0e9e71176d1f6a5d60ec0e6c'
  }
}
const KEPT = path.resolve(HERE, '../../.game-data-cache', `${PACKAGE}-${PINNED.version}`)

/** What differs from the pinned package in a folder: '' when it is that package. */
export async function copyProblem (dir) {
  for (const [name, want] of Object.entries(PINNED.sha256)) {
    let bytes
    try { bytes = await fs.readFile(path.join(dir, name)) } catch { return `${name} is missing` }
    const got = createHash('sha256').update(bytes).digest('hex')
    if (got !== want) return `${name} isn't the pinned ${PACKAGE} ${PINNED.version}`
  }
  return ''
}

async function fromFolder (dir) {
  const problem = await copyProblem(dir)
  if (problem) throw new Error(`${dir}: ${problem}`)
  return import(pathToFileURL(path.join(dir, 'index.js')).href)
}

async function find () {
  if (process.env.GAME_DATA_OOZ) return fromFolder(path.resolve(process.env.GAME_DATA_OOZ))
  try { return await import(PACKAGE) } catch (e) {
    if (e?.code !== 'ERR_MODULE_NOT_FOUND') throw e
  }
  try { return await fromFolder(KEPT) } catch (e) {
    throw new Error(`no Oodle decoder: run \`npm ci --prefix scripts/game-data\`, or point GAME_DATA_OOZ at a copy of ${PACKAGE} ${PINNED.version} (${e.message})`)
  }
}

let loading
/**
 * The decoder: `(packed, size) => Uint8Array` of exactly `size` bytes, a view
 * that is only valid until the next call.
 * @returns {Promise<(packed: Uint8Array, size: number) => Uint8Array>}
 */
export function oodle () {
  loading ??= find().then(m => (packed, size) => m.decompressUnsafe(packed, size))
  return loading
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const at = process.argv.indexOf('--keep')
  if (at < 0) throw new Error('usage: node scripts/game-data/oodle.mjs --keep [folder]')
  const to = path.resolve(process.argv[at + 1] ?? KEPT)
  const from = path.join(HERE, 'node_modules', PACKAGE)
  const problem = await copyProblem(from)
  if (problem) throw new Error(`${from}: ${problem}`)
  await fs.cp(from, to, { recursive: true, dereference: true })
  console.log(`${PACKAGE} ${PINNED.version} and its licence kept in ${to}`)
}
