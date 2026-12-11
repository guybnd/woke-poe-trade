// Reads Path of Exile's own data tables and files, for the data build scripts.
// SnosMe's pathofexile-dat (MIT) unpacks the game's bundles; the community
// dat-schema (poe-tool-dev) names the columns. No game install needed: the
// bundles come from GGG's patch servers, only the ones a table lives in.
// Launch-day mode reads a local Steam install instead (see source.mjs), set
// per call or for every build script at once with GAME_DATA_SOURCE=steam.
//
//   const game = await openGame('poe1')                      // latest patch
//   const game = await openGame('poe2', { steam: true })     // the Steam install
//   const game = await openGame('poe2', { steam: 'F:/.../Path of Exile 2' })
//   const mods = await game.table('Mods', ['Id', 'Level'])   // rows with _index
//   const text = await game.text('Metadata/StatDescriptions/stat_descriptions.csd')
//
// Bundles are cached in <repo>/.game-data-cache/<game>/<version>, so a second
// run downloads nothing. A table or column the schema doesn't know throws:
// a patch moved the data and the build must not ship a guess.
import fs from 'node:fs/promises'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
// Installed with `npm ci` in scripts/game-data (not part of the app's own packages).
import { FileLoader, toCdnUrl } from 'pathofexile-dat/bundles.js'
import { readDatFile, readColumn, getHeaderLength } from 'pathofexile-dat/dat.js'
import { SCHEMA_URL, SCHEMA_VERSION, ValidFor } from 'pathofexile-dat-schema'
import { patchVersion, steamSource, versionGame, wantsSteam } from './source.mjs'

const REPO = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..')
export const CACHE = path.join(REPO, '.game-data-cache')

// English tables: PoE 2 keeps its data under Data/Balance.
const DATA_DIR = { poe1: 'Data', poe2: 'Data/Balance' }

async function fetchText (url) {
  const res = await fetch(url, { signal: AbortSignal.timeout(60_000) })
  if (!res.ok) throw new Error(`${url}: HTTP ${res.status}`)
  return (await res.text()).trim()
}

function cdnLoader (dir, version) {
  return {
    async fetchFile (name) {
      const file = path.join(dir, name.replace(/\//g, '@'))
      try { return new Uint8Array(await fs.readFile(file)) } catch {}
      const res = await fetch(toCdnUrl(version, name), { signal: AbortSignal.timeout(300_000) })
      if (!res.ok) throw new Error(`patch server: ${name}: HTTP ${res.status}`)
      const bin = new Uint8Array(await res.arrayBuffer())
      // Written aside, then renamed: a run stopped mid-write leaves no half bundle in the cache.
      await fs.writeFile(`${file}.part`, bin)
      await fs.rename(`${file}.part`, file)
      return bin
    }
  }
}

function steamLoader (gameDir) {
  return { fetchFile: async (name) => new Uint8Array(await fs.readFile(path.join(gameDir, 'Bundles2', name))) }
}

// A bundle is read once per run, whatever asks for it.
function memo (loader) {
  const seen = new Map()
  return { fetchFile: (name) => { if (!seen.has(name)) seen.set(name, loader.fetchFile(name)); return seen.get(name) } }
}

async function loadSchema () {
  const file = path.join(CACHE, 'schema.min.json')
  let text
  let stale
  try {
    const stat = await fs.stat(file)
    // A day old at most: the schema follows each patch.
    if (Date.now() - stat.mtimeMs < 86_400_000) text = await fs.readFile(file, 'utf8')
    else stale = await fs.readFile(file, 'utf8')
  } catch {}
  if (!text) {
    try {
      text = await fetchText(SCHEMA_URL)
      await fs.mkdir(CACHE, { recursive: true })
      await fs.writeFile(file, text)
    } catch (e) {
      // Offline: an older copy still reads the tables (the row-width check below catches a mismatch).
      if (!stale) throw e
      console.warn(`dat-schema: ${e.message}; using the cached copy`)
      text = stale
    }
  }
  const schema = JSON.parse(text)
  if (schema.version !== SCHEMA_VERSION) throw new Error('dat-schema has a format this pathofexile-dat doesn\'t read: update it in scripts/game-data')
  return schema
}

function integer (type) {
  return type === 'u16' ? { unsigned: true, size: 2 }
    : type === 'u32' ? { unsigned: true, size: 4 }
      : type === 'i16' ? { unsigned: false, size: 2 }
        : type === 'i32' ? { unsigned: false, size: 4 }
          : type === 'enumrow' ? { unsigned: false, size: 4 }
            : undefined
}

/**
 * Tables a patch grew before the dat-schema caught up: [schema bytes, game bytes, the column
 * the new bytes sit before (null: the end of the row), or { column: bytes } where they sit in more than one place]. Each entry was located by hand
 * (scratch gap test: read the patch's rows with the gap at every column and compare each
 * column's values with the patch before). Only this exact pair is let through, so a later
 * patch or a schema update falls back to the strict check. Drop entries once the schema has them.
 */
// The end of the row, in a GROWN gaps object.
const END = Symbol('end')
export const GROWN = {
  poe1: {},
  poe2: {
    // PoE 2 1.0.0.1 (11 Dec 2026)
    BaseItemTypes: [360, 365, null],
    ActiveSkills: [338, 348, null],
    EssenceMods: [104, 105, null],
    CurrencyItems: [209, 225, null],
    GemEffects: [142, 146, null],
    GrantedEffects: [297, 298, 'AddedActiveSkillTypes'],
    GrantedEffectStatSets: [101, 125, { BaseEffectiveness: 20, [END]: 4 }],
    // Shrank: the two unnamed columns (a bool and an i32) before AdditionalFlags are gone.
    GrantedEffectStatSetsPerLevel: [185, 180, { AdditionalFlags: -5 }],
    GrantedEffectsPerLevel: [116, 120, null]
  }
}

function headersOf (spec, datFile, game) {
  // gaps: { column: bytes } before each named column
  const build = (gaps = {}) => {
    const headers = []
    let offset = 0
    for (const column of spec.columns) {
      if (column.name && gaps[column.name]) offset += gaps[column.name]
      const header = {
        name: column.name || '',
        offset,
        type: {
          array: column.array,
          interval: column.interval,
          integer: integer(column.type),
          decimal: column.type === 'f32' ? { size: 4 } : undefined,
          string: column.type === 'string' ? {} : undefined,
          boolean: column.type === 'bool' ? {} : undefined,
          key: (column.type === 'row' || column.type === 'foreignrow') ? { foreign: column.type === 'foreignrow' } : undefined
        }
      }
      headers.push(header)
      offset += getHeaderLength(header, datFile)
    }
    return { headers, offset }
  }
  const { headers, offset } = build()
  // The schema's columns must fill the row exactly: when a patch adds or
  // widens a column before the schema knows, every later column would read garbage.
  if (offset === datFile.rowLength) return headers
  const grown = GROWN[game]?.[spec.name]
  if (grown && grown[0] === offset && grown[1] === datFile.rowLength) {
    const gaps = grown[2] == null ? {} : typeof grown[2] === 'string' ? { [grown[2]]: grown[1] - grown[0] } : grown[2]
    const placed = Object.values(gaps).reduce((a, b) => a + b, 0) + (gaps[END] ?? 0)
    console.warn(`${spec.name}: the game's rows grew from ${offset} to ${datFile.rowLength} bytes; reading around them`)
    for (const c of Object.keys(gaps)) if (!spec.columns.some(col => col.name === c)) throw new Error(`${spec.name}: no column ${c} to put the new bytes before`)
    if (grown[2] != null && typeof grown[2] !== 'string' && placed !== grown[1] - grown[0]) throw new Error(`${spec.name}: GROWN's gaps don't add up to ${grown[1] - grown[0]} bytes`)
    return build(gaps).headers
  }
  throw new Error(`dat-schema doesn't match ${spec.name}: its columns take ${offset} bytes, the game's rows ${datFile.rowLength}. Wait for a schema update.`)
}

/**
 * @param {'poe1' | 'poe2'} game
 * @param {{ steam?: string | true, version?: string }} [opts] steam: read a
 *   local install instead of the patch servers (true: find it); without it,
 *   GAME_DATA_SOURCE=steam does the same. version: a patch number to pin.
 */
export async function openGame (game, opts = {}) {
  if (!DATA_DIR[game]) throw new Error(`unknown game ${game}`)
  let version = opts.version
  let base
  let source = 'cdn'
  let steamDir
  const steam = wantsSteam(opts)
  const cacheDir = (v) => path.join(CACHE, game, v)
  if (steam) {
    const s = await steamSource(game, { dir: steam.dir, cacheDir, cdnUrl: toCdnUrl, version })
    base = steamLoader(s.dir)
    version = s.version
    source = 'steam'
    steamDir = s.dir
    console.warn(`${game}: reading the Steam install ${s.dir} (patch ${version})`)
  } else {
    // GAME_DATA_PATCH=live reads GGG's patch server first: on patch day it runs ahead of the published number.
    version ??= process.env.GAME_DATA_VERSION || await patchVersion(game, { prefer: process.env.GAME_DATA_PATCH === 'live' ? 'live' : 'published' })
    if (versionGame(version) !== game) throw new Error(`${game}: patch ${version} is the other game's`)
    const dir = cacheDir(version)
    await fs.mkdir(dir, { recursive: true })
    base = cdnLoader(dir, version)
  }
  const loader = await FileLoader.create(memo(base))
  const schema = await loadSchema()
  const validFor = game === 'poe2' ? ValidFor.PoE2 : ValidFor.PoE1

  // A PoE 1 install handed to a PoE 2 build (or back) has no tables where this game keeps them.
  if (steam && !(await loader.tryGetFileContents(`${DATA_DIR[game]}/Stats.datc64`))) throw new Error(`${game}: ${steamDir} has no ${DATA_DIR[game]}/Stats.datc64: is it the other game's install?`)

  return {
    game,
    version,
    /** 'cdn' or 'steam'. */
    source,
    /** The Steam install folder, when source is 'steam'. */
    steamDir,
    /** The underlying bundle reader (its index lists every bundle and file). */
    loader,
    /** Raw bytes of a game file, such as "data/statdescriptions/stat_descriptions.csd". */
    file: (p) => loader.getFileContents(p),
    /** A text file (UTF-16 or UTF-8, with or without a byte order mark), with \n line ends. */
    async text (p) {
      const b = Buffer.from(await loader.getFileContents(p))
      const t = b[0] === 0xff && b[1] === 0xfe ? b.toString('utf16le', 2) : b.toString('utf8').replace(/^﻿/, '')
      return t.replace(/\r\n/g, '\n')
    },
    /**
     * A table's rows, each with `_index` (what other tables' keys point at)
     * and the named columns: all of them, or only `columns`. `lang`: a
     * language folder (Russian, Korean, Traditional Chinese...), English if none.
     */
    async table (name, columns, { lang } = {}) {
      const specs = schema.tables.filter(t => t.name === name)
      const spec = specs.find(t => t.validFor & validFor)
      if (!spec) throw new Error(`${game}: no table ${name} in the dat-schema`)
      // Another language's copy of a table sits in its own folder (Data/Russian/...).
      const datFile = readDatFile('.datc64', await loader.getFileContents(`${DATA_DIR[game]}/${lang ? lang + '/' : ''}${name}.datc64`))
      const headers = headersOf(spec, datFile, game).filter(h => h.name && (!columns || columns.includes(h.name)))
      for (const c of columns ?? []) if (!headers.some(h => h.name === c)) throw new Error(`${game}: ${name} has no column ${c}`)
      const data = headers.map(h => [h.name, readColumn(h, datFile)])
      return Array.from({ length: datFile.rowCount }, (_, i) => Object.fromEntries([['_index', i], ...data.map(([n, col]) => [n, col[i]])]))
    }
  }
}
