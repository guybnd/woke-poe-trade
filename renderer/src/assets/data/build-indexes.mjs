// @ts-check
// Lookup tables for the item and stat data: for a name's hash, where its line
// starts in the .ndjson text. Bundled data gets them as files when the app is
// built (make-index-files.mjs, which is why this is plain JS); data the app
// downloaded gets them on arrival.
import { fnv1a } from '../fnv1a.mjs'

/** @typedef {{ hash: number, start: number }} Row */

/** Pairs of hash and line start, by hash, for a binary search. */
function toIndex (/** @type {Row[]} */ rows) {
  const index = new Uint32Array(rows.length * 2)
  rows.sort((a, b) => a.hash - b.hash).forEach((row, i) => { index.set([row.hash, row.start], i * 2) })
  return index
}

/** @returns {Generator<{ record: any, start: number }>} */
function * linesOf (/** @type {string} */ ndjson) {
  let start = 0
  while (start !== ndjson.length) {
    const end = ndjson.indexOf('\n', start)
    if (end === -1) throw new Error('The data does not end with a new line')
    yield { record: JSON.parse(ndjson.slice(start, end)), start }
    start = end + 1
  }
}

export function buildItemIndexes (/** @type {string} */ ndjson) {
  /** @type {Row[]} */
  const names = []
  /** @type {Row[]} */
  const refNames = []
  // An item with several lines (a base's variants) is found at its first.
  const seen = new Set()
  for (const { record, start } of linesOf(ndjson)) {
    /** @type {import('./interfaces').BaseType} */
    const item = record
    const key = `${item.namespace}::${item.refName}`
    if (seen.has(key)) continue
    seen.add(key)
    names.push({ hash: fnv1a(`${item.namespace}::${item.name}`), start })
    refNames.push({ hash: fnv1a(key), start })
  }
  return { names: toIndex(names), refNames: toIndex(refNames) }
}

export function buildStatIndexes (/** @type {string} */ ndjson) {
  /** @type {Row[]} */
  const refs = []
  /** @type {Row[]} */
  const matchers = []
  // Plain text of matchers that have an advanced form. The game's copy doesn't
  // always carry the "(A-Z)" option range the advanced form ends in (3.30
  // timeless jewels: "...in the akhara of Asenath" with no range), so these
  // are found by plain text too, unless another line already owns that text.
  /** @type {Map<number, number | null>} */
  const plain = new Map()
  for (const { record, start } of linesOf(ndjson)) {
    /** @type {import('./interfaces').StatOrGroup} */
    const line = record
    for (const stat of 'stats' in line ? line.stats : [line]) {
      refs.push({ hash: fnv1a(stat.ref), start })
      for (const { string, advanced } of stat.matchers) {
        matchers.push({ hash: fnv1a(advanced || string), start })
        if (!advanced || advanced === string) continue
        const hash = fnv1a(string)
        // Null: two lines share the text, so it says nothing.
        const before = plain.get(hash)
        plain.set(hash, before === undefined || before === start ? start : null)
      }
    }
  }
  const taken = new Set(matchers.map(row => row.hash))
  for (const [hash, start] of plain) {
    if (start !== null && !taken.has(hash)) matchers.push({ hash, start })
  }
  return { refs: toIndex(refs), matchers: toIndex(matchers) }
}
