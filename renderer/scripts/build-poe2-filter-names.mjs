// The base and class names PoE 2's loot filter accepts
// (public/data/poe2/filter-names.json), from the game's own tables, for the
// filter's safety pass (loot-filter/poe2/filter-names.ts).
//
//   node scripts/build-poe2-filter-names.mjs
//
// A base keeps its id when a patch renames it, so the ids and names of the last
// run (scripts/poe2-base-ids.json, not shipped) say what was renamed.
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { fileURLToPath } from 'url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const OUT = path.join(HERE, '../public/data/poe2/filter-names.json')
const IDS = path.join(HERE, 'poe2-base-ids.json')
// The game's unique names as items show them (not shipped): items.ndjson's build
// marks a unique line neither the game nor the trade site has `gone` (poe2-item-build.mjs).
const UNIQUES = path.join(HERE, 'poe2-unique-names.json')
// GGG's published list for 1.0 (renames, removed and new items): a rename the
// ids miss still lands, and the run says where the tables disagree with it.
const NOTES = path.join(HERE, 'poe2-1.0-filter-notes.json')

const NEVERSINK = path.join(HERE, '../../testing/fixtures/filters/neversink2')

const clean = s => String(s ?? '').trim()
// A base that isn't in play: never what an old name becomes.
const isPlaceholder = name => /\[(DNT|UNUSED)|^\[/i.test(name)
// The game takes any capitals in a filter, the app's list only its own. Where
// the table has "Fist Of Kalguur", NeverSink writes "Fist of Kalguur".
const plainCase = name => name.replace(/(?<=\S )(Of|The|And|To|In|On|For|From|With|A|An)(?= )/g, w => w.toLowerCase())

/**
 * Where the built list disagrees with GGG's published one: each a line to read.
 * @param {{ bases: string[], classes: string[], renamed: Record<string, string> }} file
 * @param {{ renamed: Record<string, string>, removed: string[], newItems: Record<string, string[]>, classSplit: Record<string, string[]> }} notes
 */
export function checkNotes (file, notes) {
  const bases = new Set(file.bases)
  const classes = new Set(file.classes)
  const out = []
  for (const [from, to] of Object.entries(notes.renamed)) {
    if (!bases.has(to)) out.push(`renamed to "${to}", not in the tables`)
    else if (file.renamed[from] !== to) out.push(`"${from}" -> "${to}" not in the renames (has ${file.renamed[from] ?? 'none'})`)
  }
  for (const name of notes.removed) if (bases.has(name)) out.push(`removed "${name}" still in the tables`)
  for (const [cls, list] of Object.entries(notes.newItems)) for (const name of list) if (!bases.has(name)) out.push(`new ${cls} "${name}" not in the tables`)
  for (const [was, now] of Object.entries(notes.classSplit)) {
    if (classes.has(was)) out.push(`class "${was}" still in the tables`)
    for (const c of now) if (!classes.has(c)) out.push(`class "${c}" not in the tables`)
  }
  return out
}

/**
 * The game's unique names, as items show them: the word list the unique stash
 * names its uniques from, each word's shown text (Text2: "The Biting Gale") or
 * its own; renamed: an internal name the game now shows otherwise ("Kingsguard").
 * @param {Array<{ Wordlist: number, Text: string, Text2: string }>} words Words
 * @param {Array<{ WordsKey: number }>} stash UniqueStashLayout
 */
export function uniqueNames (version, words, stash) {
  const lists = new Set(stash.map(u => words[u.WordsKey]?.Wordlist).filter(v => v != null))
  if (lists.size !== 1) throw new Error(`the unique stash names its uniques from ${lists.size} word lists: has Words changed?`)
  const [list] = lists
  const names = new Set()
  const renamed = {}
  for (const w of words) {
    if (w.Wordlist !== list) continue
    const own = clean(w.Text)
    const shown = clean(w.Text2) || own
    if (shown) names.add(shown)
    if (own && shown !== own) renamed[own] = shown
  }
  const sort = l => [...l].sort((a, b) => a < b ? -1 : a > b ? 1 : 0)
  // An internal name another unique shows is no rename.
  return { version, names: sort(names), renamed: Object.fromEntries(sort(Object.keys(renamed).filter(k => !names.has(k))).map(k => [k, renamed[k]])) }
}

/**
 * @param {Array<{ Id: string, Name: string }>} bases BaseItemTypes
 * @param {Array<{ Id: string, Name: string }>} classes ItemClasses
 * @param {Record<string, string>} lastIds base id -> name, as of the last run
 * @param {Record<string, string>} lastRenamed renames found before
 * @param {Iterable<string>} used base names a filter that loads uses, for their capitals
 * @param {Record<string, string>} published renames from GGG's patch notes, taken where the new name is in the tables
 */
export function buildFilterNames (version, bases, classes, lastIds = {}, lastRenamed = {}, used = [], published = {}) {
  /** @type {Record<string, string>} */
  const ids = {}
  for (const b of bases) if (clean(b.Name)) ids[b.Id] = clean(b.Name)
  const names = new Set(Object.values(ids))
  /** @type {Record<string, string>} */
  const renamed = { ...lastRenamed }
  for (const [from, to] of Object.entries(published)) if (names.has(to) && !names.has(from)) renamed[from] ??= to
  for (const [id, was] of Object.entries(lastIds)) {
    if (ids[id] && ids[id] !== was && !names.has(was) && !isPlaceholder(ids[id])) renamed[was] = ids[id]
  }
  // A name renamed twice, or given back to a base.
  for (const [from, to] of Object.entries(renamed)) {
    if (names.has(from)) delete renamed[from]
    else if (!names.has(to) && renamed[to]) renamed[from] = renamed[to]
  }
  const lower = new Set([...names].map(n => n.toLowerCase()))
  const spelled = [...used, ...[...names].map(plainCase)].filter(n => !names.has(n) && lower.has(n.toLowerCase()))
  for (const [from, to] of Object.entries(renamed)) {
    const plain = plainCase(from)
    if (!lower.has(plain.toLowerCase())) renamed[plain] ??= to
  }
  const sort = list => [...list].sort((a, b) => a < b ? -1 : a > b ? 1 : 0)
  return {
    file: { version, bases: sort([...names, ...new Set(spelled)]), classes: sort(new Set(classes.map(c => clean(c.Name)).filter(Boolean))), renamed: /** @type {Record<string, string>} */ (Object.fromEntries(Object.entries(renamed).sort())) },
    ids
  }
}

// Every base and class NeverSink's saved filters name.
export function neverSinkNames () {
  const out = { BaseType: new Set(), Class: new Set() }
  for (const f of fs.readdirSync(NEVERSINK).filter(f => f.endsWith('.gz'))) {
    for (const line of zlib.gunzipSync(fs.readFileSync(path.join(NEVERSINK, f))).toString('utf8').split(/\r?\n/)) {
      const m = /^\s+(BaseType|Class) == (.*)$/.exec(line)
      if (m) for (const [, v] of m[2].matchAll(/"([^"]+)"/g)) out[m[1]].add(v)
    }
  }
  return out
}

if (process.argv[1] && fileURLToPath(import.meta.url) === path.resolve(process.argv[1])) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const game = await openGame('poe2')
  const [bases, classes, words, stash] = await Promise.all([game.table('BaseItemTypes', ['Id', 'Name']), game.table('ItemClasses', ['Id', 'Name']), game.table('Words', ['Wordlist', 'Text', 'Text2']), game.table('UniqueStashLayout', ['WordsKey'])])
  const read = (f, or) => fs.existsSync(f) ? JSON.parse(fs.readFileSync(f, 'utf8')) : or
  const used = neverSinkNames()
  const notes = read(NOTES, null)
  const { file, ids } = buildFilterNames(game.version, bases, classes, read(IDS, {}), read(OUT, {}).renamed, used.BaseType, notes?.renamed)
  if (file.bases.length < 500 || file.classes.length < 20) throw new Error(`only ${file.bases.length} bases and ${file.classes.length} classes: not writing`)
  fs.writeFileSync(OUT, JSON.stringify(file, null, 1) + '\n')
  fs.writeFileSync(IDS, JSON.stringify(Object.fromEntries(Object.entries(ids).sort()), null, 1) + '\n')
  const uniques = uniqueNames(game.version, words, stash)
  if (uniques.names.length < 300) throw new Error(`only ${uniques.names.length} unique names: not writing`)
  fs.writeFileSync(UNIQUES, JSON.stringify(uniques, null, 1) + '\n')
  console.log(`${uniques.names.length} unique names, ${Object.keys(uniques.renamed).length} shown under another name`)
  console.log(`${file.bases.length} bases, ${file.classes.length} classes (${game.version})`)
  console.log(`renamed: ${Object.entries(file.renamed).map(([a, b]) => `${a} -> ${b}`).join(' | ') || 'none'}`)
  // NeverSink's saved filter loads in the game it was made for, so a name of its
  // missing here is either the patch's doing or a table read wrong: read these.
  const missing = [...[...used.BaseType].filter(v => !file.bases.includes(v)).map(v => `BaseType ${v}`), ...[...used.Class].filter(v => !file.classes.includes(v)).map(v => `Class ${v}`)]
  console.log(`in NeverSink's filter but not the game's tables (${missing.length}): ${missing.join(' | ')}`)
  console.log(`classes: ${file.classes.join(' | ')}`)
  if (notes) for (const line of checkNotes(file, notes)) console.log(`patch notes: ${line}`)
}
