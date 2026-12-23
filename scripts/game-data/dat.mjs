// The game's data tables (.datc64), both games, and our column layouts for them.
//
// A table file: u32 row count, the rows (all the same width), eight 0xBB bytes,
// then the variable part: strings and lists. Rows point into it with offsets
// counted from the first 0xBB. Nothing in the file says what the columns are,
// so layouts/<game>.json does, one line per table:
//
//   "Mods": ["Id:string", ":u16", "Level:i32", "Tags:key[]>Tags", ...]
//
// A column is `Name:type`, in row order, none left out: the widths must add up
// to the game's row width. An empty name is a column nobody has worked out;
// builds may ask for it as `_<its place>` (`_1` above). Types and their widths:
//
//   bool 1   i16 u16 2   i32 u32 f32 4
//   enum 4   a number standing for a value of a fixed list
//   string 8 offset of UTF-16 text
//   row 8    a row of this same table
//   key 16   a row of another table
//   T[] 16   count and offset of a list of T; `any[]` when T isn't known
//   T.. 2xT  two values, from and to
//
// `>Table` says which table (or list, see `enums`) a key, row or enum points at.
// It changes nothing about reading: check-layouts.mjs uses it to tell a good
// layout from a slipped one.

const WIDTH = { bool: 1, i16: 2, u16: 2, i32: 4, u32: 4, f32: 4, enum: 4, string: 8, row: 8, key: 16, any: 0 }
const LIST = 16
// The game fills an empty key with 0xFE bytes.
const NONE = 0xfefefefe
const FENCE = Buffer.alloc(8, 0xbb)

/** One layout line, read: { name, type, list, range, to, width }. */
export function parseColumn (line, place) {
  const m = /^(\w*):([a-z]+\d*)(\[\]|\.\.)?(?:>(\w+))?$/.exec(line)
  if (!m || !(m[2] in WIDTH) || (m[2] === 'any' && m[3] !== '[]')) throw new Error(`layout: can't read column "${line}"`)
  const [, name, type, many, to] = m
  const list = many === '[]'
  const range = many === '..'
  return { name: name || `_${place}`, named: name !== '', type, list, range, to, width: list ? LIST : WIDTH[type] * (range ? 2 : 1) }
}

/** A table's columns with their place in the row, and the row width they add up to. */
export function layoutOf (lines) {
  let width = 0
  const columns = lines.map((line, i) => {
    const column = { ...parseColumn(line, i), offset: width }
    width += column.width
    return column
  })
  return { columns, width }
}

/** Splits a table file into its rows and its variable part. */
export function openTable (bytes) {
  const buf = Buffer.from(bytes.buffer, bytes.byteOffset, bytes.byteLength)
  const count = buf.readUInt32LE(0)
  // Row bytes can hold 0xBB runs too: the fence is the first one that leaves whole rows.
  let fence = buf.indexOf(FENCE, 4)
  while (fence >= 0 && count && (fence === 4 || (fence - 4) % count)) fence = buf.indexOf(FENCE, fence + 1)
  if (fence < 0) throw new Error('not a table file: no end of rows')
  return { count, width: count ? (fence - 4) / count : 0, rows: buf.subarray(4, fence), rest: buf.subarray(fence) }
}

/** Text at an offset of the variable part: UTF-16 up to a zero on a character boundary. */
export function textAt (rest, at) {
  let end = at
  while (end + 1 < rest.length && (rest[end] || rest[end + 1])) end += 2
  return rest.toString('utf16le', at, end)
}

// How each type reads at a byte of `buf`; strings need the variable part.
const READ = {
  bool: (buf, at) => buf[at] !== 0,
  i16: (buf, at) => buf.readInt16LE(at),
  u16: (buf, at) => buf.readUInt16LE(at),
  i32: (buf, at) => buf.readInt32LE(at),
  u32: (buf, at) => buf.readUInt32LE(at),
  f32: (buf, at) => buf.readFloatLE(at),
  enum: (buf, at) => buf.readInt32LE(at),
  string: (buf, at, rest) => textAt(rest, buf.readUInt32LE(at)),
  row: (buf, at) => { const n = buf.readUInt32LE(at); return n === NONE ? null : n },
  key: (buf, at) => { const n = buf.readUInt32LE(at); return n === NONE ? null : n }
}

/** One column's value in one row. */
export function readValue (table, column, row, offset = column.offset) {
  const at = row * table.width + offset
  const { rows, rest } = table
  const read = READ[column.type]
  // An empty list would be a lie: nobody knows what these hold.
  if (!read) throw new Error(`column ${column.name} is a list of an unknown type: give it one in layouts`)
  if (column.list) {
    const count = rows.readUInt32LE(at)
    const from = rows.readUInt32LE(at + 8)
    return Array.from({ length: count }, (_, i) => read(rest, from + i * WIDTH[column.type], rest))
  }
  if (column.range) return [read(rows, at, rest), read(rows, at + WIDTH[column.type], rest)]
  return read(rows, at, rest)
}

/** Whether a table's rows are as wide as the layout says. An empty table never fits: a build that reads one is reading the wrong place. */
export function fits (table, layout) {
  return table.width === layout.width
}
