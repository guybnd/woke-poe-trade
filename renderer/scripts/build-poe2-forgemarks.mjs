// Builds public/data/poe2/forgemarks.json: the Bloodforged suffixes ("of Blood",
// Conquerors of Wraeclast's Bloodmarks) each kind of PoE 2 gear can become,
// and which Bloodvials give each. The Craft tool's Reforging Bench reads it
// (craft/sim.ts, CraftWindow.vue).
//
// From the game's own files (scripts/game-data):
// - the mods: the Bloodforged mod domain (found by domainOf from a known mod:
//   the number moves when a patch adds domains), where each rolls (spawn tags
//   on the kind's bases, as mod-tiers.json's kinds pick them) and its wording
//   (stat_descriptions.csd);
// - the vials: ConquerorsCurrencyTypes' "Bloodmarked by <name>" rows, each
//   with the item classes it goes on and the mod tag it picks
//   ("conquerors_maraketh_mod"), which the mods carry in ImplicitTags.
//
//   npm run poe2-forgemarks             (GAME_DATA_SOURCE=steam reads the install)
//   npm run poe2-forgemarks -- --check  print what would change, write nothing; exit 1 if anything would
//
// Before 2026-12-20 the file came from poe2db's class pages, which had no
// Cannons list and several wording slips (see the PR that added this script).
//
// Writes { source, level, blood }: blood[kind] = [{ text, vials }], kind as in
// mod-tiers.json ("Body_Armours_dex", "Cannons"); text the mod's lines (several
// joined by a newline), vials the Bloodvials' names ("Rithva").
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { KINDS } from './build-poe2-mod-tiers.mjs'
import { cleanText } from './build-poe2-corruption.mjs'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/forgemarks.json')
const STATS = join(RENDERER, 'public/data/poe2/en/stats.ndjson')
// A mod of the Bloodforged domain, to find its number by.
export const KNOWN_MOD = 'ConquerorsAmuletUnleash1'

// The game rolls a mod on a base by the first of its spawn tags the base has.
const spawn = (m, tags) => { for (const w of m.spawn) if (tags.has(w.tag)) return w.weight; return 0 }

/**
 * The bases of each mod-tiers kind ("Cannons": crossbows with the cannon tag).
 * @param {Array<{ name: string, cls: string, tags: string[] }>} bases poe2Mods(game).bases
 */
export function kindBases (bases) {
  const out = {}
  for (const [kind, def] of Object.entries(KINDS)) {
    const want = def.tag ? def.tag.split(',') : []
    const list = bases.filter(b => (def.classIds ? def.classIds.includes(b.cls) : b.cls === def.cls) && (!def.base || b.name === def.base) && want.every(t => b.tags.includes(t)) && !(def.without && b.tags.includes(def.without)))
    if (list.length) out[kind] = { classes: def.classIds ?? [def.cls], tagSets: list.map(b => new Set([...b.tags, 'default'])) }
  }
  return out
}

/**
 * "Legacy of (1-14)" -> "Legacy of (Amethyst-Topaz)": Mageblood's legacy index
 * by the names trade2 gives its values (stats.ndjson's "Legacy of #").
 * @param {Map<number, string>} legacy value -> name
 */
export function nameLegacy (text, legacy) {
  return text.replace(/^Legacy of \((\d+)-(\d+)\)$/, (m, a, b) => {
    const lo = legacy.get(Number(a))
    const hi = legacy.get(Number(b))
    if (!lo || !hi) throw new Error(`no Legacy names for ${m}: has stats.ndjson's "Legacy of #" changed?`)
    return `Legacy of (${lo}-${hi})`
  })
}

/**
 * One mod's text as the item shows it: each stat line without markup; a line
 * the description file wraps ("can\nalso") rejoined; several lines joined by a newline.
 * @param {string[]} lines wordings(...).lines(values) for the mod
 */
export function modLines (lines, legacy) {
  return lines.map(l => nameLegacy(cleanText(l.replace(/\s*\n\s*/g, ' ')), legacy)).join('\n')
}

/**
 * @param {object} input
 * @param {Record<string, { id: string, domain: number, level: number, spawn: Array<{ tag: string, weight: number }> }>} input.mods poe2Mods(game).mods
 * @param {Record<string, string[]>} input.implicitTags mod id -> its ImplicitTags
 * @param {Array<{ name: string, cls: string, tags: string[] }>} input.bases poe2Mods(game).bases
 * @param {Array<{ name: string, tag: string, classes: string[] }>} input.vials the Bloodvials, in the game's order
 * @param {(m: any) => string} input.text a mod's text (modLines)
 * @param {number} input.domain the Bloodforged mod domain
 * @returns {{ level: number, blood: Record<string, Array<{ text: string, vials: string[] }>>, unplaced: string[] }}
 *   unplaced: mods that can roll somewhere but no kind took (a new kind or tag)
 */
export function buildForgemarks ({ mods, implicitTags, bases, vials, text, domain }) {
  const kinds = kindBases(bases)
  const blood = {}
  const placed = new Set()
  const all = Object.values(mods).filter(m => m.domain === domain)
  let level = Infinity
  for (const [kind, { classes, tagSets }] of Object.entries(kinds)) {
    const rows = new Map()
    for (const m of all) {
      if (!tagSets.some(t => spawn(m, t) > 0)) continue
      const tags = implicitTags[m.id] ?? []
      const by = vials.filter(v => tags.includes(v.tag) && classes.some(c => v.classes.includes(c))).map(v => v.name)
      if (!by.length) continue
      const t = text(m)
      if (!t) throw new Error(`${m.id}: no wording: add its stat handler to scripts/game-data/stat-text.mjs`)
      placed.add(m.id)
      level = Math.min(level, m.level)
      // Two mods with one wording are one row: either's vials give it.
      const row = rows.get(t) ?? { text: t, vials: [] }
      for (const v of by) if (!row.vials.includes(v)) row.vials.push(v)
      rows.set(t, row)
    }
    // Vials in the game's order, each name once (Sevira has a jewellery row and a jewel row).
    const order = [...new Set(vials.map(v => v.name))]
    if (rows.size) blood[kind] = [...rows.values()].map(r => ({ text: r.text, vials: order.filter(n => r.vials.includes(n)) }))
  }
  // A mod that rolls on some base (weight above 0 on a tag any base has) but sits in no kind.
  const anyTags = new Set(bases.flatMap(b => b.tags))
  const unplaced = all.filter(m => !placed.has(m.id) && m.spawn.some(w => w.weight > 0 && anyTags.has(w.tag)) && (implicitTags[m.id] ?? []).some(t => vials.some(v => v.tag === t))).map(m => m.id)
  const sorted = Object.fromEntries(Object.keys(blood).sort().map(k => [k, blood[k]]))
  return { level: level === Infinity ? 0 : level, blood: sorted, unplaced }
}

/** What changed between two files, per kind: rows added, removed, and vial lists changed. */
export function diffForgemarks (before, after) {
  const out = []
  for (const kind of [...new Set([...Object.keys(before?.blood ?? {}), ...Object.keys(after.blood)])].sort()) {
    const a = new Map((before?.blood?.[kind] ?? []).map(r => [r.text, r.vials.join(', ')]))
    const b = new Map((after.blood[kind] ?? []).map(r => [r.text, r.vials.join(', ')]))
    for (const [t, v] of b) if (!a.has(t)) out.push(`+ ${kind}: ${JSON.stringify(t)} (${v})`)
    for (const [t, v] of a) if (!b.has(t)) out.push(`- ${kind}: ${JSON.stringify(t)} (${v})`)
    for (const [t, v] of b) if (a.has(t) && a.get(t) !== v) out.push(`~ ${kind}: ${JSON.stringify(t)} vials ${a.get(t)} -> ${v}`)
  }
  return out
}

/** stats.ndjson's "Legacy of #" values -> names ("Amethyst"). */
export function legacyNames (statsText) {
  const line = statsText.split('\n').filter(Boolean).map(l => JSON.parse(l)).find(s => s.ref === 'Legacy of #')
  return new Map((line?.matchers ?? []).map(m => [m.value, m.string.replace(/^Legacy of /, '')]))
}

async function main () {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { poe2Mods, domainOf } = await import('../../scripts/game-data/poe2-mods.mjs')
  const { wordings } = await import('../../scripts/game-data/stat-text.mjs')
  const game = await openGame('poe2')
  const raw = await poe2Mods(game)
  const [modTags, tags, classes, currency] = await Promise.all([
    game.table('Mods', ['Id', 'Domain', 'ImplicitTags']),
    game.table('Tags', ['Id']),
    game.table('ItemClasses', ['Id']),
    // _5: the mod tag a Bloodmark picks (dat-schema has no name for the column yet).
    game.table('ConquerorsCurrencyTypes', ['Name', 'ItemClasses', '_5'])
  ])
  const domain = domainOf(modTags, KNOWN_MOD)
  const implicitTags = Object.fromEntries(modTags.filter(m => m.Domain === domain).map(m => [m.Id, (m.ImplicitTags ?? []).map(k => tags[k].Id)]))
  const vials = currency.map(c => ({ name: /Bloodmark[^\]]*\] by (.+)$/.exec(c.Name)?.[1], tag: tags[c._5]?.Id, classes: (c.ItemClasses ?? []).map(k => classes[k].Id) }))
    .filter(v => v.name && v.tag)
  if (!vials.length) throw new Error('no Bloodmark rows in ConquerorsCurrencyTypes: has the table changed?')
  const legacy = legacyNames(readFileSync(STATS, 'utf8'))
  const words = wordings([raw.stat_translations])
  const text = m => modLines(words.lines(Object.fromEntries(m.stats.map(s => [s.id, [s.min, s.max]])), { fileOrder: true }), legacy)
  const built = buildForgemarks({ mods: raw.mods, implicitTags, bases: raw.bases, vials, text, domain })
  if (built.unplaced.length) throw new Error(`Bloodforged mods no gear kind takes: ${built.unplaced.join(' ')}: has a kind or tag changed (build-poe2-mod-tiers.mjs KINDS)?`)
  const rows = Object.values(built.blood).reduce((n, l) => n + l.length, 0)
  if (rows < 100) throw new Error(`only ${rows} Bloodforged rows: has the game data changed shape?`)
  const file = { source: `game files ${game.version}: Mods (domain ${domain}, the Bloodforged suffixes), ConquerorsCurrencyTypes (Bloodvials)`, level: built.level, blood: built.blood }
  const previous = existsSync(OUT) ? JSON.parse(readFileSync(OUT, 'utf8')) : null
  const diff = diffForgemarks(previous, file)
  for (const l of diff) console.log(l)
  console.log(`${Object.keys(file.blood).length} kinds, ${rows} rows, ${vials.length} vials; ${diff.length} changes`)
  if (process.argv.includes('--check')) { if (diff.length) process.exit(1); return }
  writeFileSync(OUT, JSON.stringify(file, null, 1) + '\n')
  console.log(`-> ${OUT}`)
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) await main()
