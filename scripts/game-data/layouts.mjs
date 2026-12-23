// Our column layouts (layouts/poe1.json, layouts/poe2.json): the tables the
// build scripts read, every column of each. dat.mjs explains the notation.
import fs from 'node:fs/promises'
import path from 'node:path'
import { createHash } from 'node:crypto'
import { fileURLToPath } from 'node:url'
import { layoutOf } from './dat.mjs'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const fileOf = (game) => path.join(HERE, 'layouts', `${game}.json`)

/** Folder of a game's English tables; another language's copies sit in a folder inside it. */
export const TABLE_DIR = { poe1: 'Data', poe2: 'Data/Balance' }

/** The file: { patch: the last patch every table read clean on, tables: { name: column lines }, enums: { name: [first, last] } }. */
export async function loadLayouts (game) {
  return JSON.parse(await fs.readFile(fileOf(game), 'utf8'))
}

/** Written one column a line, so a patch's change shows as the columns it added. */
export async function saveLayouts (game, { patch, tables, enums }) {
  const sorted = (o) => Object.entries(o).sort(([a], [b]) => a < b ? -1 : 1)
  const text = JSON.stringify({ patch, enums: {}, tables: Object.fromEntries(sorted(tables)) }, null, 1)
    .replace('"enums": {}', `"enums": {\n${sorted(enums).map(([k, v]) => `  ${JSON.stringify(k)}: ${JSON.stringify(v)}`).join(',\n')}\n }`)
  await fs.writeFile(fileOf(game), text + '\n')
}

// Raise when sanity.mjs judges differently: verdicts noted before are asked again.
const RULES = 1

/** Changes with the columns and lists, not with the patch: names a verdict on "do these layouts read that patch". */
export function layoutsHash ({ tables, enums }) {
  return createHash('sha1').update(JSON.stringify([RULES, tables, enums])).digest('hex').slice(0, 12)
}

/** A table's parsed layout, or an error that says how to get one. */
export function tableLayout (layouts, game, name) {
  const lines = layouts.tables[name]
  if (!lines) throw new Error(`${game}: no layout for table ${name}. Add one: node scripts/game-data/check-layouts.mjs ${game} --add ${name}`)
  return layoutOf(lines)
}
