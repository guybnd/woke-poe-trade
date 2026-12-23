// @ts-check
// Writes the lookup tables of the bundled item and stat data next to it, as
// public/data/<lang>/*.index.bin. Vite does it when it starts, tests before
// they run; `node src/assets/make-index-files.mjs` does it by hand.
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import { buildItemIndexes, buildStatIndexes } from './data/build-indexes.mjs'

const DATA = fileURLToPath(new URL('../../public/data', import.meta.url))
// poe2/en: PoE 2's data (scripts/refresh-poe2-data.mjs).
const FOLDERS = ['en', 'ru', 'cmn-Hant', 'ko', 'poe2/en']

export function makeIndexFiles () {
  for (const folder of FOLDERS) {
    const read = (/** @type {string} */ name) => fs.readFileSync(path.join(DATA, folder, `${name}.ndjson`), 'utf8')
    const items = buildItemIndexes(read('items'))
    const stats = buildStatIndexes(read('stats'))
    for (const [name, index] of Object.entries({
      'items-name': items.names,
      'items-ref': items.refNames,
      'stats-ref': stats.refs,
      'stats-matcher': stats.matchers
    })) {
      fs.writeFileSync(path.join(DATA, folder, `${name}.index.bin`), index)
    }
  }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === path.resolve(process.argv[1])) makeIndexFiles()
