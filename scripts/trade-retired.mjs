// Marks PoE 1 exchange items the trade site no longer lists: `tradeRetired: true`
// in every language's items.ndjson. 3.30 replaced scarabs with Threads and the
// site's data/static dropped every scarab, the Sacrifice and Mortal fragments,
// three astrolabes, Maven's Chisel of Scarabs and the Skittering Delirium Orb
// (136 ids, data hunt 2026-12-20). The price check says such an item is
// retired instead of sending an exchange query with an id the site no longer
// knows (Guy's pick B). The item keeps its tradeTag and everything else, so the
// loot filter, Net worth and old stashes still read it.
//
//   node scripts/trade-retired.mjs           mark and unmark from the live list
//   node scripts/trade-retired.mjs check     report, change nothing
//
// An item the site lists again loses the flag. PoE 2 isn't touched (its data
// has its own folder and trade2 its own list).
//
// After a change, run `node renderer/src/assets/bump-data-version.mjs` so
// players get the files without a release.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ROOT = path.join(path.dirname(fileURLToPath(import.meta.url)), '..')
const DATA = path.join(ROOT, 'renderer/public/data')
const LANGUAGES = ['en', 'ru', 'cmn-Hant', 'ko']
const URL = 'https://www.pathofexile.com/api/trade/data/static'
const UA = 'woke-poe-trade data-audit'

/** The ids the trade site's static list has (its exchange items). */
export function staticIds (staticJson) {
  const ids = new Set()
  for (const group of staticJson.result ?? []) for (const e of group.entries ?? []) ids.add(e.id)
  return ids
}

/** One items.ndjson's text with the flag set on items whose tradeTag the site
 *  dropped and taken off the others. Lines it doesn't change stay byte for byte. */
export function markRetired (text, ids) {
  const eol = text.includes('\r\n') ? '\r\n' : '\n'
  const marked = []
  const unmarked = []
  const lines = text.split(eol).map((line) => {
    if (!line.trim()) return line
    const item = JSON.parse(line)
    if (!item.tradeTag) return line
    const gone = !ids.has(item.tradeTag)
    if (gone === (item.tradeRetired === true)) return line
    if (gone) {
      marked.push(item.refName)
      // After the trade fields, so the line reads in the same order as the others.
      const out = {}
      for (const [k, v] of Object.entries(item)) {
        out[k] = v
        if (k === (item.exchangeable ? 'exchangeable' : 'tradeTag')) out.tradeRetired = true
      }
      return JSON.stringify(out)
    }
    unmarked.push(item.refName)
    delete item.tradeRetired
    return JSON.stringify(item)
  })
  return { text: lines.join(eol), marked, unmarked }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const check = process.argv[2] === 'check'
  const res = await fetch(URL, { headers: { 'User-Agent': UA }, signal: AbortSignal.timeout(30_000) })
  if (!res.ok) throw new Error(`${URL}: ${res.status}`)
  const ids = staticIds(await res.json())
  // A short or broken list would mark every exchange item retired.
  if (ids.size < 500) throw new Error(`only ${ids.size} static ids: the trade site's list changed shape?`)
  for (const lang of LANGUAGES) {
    const file = path.join(DATA, lang, 'items.ndjson')
    const { text, marked, unmarked } = markRetired(fs.readFileSync(file, 'utf8'), ids)
    console.log(`${lang}: ${marked.length} marked, ${unmarked.length} unmarked${marked.length ? ` (${marked.slice(0, 6).join(', ')}${marked.length > 6 ? ', ...' : ''})` : ''}`)
    if (!check && (marked.length || unmarked.length)) fs.writeFileSync(file, text)
  }
}
