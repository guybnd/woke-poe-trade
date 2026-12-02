// Checks PoE 1's game wording sheets (public/data/<lang>/client_strings.js)
// against the game's own text (ClientStrings and a few other tables, read with
// scripts/game-data). English by default; --all-languages adds ru, ko and
// cmn-Hant (their sheets are left as upstream made them for now).
//
// The sheets stay hand-kept: they are code as much as data (regexes that read
// an item's name, lists of mod names, chat formats). What the game decides,
// the wording, is checked here, key by key, from scripts/data/client-strings-sources.json:
//   { "id": "ItemDisplayStringRarity" }       a label: the sheet holds the game's
//                                             text (its trailing ':' and space aside)
//   { "id": "QualityItem", "re": true }       a regex: it must read every line the
//                                             game writes from that text ("Superior {0}")
//   { "table": "HeistJobs", "row": 0, "col": "Name" }   another table's text
//   { "id": "ModDescriptionLineCrafted", "fill": ["PREFIX_MODIFIER"] }
//                                             a text with another key's text in it
//   "known": { "<lang>": "<why>" }             a difference kept on purpose
// A game patch that changes a wording, or a key read from the wrong text, fails
// here. Keys with no source (chat formats, mod name lists) are listed as hand-kept.
//
//   node scripts/check-client-strings.mjs [--all-languages] [--steam <PoE 1 install>]
import { readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
export const LANGUAGES = { en: undefined, ru: 'Russian', ko: 'Korean', 'cmn-Hant': 'Traditional Chinese' }

/**
 * A game text as the item text shows it: every form it can take (Russian
 * adjectives have one per gender: <if:MS>{{...}}<elif:FS>{{...}}), markup
 * dropped ([AtlasDropScaling|Atlas Drops] shows "Atlas Drops").
 * @returns string[]
 */
export function forms (text) {
  const choice = /<if:[^>]+>\{\{(.*?)\}\}((?:<elif:[^>]+>\{\{.*?\}\})*)(?:<else>\{\{(.*?)\}\})?/
  const m = choice.exec(text)
  if (m) {
    const alts = [m[1], ...[...m[2].matchAll(/\{\{(.*?)\}\}/g)].map(x => x[1]), ...(m[3] != null ? [m[3]] : [])]
    return [...new Set(alts.flatMap(a => forms(text.slice(0, m.index) + a + text.slice(m.index + m[0].length))))]
  }
  let t = text
  for (let last = null; last !== t;) {
    last = t
    t = t.replace(/<[^<>{}]*>\{\{([^{}]*)\}\}/g, '$1').replace(/<[^<>{}]*>\{([^{}]*)\}/g, '$1').replace(/\[[^\][|]*\|([^\][]*)\]/g, '$1').replace(/\[([^\][|]*)\]/g, '$1')
  }
  return [t]
}

// A label's text with its trailing colon and spaces aside (the sheet keeps
// "Rarity: " for the line it reads, the game "Rarity").
const label = (s) => s.replace(/[\s ]*\{0\}[\s ]*$/, '').replace(/[:：][\s ]*$/, '').trim()

/**
 * The game's text for a key, in every form.
 * @param tables { strings: Map id -> text, [table]: rows }
 */
export function gameText (src, tables, sources) {
  let text
  if (src.table) text = tables[src.table]?.[src.row]?.[src.col]
  else text = tables.strings.get(src.id)
  if (typeof text !== 'string') return null
  let out = forms(text)
  for (const [i, key] of (src.fill ?? []).entries()) {
    const inner = gameText(sources[key], tables, sources)
    if (!inner) return null
    out = out.flatMap(t => inner.map(x => t.replace(`{${i}}`, label(x))))
  }
  return out
}

/**
 * One language's sheet against the game.
 * @returns {{ ok: string[], wrong: string[], handKept: string[] }}
 */
export function checkSheet (sheet, sources, tables, lang = 'en') {
  const res = { ok: [], wrong: [], known: [], missing: [], handKept: [] }
  // Keys the game has a text for that this sheet lacks: the parser reads
  // nothing there in this language.
  for (const [key, src] of Object.entries(sources)) {
    if (!(key in sheet)) res.missing.push(`${key}: game ${(gameText(src, tables, sources) ?? []).map(t => JSON.stringify(t)).join(' / ')}`)
  }
  for (const [key, value] of Object.entries(sheet)) {
    const src = sources[key]
    if (!src) { res.handKept.push(key); continue }
    // A difference kept on purpose, with its reason (sources' "known").
    if (src.known?.[lang]) { res.known.push(`${key}: ${src.known[lang]}`); continue }
    const texts = gameText(src, tables, sources)
    if (!texts) { res.wrong.push(`${key}: no game text for ${JSON.stringify(src)}`); continue }
    if (src.re) {
      // Every line the game writes from the text: placeholders filled.
      const lines = texts.map(t => t.replace(/\{\d+\}/g, '3').replace(/^[\s ]*—[\s ]*/, '').trim())
      const missed = lines.filter(l => !(value instanceof RegExp) || !value.test(l))
      if (missed.length) res.wrong.push(`${key}: ${value} doesn't read ${missed.map(l => JSON.stringify(l)).join(', ')}`)
      else res.ok.push(key)
    } else {
      const ours = typeof value === 'string' ? label(value) : null
      if (ours != null && texts.some(t => label(t.split(/[\s ]*"?\{\d+\}/)[0]) === ours || label(t) === ours)) res.ok.push(key)
      else res.wrong.push(`${key}: ${JSON.stringify(value)}, game ${texts.map(t => JSON.stringify(t)).join(' / ')}`)
    }
  }
  return res
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const args = process.argv.slice(2)
  const steam = args.includes('--steam') ? args[args.indexOf('--steam') + 1] : undefined
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const game = await openGame('poe1', steam ? { steam } : {})
  const sources = JSON.parse(readFileSync(join(RENDERER, 'scripts/data/client-strings-sources.json'), 'utf8'))
  const extra = [...new Set(Object.values(sources).filter(s => s.table).map(s => s.table))]
  let failed = 0
  const langs = args.includes('--all-languages') ? Object.entries(LANGUAGES) : [['en', undefined]]
  for (const [code, lang] of langs) {
    const tables = { strings: new Map((await game.table('ClientStrings', ['Id', 'Text'], { lang })).map(r => [r.Id, r.Text])) }
    for (const t of extra) tables[t] = await game.table(t, undefined, { lang })
    const sheet = (await import(pathToFileURL(join(RENDERER, `public/data/${code}/client_strings.js`)).href)).default
    const res = checkSheet(sheet, sources, tables, code)
    failed += res.wrong.length
    console.log(`${code}: ${res.ok.length} match the game, ${res.wrong.length} don't, ${res.known.length} known differences, ${res.missing.length} missing, ${res.handKept.length} hand-kept`)
    for (const w of res.wrong) console.log('  wrong: ' + w)
    for (const w of res.known) console.log('  known: ' + w)
    for (const w of res.missing) console.log('  missing: ' + w)
  }
  console.log(`patch ${game.version}`)
  if (failed) process.exitCode = 1
}
