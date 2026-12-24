// Reads Path of Exile's own data tables and files, for the data build scripts.
// No game install needed: the bundles come from GGG's patch servers, only the
// ones a table lives in. Launch-day mode reads a local Steam install instead
// (see source.mjs), set per call or for every build script at once with
// GAME_DATA_SOURCE=steam.
//
//   const game = await openGame('poe1')                      // latest patch
//   const game = await openGame('poe2', { steam: true })     // the Steam install
//   const game = await openGame('poe2', { steam: 'F:/.../Path of Exile 2' })
//   const mods = await game.table('Mods', ['Id', 'Level'])   // rows with _index
//   const text = await game.text('Metadata/StatDescriptions/stat_descriptions.csd')
//
// Our own code reads the bundles (bundle.mjs) and tables (dat.mjs), and our own
// files name the columns (layouts/). Only the unpacker is a package (oodle.mjs).
//
// Bundles are cached in <repo>/.game-data-cache/<game>/<version>, so a second
// run downloads nothing. A table or column the layouts don't know, or rows of
// another width, throws: a patch moved the data and the build must not ship a
// guess. check-layouts.mjs then says what changed.
import fs from 'node:fs/promises'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { INDEX, openFiles } from './bundle.mjs'
import { fits, openTable, readValue } from './dat.mjs'
import { layoutsHash, loadLayouts, tableLayout, TABLE_DIR } from './layouts.mjs'
import { layoutProblems, tableProblem, tableReader } from './problems.mjs'
import { oodle } from './oodle.mjs'
import { cdnUrl, choosePatch, livePatch, steamSource, versionGame, wantsSteam } from './source.mjs'

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..')
export const CACHE = path.join(REPO, '.game-data-cache')
export const cacheDir = (game, version) => path.join(CACHE, game, version)

const TRIES = 4

/** The CDN closes a connection now and then, halfway through a bundle too: ask again, a little later each time. */
async function download (url, what) {
  for (let attempt = 1; ; attempt++) {
    try {
      const res = await fetch(url, { signal: AbortSignal.timeout(300_000) })
      if (res.ok) return new Uint8Array(await res.arrayBuffer())
      // An answer about the file itself (404: not in this patch) stays the same.
      const isFinal = res.status < 500 && res.status !== 429
      throw Object.assign(new Error(`${what}: HTTP ${res.status}`), { isFinal })
    } catch (e) {
      // Five minutes without an end is not worth three more: CI stops a job at 15.
      if (e.isFinal || e.name === 'TimeoutError' || attempt === TRIES) throw e
      console.warn(`${what}: ${e.cause?.message ?? e.message}, trying again`)
      await new Promise(resolve => setTimeout(resolve, attempt * 2000))
    }
  }
}

/** Fetches a patch's bundles from the CDN, each once: kept in `dir`. */
function cdnBundles (version, dir) {
  return async (name) => {
    const file = path.join(dir, name.replaceAll('/', '@'))
    try { return new Uint8Array(await fs.readFile(file)) } catch {}
    const bytes = await download(cdnUrl(version, name), `patch ${version}: ${name}`)
    await fs.mkdir(dir, { recursive: true })
    // Written aside, then renamed: a run stopped mid-write leaves no half bundle in the cache.
    const part = `${file}.${process.pid}.part`
    await fs.writeFile(part, bytes)
    await fs.rename(part, file)
    return bytes
  }
}

/** Reads bundles from a folder on disk: an install's Bundles2. */
const diskBundles = (dir) => async (name) => new Uint8Array(await fs.readFile(path.join(dir, name)))

/** Reads the bundles a CDN build left in its cache folder, and downloads nothing. */
const cachedBundles = (dir) => async (name) => new Uint8Array(await fs.readFile(path.join(dir, name.replaceAll('/', '@'))))

async function open (bundles) {
  // A bundle is read once per run, whatever asks for it.
  const seen = new Map()
  const once = (name) => {
    if (!seen.has(name)) seen.set(name, bundles(name))
    return seen.get(name)
  }
  return openFiles(once, await oodle())
}

/** The game's files of a patch: from the CDN, through the cache. */
export const openPatch = (game, version) => open(cdnBundles(version, cacheDir(game, version)))
/** The game's files in an install's folder. */
export const openInstall = (dir) => open(diskBundles(path.join(dir, 'Bundles2')))
/** The game's files as far as a cache folder has them. */
export const openCached = (dir) => open(cachedBundles(dir))

async function canHave (game, version, layouts) {
  try { if ((await fetch(cdnUrl(version, INDEX), { method: 'HEAD', signal: AbortSignal.timeout(30_000) })).ok) return true } catch {}
  // Gone from the CDN: the cache will do if it holds every table we read, not just what one build fetched.
  try {
    const read = tableReader(await openCached(cacheDir(game, version)), game)
    for (const name of Object.keys(layouts.tables)) if (!await read(name)) return false
    return true
  } catch { return false }
}

/** What our layouts can't read in a patch, asked of the game's files once and noted in the cache. */
async function patchProblems (game, version, layouts) {
  const note = path.join(cacheDir(game, version), `layouts-${layoutsHash(layouts)}.json`)
  try { return JSON.parse(await fs.readFile(note, 'utf8')) } catch {}
  const problems = (await layoutProblems(await openPatch(game, version), game, layouts)).map(p => p.text)
  await fs.writeFile(note, JSON.stringify(problems))
  return problems
}

/**
 * The patch a CDN build reads, and what is wrong with the live one.
 * GAME_DATA_VERSION names one; GAME_DATA_PATCH=live never steps back.
 */
export async function buildPatch (game, layouts) {
  if (process.env.GAME_DATA_VERSION) return { version: process.env.GAME_DATA_VERSION, problems: [] }
  layouts ??= await loadLayouts(game)
  return choosePatch({
    live: () => livePatch(game),
    lastGood: layouts.patch,
    readable: (version) => patchProblems(game, version, layouts),
    have: (version) => canHave(game, version, layouts),
    stayLive: process.env.GAME_DATA_PATCH === 'live'
  })
}

/**
 * @param {'poe1' | 'poe2'} game
 * @param {{ steam?: string | true, version?: string }} [opts] steam: read a
 *   local install instead of the patch servers (true: find it); without it,
 *   GAME_DATA_SOURCE=steam does the same. version: a patch number to pin.
 */
export async function openGame (game, opts = {}) {
  if (!TABLE_DIR[game]) throw new Error(`unknown game ${game}`)
  const layouts = await loadLayouts(game)
  const steam = wantsSteam(opts)
  let { version } = opts
  let steamDir
  let files
  if (steam) {
    const install = await steamSource(game, { dir: steam.dir, cacheDir: (v) => cacheDir(game, v), version, lastGood: layouts.patch })
    ;({ version, dir: steamDir } = install)
    console.warn(`${game}: reading the Steam install ${steamDir} (patch ${version})`)
    files = await openInstall(steamDir)
    // A PoE 1 install handed to a PoE 2 build (or back) has no tables where this game keeps them.
    if (!files.index.find(`${TABLE_DIR[game]}/Stats.datc64`)) throw new Error(`${game}: ${steamDir} has no ${TABLE_DIR[game]}/Stats.datc64: is it the other game's install?`)
  } else {
    if (!version) {
      const pick = await buildPatch(game, layouts)
      if (pick.note) console.warn(`${game}: ${pick.note}`)
      version = pick.version
    }
    if (versionGame(version) !== game) throw new Error(`${game}: patch ${version} is the other game's`)
    files = await openPatch(game, version)
  }

  const tableIn = tableReader(files, game)
  return {
    game,
    version,
    /** 'cdn' or 'steam'. */
    source: steam ? 'steam' : 'cdn',
    /** The Steam install folder, when source is 'steam'. */
    steamDir,
    /** The bundle reader behind it: index (find, list), read, tryRead, fetchBundle. */
    files,
    /** Raw bytes of a game file, such as "data/statdescriptions/stat_descriptions.csd". */
    file: (p) => files.read(p),
    /** A text file (UTF-16 or UTF-8, with or without a byte order mark), with \n line ends. */
    async text (p) {
      const b = Buffer.from(await files.read(p))
      const t = b[0] === 0xff && b[1] === 0xfe ? b.toString('utf16le', 2) : b.toString('utf8').replace(/^\uFEFF/, '')
      return t.replace(/\r\n/g, '\n')
    },
    /**
     * A table's rows, each with `_index` (what other tables' keys point at)
     * and the named columns: all of them, or only `columns` (`_5` asks for the
     * sixth column while the layout has no name for it). `lang`: a
     * language folder (Russian, Korean, Traditional Chinese...), English if none.
     * @param {string} name
     * @param {string[]} [columns]
     * @param {{ lang?: string }} [opts]
     * @returns {Promise<Array<Record<string, any> & { _index: number }>>}
     */
    async table (name, columns, { lang } = {}) {
      const layout = tableLayout(layouts, game, name)
      const wanted = layout.columns.filter(c => columns ? columns.includes(c.name) : c.named)
      for (const c of columns ?? []) if (!wanted.some(w => w.name === c)) throw new Error(`${game}: ${name} has no column ${c}`)
      const advice = `the patch changed the table. Run node scripts/game-data/check-layouts.mjs ${game}${steam ? ' --steam' : ''}`
      // Another language's copy of a table sits in its own folder (Data/Russian/...).
      const table = openTable(await files.read(`${TABLE_DIR[game]}/${lang ? lang + '/' : ''}${name}.datc64`))
      if (!fits(table, layout)) throw new Error(`${game} ${version}: ${name}'s rows are ${table.width} bytes, our layout's columns ${layout.width}: ${advice}`)
      // Columns that swapped places keep the row's width: their values give them away.
      const wrong = await tableProblem(tableIn, layouts, table, layout)
      if (wrong) throw new Error(`${game} ${version}: ${name}: ${wrong}: ${advice}`)
      return Array.from({ length: table.count }, (_, row) => {
        const out = { _index: row }
        for (const c of wanted) out[c.name] = readValue(table, c, row)
        return out
      })
    }
  }
}
