// Run after merging new item, stat, tooltip or passive tree data: node src/assets/bump-data-version.mjs
// Writes public/data/data-version.json with the next version and the files'
// hashes. Installed apps download the data once they see a newer version.
// @ts-check
import { createHash } from 'crypto'
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'

const DATA = path.join(path.dirname(fileURLToPath(import.meta.url)), '../../public/data')
// PoE 1's items and stats, and PoE 2's. This app reads English only: the other three are for
// 1.330.47 and older set to one of them, which take no data update at all without their entry here.
// When they can go: handbook/decisions.md, "Data".
const FOLDERS = ['en', 'ru', 'cmn-Hant', 'ko', 'poe2/en']
const MANIFEST = path.join(DATA, 'data-version.json')
// Item tooltips and the passive tree. Keep the
// list the same as SHARED_FILES in main/src/woke/live-data.ts.
export const SHARED = ['tips/bases.json', 'tips/base-extras.json', 'tips/drops.json', 'tips/gems.json', 'tips/items.json', 'tips/uniques.json', 'tips/unique-extras.json', 'tips/vestigial.json',
  'tips/essences.json', 'tips/corpses.json', 'tips/unique-drop-tiers.json', 'tree/passive-tree.json', 'tree/timeless.json', 'league/viscera.json', 'mod-tiers.json', 'craft-mods.json', 'corrupted-implicits.json', 'league/ninja-icons.json', 'league/vaults.json', 'map-bonuses.json', 'league/patches.json', 'tips/keywords.json']

// PoE 2's own tables and the patch list. Keep the list the same as POE2_FILES there.
export const POE2 = ['poe2/affinities.json', 'poe2/bespoke-pools.json', 'poe2/areas.json', 'poe2/base-drops.json', 'poe2/bosses.json', 'poe2/campaign-route.json', 'poe2/corruption.json', 'poe2/forgemarks.json', 'poe2/emotions.json', 'poe2/corruption-special.json', 'poe2/expedition-mods.json', 'poe2/filter-names.json', 'poe2/gem-levels.json', 'poe2/item-text.json',
  'poe2/maps.json', 'poe2/mod-tiers.json', 'poe2/explicit-pools.json', 'poe2/passive-tree.json', 'poe2/trials.json', 'poe2/uniques.json', 'poe2/waystone-mods.json', 'league/patches.json', 'poe2/day1-prices.json', 'poe2/exchange-groups.json', 'poe2/unique-no-trade.json', 'poe2/quest-items.json', 'poe2/keywords.json', 'poe2/granted-skills.json', 'poe2/item-skills.json']
// Raise when PoE 2's data needs a newer app (POE2_FORMAT there, in the same release).
export const FORMATS = { poe2: 1 }

// Without carriage returns: a Windows checkout can add them, and the files on
// GitHub don't have them.
/** @param {string} text */
export function hashData (text) {
  return createHash('sha256').update(text.replace(/\r\n/g, '\n')).digest('hex')
}

export function currentHashes () {
  /** @type {Record<string, Record<string, string>>} */
  const out = {}
  for (const folder of FOLDERS) {
    const hashes = out[folder] = /** @type {Record<string, string>} */ ({})
    for (const name of ['items', 'stats']) {
      hashes[name] = hashData(fs.readFileSync(path.join(DATA, folder, `${name}.ndjson`), 'utf8'))
    }
  }
  return out
}

export function sharedHashes () {
  /** @type {Record<string, string>} */
  const out = {}
  for (const file of new Set([...SHARED, ...POE2])) out[file] = hashData(fs.readFileSync(path.join(DATA, file), 'utf8'))
  return out
}

if (fileURLToPath(import.meta.url) === path.resolve(process.argv[1])) {
  const old = fs.existsSync(MANIFEST) ? JSON.parse(fs.readFileSync(MANIFEST, 'utf8')) : { version: 0 }
  const next = { format: 1, version: old.version + 1, files: currentHashes(), shared: sharedHashes(), formats: FORMATS }
  fs.writeFileSync(MANIFEST, JSON.stringify(next, null, 2) + '\n')
  console.log(`Item data is now version ${next.version}.`)
}
