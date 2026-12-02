// Writes our own extraction of the game's mod data as RePoE-shaped JSON files
// (mods.json, base_items.json, stat_translations.json, gems.json,
// item_classes.json) into a folder, for the data builds that read RePoE's
// files from a folder:
//
//   node scripts/game-data/dump.mjs <folder> [--steam <PoE 1 install>]
//   npm run mod-tiers -- <folder>                 (renderer/)
//   node scripts/gen-affix-tiers.mjs <folder>/mods.json <folder>/base_items.json <folder>/stat_translations.json
//
// PoE 1 only for now.
import fs from 'node:fs/promises'
import path from 'node:path'
import { openGame } from './game-data.mjs'
import { gameSources } from './game-sources.mjs'

const args = process.argv.slice(2)
const steamAt = args.indexOf('--steam')
const out = args.find((a, i) => !a.startsWith("--") && (steamAt < 0 || i !== steamAt + 1))
if (!out) throw new Error('usage: node scripts/game-data/dump.mjs <folder> [--steam <install>]')
const steam = steamAt >= 0 ? args[steamAt + 1] : undefined
const game = await openGame('poe1', steam ? { steam } : {})
const raw = await gameSources(game)
await fs.mkdir(out, { recursive: true })
for (const [name, data] of Object.entries(raw)) await fs.writeFile(path.join(out, `${name}.json`), JSON.stringify(data))
await fs.writeFile(path.join(out, 'version.txt'), game.version)
console.log(`PoE 1 ${game.version}: ${Object.keys(raw.mods).length} mods, ${raw.stat_translations.length} wordings -> ${out}`)
