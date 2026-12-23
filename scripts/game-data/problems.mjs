// What our layouts get wrong about a patch, table by table.
import { fits, openTable } from './dat.mjs'
import { tableLayout, TABLE_DIR } from './layouts.mjs'
import { suspectColumns } from './sanity.mjs'

/** A game's tables out of its files, each opened once. */
export function tableReader (files, game) {
  const seen = new Map()
  return (name) => {
    if (!seen.has(name)) seen.set(name, files.tryRead(`${TABLE_DIR[game]}/${name}.datc64`).then(bytes => bytes && openTable(bytes)))
    return seen.get(name)
  }
}

/** What is wrong with a table's values by our layout, in words; undefined when they look right. */
export async function tableProblem (read, layouts, table, layout) {
  // Only the tables its keys point at.
  const counts = new Map()
  for (const { type, to } of layout.columns) if (type === 'key' && to in layouts.tables && !counts.has(to)) counts.set(to, (await read(to))?.count)
  const suspects = suspectColumns(table, layout, { count: table.count, enums: layouts.enums, rowsIn: (name) => counts.get(name) })
  if (suspects.length) return suspects.map(s => `${s.column.name} doesn't hold ${s.column.type}${s.column.list ? 's' : ''} in ${Math.ceil(s.share * 100)}% of rows (row ${s.row})`).join(', ')
}

/** What sanity.mjs needs to know about the tables around one: how long the ones we read are. */
export async function contextFor (read, layouts, table) {
  const counts = new Map()
  for (const name of Object.keys(layouts.tables)) counts.set(name, (await read(name))?.count)
  return { count: table.count, enums: layouts.enums, rowsIn: (name) => counts.get(name) }
}

/**
 * @returns {Promise<{ table: string, kind: 'gone' | 'width' | 'values', text: string }[]>}
 *   gone: the game has no such table, or an empty one. width: its rows grew or shrank.
 *   values: the width is right, but a column's values can't be what it says.
 */
export async function layoutProblems (files, game, layouts) {
  const read = tableReader(files, game)
  const found = []
  for (const name of Object.keys(layouts.tables)) {
    const table = await read(name)
    if (!table) { found.push({ table: name, kind: 'gone', text: `${name}: gone from the game` }); continue }
    if (!table.count) { found.push({ table: name, kind: 'gone', text: `${name}: no rows left` }); continue }
    const layout = tableLayout(layouts, game, name)
    if (!fits(table, layout)) {
      found.push({ table: name, kind: 'width', text: `${name}: rows are ${table.width} bytes, ours ${layout.width}` })
      continue
    }
    const wrong = await tableProblem(read, layouts, table, layout)
    if (wrong) found.push({ table: name, kind: 'values', text: `${name}: ${wrong}` })
  }
  return found
}
