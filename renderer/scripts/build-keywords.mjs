// Builds the keyword tooltips, the game's underlined words ("[Hit|Hits]",
// "Onslaught") and what each means, from the game's own files: no third-party
// data. Run it after a patch:
//
//   node scripts/build-keywords.mjs [poe1|poe2]       (both when left out)
//
// Read through scripts/game-data (GGG's patch servers, or a Steam install with
// GAME_DATA_SOURCE=steam):
//   KeywordPopups        each keyword's term and definition (which links others)
//   stat descriptions    the English wordings, where the game marks its links
//   ActiveSkills         skill descriptions, marked the same way
//
// Writes public/data/tips/keywords.json (PoE 1) and public/data/poe2/keywords.json:
//   { v: patch, k: { Id: [term, definition] }, p: [[phrase, Id], ...] }
// p: every linked phrase as the game shows it ("Hits", "Blinded"), longest
// first, so the app can underline the same words in text that lost the
// markup (our item data, a copied item). k: only keywords a phrase or another
// keyword's definition reaches.
import { writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = { poe1: join(RENDERER, 'public/data/tips/keywords.json'), poe2: join(RENDERER, 'public/data/poe2/keywords.json') }
const FILES = ['stat_descriptions', 'advanced_mod_stat_descriptions', 'gem_stat_descriptions', 'skill_stat_descriptions', 'active_skill_gem_stat_descriptions', 'passive_skill_stat_descriptions']
// "[Id|Shown]" or "[Id]".
const LINK = /\[([^\]|\n]+)(?:\|([^\]\n]+))?\]/g
// Ids the game keeps for its own use, never shown as a keyword.
const SKIP = new Set(['Test', 'DNT'])

/** The links in a text: [id, shown]. */
export function linksIn (text) {
  return [...text.matchAll(LINK)].map(m => [m[1].trim(), (m[2] ?? m[1]).trim()])
}

/**
 * The keyword file from the game's keywords and its marked English texts.
 * @param keywords KeywordPopups rows ({ Id, Term, Definition })
 * @param texts English texts that may carry links
 */
export function keywordData (keywords, texts) {
  const byId = new Map(keywords.filter(k => k.Id && k.Term && !SKIP.has(k.Id) && !/\bDNT\b|UNUSED/.test(k.Term)).map(k => [k.Id, k]))
  // A phrase the game links to two keywords keeps the one it links most.
  const counts = new Map()
  for (const t of texts) {
    for (const [id, shown] of linksIn(t)) {
      if (!byId.has(id) || !/[A-Za-z]/.test(shown) || shown.length < 3) continue
      const per = counts.get(shown) ?? new Map()
      per.set(id, (per.get(id) ?? 0) + 1)
      counts.set(shown, per)
    }
  }
  // Only what the game itself links: a keyword's bare term would underline
  // plain words ("Red", "Faster") the game never marks. And only a phrase the
  // game links at least a quarter of the times it writes it: "Type" and "Red" are
  // rarely linked and plain often.
  // Unlinked: the text with every link taken out, so "Hit" inside a linked
  // "Critical Hit" doesn't count against "Hit".
  const unlinked = texts.map(t => t.replace(LINK, '\u0000')).join('\n')
  const escape = s => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const phrases = [...counts]
    .filter(([shown, per]) => {
      const linked = [...per.values()].reduce((a, b) => a + b, 0)
      const bare = unlinked.match(new RegExp(`(?<![\\w-])${escape(shown)}(?![\\w-])`, 'g'))?.length ?? 0
      return linked * 3 >= bare
    })
    .map(([shown, per]) => [shown, [...per].sort((a, b) => b[1] - a[1])[0][0]])
    .sort((a, b) => b[0].length - a[0].length || (a[0] < b[0] ? -1 : 1))
  // The keywords phrases reach, and those their definitions link, in turn.
  const kept = new Set()
  const reach = (id) => {
    if (kept.has(id) || !byId.has(id)) return
    kept.add(id)
    for (const [next] of linksIn(byId.get(id).Definition ?? '')) reach(next)
  }
  for (const [, id] of phrases) reach(id)
  const k = Object.fromEntries([...kept].sort().map(id => {
    const row = byId.get(id)
    return [id, [row.Term.trim(), (row.Definition ?? '').replace(/\r/g, '').trim()]]
  }))
  return { k, p: phrases }
}

// The game-data reader is loaded only to build: the tests import keywordData
// without its packages (scripts/game-data has its own node_modules).
async function build (g) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { parseStatDescriptions } = await import('../../scripts/game-data/stat-descriptions.mjs')
  const game = await openGame(g)
  const dir = g === 'poe1' ? 'Metadata/StatDescriptions' : 'data/statdescriptions'
  const texts = []
  for (const f of FILES) {
    let text
    try { text = await game.text(`${dir}/${f}.csd`) } catch { continue }
    for (const d of parseStatDescriptions(text)) for (const w of d.English ?? []) texts.push(w.string)
  }
  const [keywords, skills] = await Promise.all([
    game.table('KeywordPopups', ['Id', 'Term', 'Definition']),
    game.table('ActiveSkills', ['Description'])
  ])
  for (const s of skills) if (s.Description) texts.push(s.Description)
  for (const k of keywords) if (k.Definition) texts.push(k.Definition)
  const data = { v: game.version, ...keywordData(keywords, texts) }
  const json = JSON.stringify(data)
  writeFileSync(OUT[g], json)
  console.log(`${g} ${game.version}: ${Object.keys(data.k).length} keywords, ${data.p.length} phrases, ${(json.length / 1024).toFixed(0)} KB -> ${OUT[g]}`)
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const only = process.argv[2]
  for (const g of only ? [only] : ['poe1', 'poe2']) await build(g)
}
