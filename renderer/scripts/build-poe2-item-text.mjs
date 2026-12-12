// Builds public/data/poe2/item-text.json (Ctrl+Space's gem and stackable
// text: gem tags, attribute, tier, level and description; what a currency,
// omen, rune or tablet does and how it's used; a rune, soul core or abyssal
// eye's lines per slot; the skill a trap grants; a flask or charm's recovery,
// duration, charges and buff) from the game's own tables
// (scripts/game-data/poe2-item-text.mjs).
//
// What the tables don't hold (a tablet's stat lines, an essence's outcomes)
// is kept from the file this replaces, which the wiki
// build first wrote (build-poe2-wiki-data.mjs --item-text): run that on a
// release day to bring those in for new items, then this.
//
//   node scripts/build-poe2-item-text.mjs
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/item-text.json')
// The app's own PoE 2 item list: new rows only for items it knows.
const ITEMS = join(RENDERER, 'public/data/poe2/en/items.ndjson')

function writeKeyed (head, key, entries) {
  const lines = Object.entries(entries).map(([k, v]) => `    ${JSON.stringify(k)}: ${JSON.stringify(v)}`)
  const top = Object.entries(head).map(([k, v]) => `  ${JSON.stringify(k)}: ${JSON.stringify(v)},`).join('\n')
  return `${top}\n  ${JSON.stringify(key)}: {\n${lines.join(',\n')}\n  }`
}

async function main () {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { poe2ItemText, mergeItemText } = await import('../../scripts/game-data/poe2-item-text.mjs')
  const game = await openGame('poe2')
  const old = existsSync(OUT) ? JSON.parse(readFileSync(OUT, 'utf8')) : null
  const known = new Set(readFileSync(ITEMS, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l).name))
  const read = await poe2ItemText(game)
  const { gems, stackables, flasks, kept, reworded } = mergeItemText(read, old, known)
  if (Object.keys(flasks ?? {}).length < 20) throw new Error('fewer than 20 flasks and charms read: has the game data changed?')
  const n = Object.keys(gems).length
  if (n < 300) throw new Error(`only ${n} gems read: has the game data changed?`)
  const head = {
    source: `the game's tables (${game.version}); stat and outcome lines the tables lack kept from poe2wiki.net (https://www.poe2wiki.net), CC BY-NC-SA 3.0`,
    built: new Date().toISOString().slice(0, 10)
  }
  writeFileSync(OUT, `{\n${writeKeyed(head, 'gems', gems)},\n${writeKeyed({}, 'stackables', stackables).replace(/^\n/, '')},\n${writeKeyed({}, 'flasks', flasks).replace(/^\n/, '')}\n}\n`)
  console.log(`${n} gems, ${Object.keys(stackables).length} stackables, ${Object.keys(flasks).length} flasks and charms -> ${OUT}`)
  if (read.unworded.length) console.log(`rune stats with no wording in stat_descriptions, lines left out (${read.unworded.length}): ${read.unworded.join('; ')}`)
  if (reworded.length) console.log(`reworded by the game, lines after the old text lost (run the wiki build with --item-text, then this) (${reworded.length}): ${reworded.join('; ')}`)
  if (kept.length) console.log(`not under that name in the game's tables, kept as they were (${kept.length}): ${kept.join('; ')}`)
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  main().catch(e => { console.error(e); process.exit(1) })
}
