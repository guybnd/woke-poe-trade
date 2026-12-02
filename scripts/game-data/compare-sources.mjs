// Proof that launch-day mode reads the same data as the patch CDN: opens one
// game from its Steam install and from the CDN at the same patch, then checks
//  1. _.index.bin is byte-identical,
//  2. every dat-schema table the game has decodes to identical rows,
//  3. the text files the builds read are identical,
//  4. every bundle those reads touched is byte-identical.
//
//   node scripts/game-data/compare-sources.mjs <poe1|poe2> [--steam <install>]
//
// Exits 1 on any difference. The CDN side downloads only the bundles touched
// (cached in .game-data-cache, like any CDN build).
import { createHash } from 'node:crypto'
import fs from 'node:fs/promises'
import path from 'node:path'
import { ValidFor } from 'pathofexile-dat-schema'
import { openGame, CACHE } from './game-data.mjs'

const args = process.argv.slice(2)
const game = args[0]
if (!['poe1', 'poe2'].includes(game)) throw new Error('usage: node scripts/game-data/compare-sources.mjs <poe1|poe2> [--steam <install>]')
const at = args.indexOf('--steam')
const steamDir = at >= 0 ? args[at + 1] : true

// Text files the data builds read (stat wordings, gem popups, base item files).
const TEXT = {
  poe1: [
    'Metadata/StatDescriptions/stat_descriptions.csd',
    'Metadata/StatDescriptions/gem_stat_descriptions.csd',
    'Metadata/StatDescriptions/skill_stat_descriptions.csd',
    'Metadata/StatDescriptions/active_skill_gem_stat_descriptions.csd',
    'Metadata/StatDescriptions/advanced_mod_stat_descriptions.csd',
    'Metadata/StatDescriptions/skillpopup_stat_filters.txt',
    'Metadata/Items/Item.it',
    'Metadata/Items/Equipment.it',
    'Metadata/Items/Weapons/AbstractWeapon.it',
    'Metadata/Items/Armours/AbstractArmour.it',
    'Metadata/Items/Gems/ActiveSkillGem.it'
  ],
  // PoE 2 keeps its stat wordings under data/.
  poe2: [
    'data/statdescriptions/stat_descriptions.csd',
    'data/statdescriptions/gem_stat_descriptions.csd',
    'data/statdescriptions/skill_stat_descriptions.csd',
    'data/statdescriptions/active_skill_gem_stat_descriptions.csd',
    'data/statdescriptions/advanced_mod_stat_descriptions.csd',
    'Metadata/Items/Item.it',
    'Metadata/Items/Equipment.it',
    'Metadata/Items/Weapons/AbstractWeapon.it',
    'Metadata/Items/Armours/AbstractArmour.it'
  ]
}

const sha = (b) => createHash('sha1').update(b).digest('hex')

// Records the bundles a source reads, to compare their raw bytes afterwards.
function recordBundles (g) {
  const seen = new Set()
  const inner = g.loader.bundleLoader
  const fetchFile = inner.fetchFile.bind(inner)
  inner.fetchFile = (name) => { seen.add(name); return fetchFile(name) }
  return seen
}

if (!steamDir) throw new Error('--steam needs the install folder after it')
const steam = await openGame(game, { steam: steamDir })
if (steam.source !== 'steam') throw new Error('the Steam side did not open the install')
if (steam.version.startsWith('steam-')) throw new Error(`${game}: the install isn't the live patch (${steam.version}); nothing to compare it with on the CDN`)
const cdn = await openGame(game, { version: steam.version, steam: undefined })
if (cdn.source !== 'cdn') throw new Error('unset GAME_DATA_SOURCE for this check')
const seen = recordBundles(steam)
recordBundles(cdn)

let diffs = 0
const out = { game, version: steam.version, index: {}, tables: { same: 0, bothFail: 0, rows: 0, differ: [] }, text: { same: 0, missing: [], differ: [] }, bundles: { same: 0, bytes: 0, differ: [] } }

// 1. The index: every file's place in every bundle.
const indexSteam = await fs.readFile(path.join(steam.steamDir ?? '', 'Bundles2', '_.index.bin')).catch(() => null)
const indexCdn = await fs.readFile(path.join(CACHE, game, steam.version, '_.index.bin')).catch(() => null)
out.index = { steam: indexSteam && sha(indexSteam), cdn: indexCdn && sha(indexCdn) }
if (!indexSteam || !indexCdn || out.index.steam !== out.index.cdn) { diffs++; console.log('index differs', out.index) }

// 2. Every table the schema knows for this game, decoded through the schema.
const schema = JSON.parse(await fs.readFile(path.join(CACHE, 'schema.min.json'), 'utf8'))
const validFor = game === 'poe2' ? ValidFor.PoE2 : ValidFor.PoE1
const names = [...new Set(schema.tables.filter(t => t.validFor & validFor).map(t => t.name))].sort()
const rowsHash = async (g, name) => {
  try { const rows = await g.table(name); return { hash: sha(JSON.stringify(rows, (k, v) => typeof v === 'bigint' ? `${v}n` : v)), rows: rows.length } } catch (e) { return { error: e.message.replace(/^poe\d: /, '') } }
}
for (const name of names) {
  const [a, b] = [await rowsHash(steam, name), await rowsHash(cdn, name)]
  if (a.error || b.error) {
    if (a.error === b.error) { out.tables.bothFail++; continue }
    diffs++; out.tables.differ.push({ name, steam: a, cdn: b }); continue
  }
  if (a.hash !== b.hash) { diffs++; out.tables.differ.push({ name, steam: a, cdn: b }); continue }
  out.tables.same++
  out.tables.rows += a.rows
}

// 3. Text files.
for (const file of TEXT[game]) {
  const [a, b] = [await steam.loader.tryGetFileContents(file), await cdn.loader.tryGetFileContents(file)]
  // A file the list names must exist: a check that reads nothing proves nothing.
  if (!a && !b) { diffs++; out.text.missing.push(file); continue }
  if (!a || !b || Buffer.compare(Buffer.from(a), Buffer.from(b)) !== 0) { diffs++; out.text.differ.push(file); continue }
  out.text.same++
}

// 4. The raw bundles behind all of the above.
for (const name of [...seen].filter(n => n !== '_.index.bin').sort()) {
  const a = Buffer.from(await steam.loader.bundleLoader.fetchFile(name))
  const b = Buffer.from(await cdn.loader.bundleLoader.fetchFile(name))
  if (Buffer.compare(a, b) !== 0) { diffs++; out.bundles.differ.push(name); continue }
  out.bundles.same++
  out.bundles.bytes += a.length
}

console.log(JSON.stringify(out, null, 1))
console.log(`${game} ${steam.version}: ${diffs ? `${diffs} DIFFERENCES` : 'Steam install and CDN identical'}. Tables ${out.tables.same} same (${out.tables.rows} rows), ${out.tables.bothFail} unreadable on both; text files ${out.text.same} same; bundles ${out.bundles.same} same (${(out.bundles.bytes / 1e6).toFixed(0)} MB).`)
process.exitCode = diffs ? 1 : 0
