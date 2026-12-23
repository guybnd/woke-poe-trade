// The community dat-schema (github.com/poe-tool-dev/dat-schema, MIT), for
// check-layouts.mjs only: a second opinion on our layouts (--compare-schema)
// and a first draft for a table we don't have yet (--add). No build reads it.
const URL = 'https://github.com/poe-tool-dev/dat-schema/releases/download/latest/schema.min.json'
const BIT = { poe1: 1, poe2: 2 }
const TYPE = { foreignrow: 'key', enumrow: 'enum', array: 'any' }

export async function fetchSchema () {
  const res = await fetch(URL, { signal: AbortSignal.timeout(60_000) })
  if (!res.ok) throw new Error(`${URL}: HTTP ${res.status}`)
  return res.json()
}

const columnLine = (c) => `${c.name ?? ''}:${TYPE[c.type] ?? c.type}${c.array ? '[]' : c.interval ? '..' : ''}${c.references?.table ? `>${c.references.table}` : ''}`

/** The schema's columns for a table in our notation, or undefined. */
export function schemaLines (schema, game, name) {
  return schema.tables.find(t => t.name === name && t.validFor & BIT[game])?.columns.map(columnLine)
}
