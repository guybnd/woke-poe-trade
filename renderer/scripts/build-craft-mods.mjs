// Builds public/data/craft-mods.json: every prefix and suffix that can roll
// on each kind of PoE 1 gear, with its name, family, level, spawn weight and
// tier, plus the mod each essence forces there. The Craft tool (web/woke/craft)
// reads it to say what a currency can add and how likely each mod is.
//
// Same shape as PoE 2's public/data/poe2/mod-tiers.json, so one reader serves
// both games (web/woke/craft/pool.ts). PoE 1 ships its real spawn weights in
// the game files, so nothing comes from a website.
//
//   npm run craft-mods            (game files from GGG's patch servers)
//   npm run craft-mods -- <dir>   (RePoE-shaped mods/base_items/stat_translations/
//                                  gems/item_classes .json in <dir>; no essences)
//
// Writes { v, source, built, texts, words, classes }:
//   texts: mod lines with their ranges ("+(30-39) to maximum Life"), several
//     lines joined by "\n". words: mod names, families and essence names.
//   classes[kind] (the keys of build-mod-tiers.mjs: "Helmets_str_int", "Rings"):
//     cls: the game's item class ("Helmet"); tag: the armour tag ("str_int_armour") or "".
//     mods: [gen, family, level, text, name, weight, tier, tiers, 0, tags]
//       gen 1 prefix, 2 suffix. family: the mod's groups joined by "+": mods
//       of one family exclude each other. weight: the most any base of the
//       kind spawns it with. tier: 1 is the best (highest level) of its ladder
//       (same mod type and side, as the game's advanced copy numbers it).
//       tags: 1 attack, 2 caster, 3 both, for "Cannot roll Attack Modifiers" and
//       its Caster twin; a mod with neither ends at tiers. (The 0 is PoE 2's
//       "guessed weight" place, so both files read the same.)
//     essence: [gen, family, level, text, essence]
//     desecrated: [] (PoE 2 only; kept so both files read the same)
//     bases: [[base names], [[place in mods, weight]]], where that isn't the most
//       of the kind: only a Bone Ring rolls the minion mods. 0: it can't roll it.
//     influence: { shaper: rows like mods }, what each influence adds to the pool.
//   bench[class]: [gen, family, level, text, name, tier, tiers, tags, cost], what the
//     crafting bench adds; cost is a place in costs.
//   costs: [[how many, currency]], what a bench craft takes.
//   tags: [tag, texts], what each mod counts as for Harvest ("fire", "life").
//   turns: [what, element, twin, texts], the mods Harvest turns into another
//     element's: those with one `twin` are the same mod. what: "Resistance", "Damage".
import { catalystTypes } from './catalyst-types.mjs'
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { CLASSES, INFLUENCES, JEWEL_KINDS, load, loadEssences, modText, sources } from './build-mod-tiers.mjs'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/craft-mods.json')

// PoE 1's jewels, one kind per base: build-mod-tiers.mjs JEWEL_KINDS (kept
// there so the tier file and this one key them the same).
export { JEWEL_KINDS }
// The Essences table's reader lives in build-mod-tiers.mjs too (the tier
// file needs it for the essence-only mods); kept exported here as before.
export { ESSENCE_COLUMN, loadEssences } from './build-mod-tiers.mjs'
// Tags the game keeps for itself: no copy shows them as a modifier's type.
const INNER_TAGS = /_herring$|^(?:resource|influence_mod|unveiled_mod|necropolis_exclusive_mod|flat_life_regen|vaal)$|_damage$/
const ELEMENTS = ['Fire', 'Cold', 'Lightning']
const DOMAINS = new Set(['item', ...Object.values(JEWEL_KINDS).map(k => k[2])])

// The mod tags the bench's "Cannot roll ... Modifiers" crafts go by, as the row's number.
const blockTags = m => (m.implicit_tags?.includes('attack') ? 1 : 0) + (m.implicit_tags?.includes('caster') ? 2 : 0)
const spawn = (m, tags) => { for (const w of m.spawn_weights ?? []) if (tags.has(w.tag)) return Number(w.weight) || 0; return 0 }

/** The mod types Harvest turns: each with "what|element|twin". "ColdResistance" and "FireResistance" are twins. */
function twins (harvest) {
  const out = new Map()
  for (const h of harvest) {
    if (h.command !== 'convert_mod') continue
    const [list, turn] = h.parameters.split(' CONVERT ')
    const what = /Resistance\b/.test(list.split(' ')[0]) ? 'Resistance' : 'Damage'
    const element = ELEMENTS.find(e => e.toLowerCase() === turn.split(' ')[0])
    for (const type of list.split(' ')) {
      const twin = type.replaceAll(element, '#').replace(/Ignite|Freeze|Shock/, '*').replace('BaseChance', 'Chance')
      const key = `${what}|${element}|${twin}`
      const had = out.get(type) ?? []
      if (!had.includes(key)) out.set(type, [...had, key])
    }
  }
  return out
}
/** The bench's mods, and the Harvest crafts, as the game's tables have them. */
export async function loadCrafts (game) {
  const [bench, mods, bases, cats, classes, crafts] = await Promise.all([
    game.table('CraftingBenchOptions', ['AddMod', 'IsDisabled', 'Cost_BaseItemTypes', 'Cost_Values', 'CraftingItemClassCategories', 'SortCategory']),
    game.table('Mods', ['Id']), game.table('BaseItemTypes', ['Name']), game.table('CraftingItemClassCategories', ['ItemClasses']), game.table('ItemClasses', ['Id']),
    game.table('HarvestCraftOptions', ['Command', 'Parameters'])
  ])
  return {
    // SortCategory: 1 the bench's prefixes, 2 its suffixes.
    bench: bench.filter(b => !b.IsDisabled && b.AddMod != null).map(b => ({
      mod: mods[b.AddMod].Id,
      side: b.SortCategory,
      classes: new Set(b.CraftingItemClassCategories.flatMap(c => cats[c].ItemClasses).map(i => classes[i].Id)),
      cost: b.Cost_BaseItemTypes.map((k, i) => [b.Cost_Values[i], bases[k].Name])
    })),
    harvest: crafts.map(h => ({ command: h.Command, parameters: h.Parameters }))
  }
}

/**
 * @param src sources(raw) of build-mod-tiers.mjs
 * @param essences [{ name, mods: { [itemClass]: modId } }] or [] when unknown
 * @param crafts loadCrafts(game), or {} when unknown
 */
export function buildCraftMods (src, essences = [], { bench = [], harvest = [] } = {}) {
  const texts = []
  const words = []
  const textIndex = new Map()
  const wordIndex = new Map()
  const types = catalystTypes('poe1')
  const costs = []
  const costId = c => { const k = JSON.stringify(c); let i = costs.findIndex(x => JSON.stringify(x) === k); if (i < 0) i = costs.push(c) - 1; return i }
  const tags = new Map()
  const turnOf = twins(harvest)
  const turns = new Map()
  const count = (text, m) => {
    types.add(text, m.implicit_tags)
    for (const t of m.implicit_tags ?? []) if (!INNER_TAGS.test(t)) (tags.get(t) ?? tags.set(t, new Set()).get(t)).add(text)
    for (const k of turnOf.get(m.type) ?? []) (turns.get(k) ?? turns.set(k, new Set()).get(k)).add(text)
  }
  const textId = t => { let i = textIndex.get(t); if (i == null) { i = texts.length; texts.push(t); textIndex.set(t, i) } return i }
  const wordId = t => { let i = wordIndex.get(t); if (i == null) { i = words.length; words.push(t); wordIndex.set(t, i) } return i }
  const replaced = id => Object.hasOwn(src.mods, `${id}New`)
  const retired = m => (m.stats ?? []).some(s => s.id.endsWith('_-2%_per_1'))
  const plain = Object.entries(src.mods).filter(([id, m]) =>
    DOMAINS.has(m.domain) && (m.generation_type === 'prefix' || m.generation_type === 'suffix') &&
    !m.is_essence_only && !/Royale/i.test(id) && !replaced(id) && !retired(m))

  const classes = {}
  const kinds = [
    ...Object.entries(CLASSES).map(([key, [cls, armour]]) => ({ key, cls, armour, base: null, domain: 'item' })),
    ...Object.entries(JEWEL_KINDS).map(([key, [cls, base, domain]]) => ({ key, cls, armour: null, base, domain }))
  // Ward bases last (they came after the jewels), so the others' text and
  // word numbers stay as they were.
  ].sort((a, b) => Number(a.armour === 'ward_armour') - Number(b.armour === 'ward_armour'))
  for (const { key, cls, armour, base, domain } of kinds) {
    const tagSets = []
    for (const b of Object.values(src.base_items)) {
      if (b.item_class !== cls || b.release_state !== 'released' || b.domain !== domain) continue
      if (armour && !b.tags.includes(armour)) continue
      if (base && b.name !== base) continue
      const k = [...b.tags].sort().join(',')
      const same = tagSets.find(t => t.k === k)
      if (same) same.names.push(b.name)
      else tagSets.push({ k, names: [b.name], tags: new Set([...b.tags, cls.toLowerCase().replace(/ /g, '_')]) })
    }
    // The mods bases with these tags roll, and the game's own rows of them. `most`: of the weights each has it with.
    const rows = (most, sets) => {
      const rolled = []
      for (const [id, m] of plain) {
        if (m.domain !== domain) continue
        const weight = most(sets.map(t => spawn(m, t.tags)))
        if (weight <= 0) continue
        const text = modText(src, m.stats ?? [], m.grants_effects)
        if (!text) continue
        rolled.push({ id, m, weight, text })
      }
      // Tiers: rank by level within the mod type and side, highest first.
      const ladders = new Map()
      for (const r of rolled) {
        const k = `${r.m.generation_type}|${r.m.type ?? r.id}`
        const list = ladders.get(k) ?? []
        list.push(r)
        ladders.set(k, list)
      }
      const tierOf = new Map()
      for (const list of ladders.values()) {
        const levels = [...new Set(list.map(r => r.m.required_level || 1))].sort((a, b) => b - a)
        for (const r of list) tierOf.set(r, [levels.indexOf(r.m.required_level || 1) + 1, levels.length])
      }
      const list = rolled.map(r => {
        const [tier, tiers] = tierOf.get(r)
        count(textId(r.text), r.m)
        return [r.m, r.m.generation_type === 'prefix' ? 1 : 2, wordId((r.m.groups ?? []).join('+')), r.m.required_level || 1, textId(r.text), wordId(r.m.name || ''), r.weight, tier, tiers, ...(blockTags(r.m) ? [0, blockTags(r.m)] : [])]
      })
      // Prefixes first, then by family and level: a stable, readable file.
      list.sort((a, b) => a[1] - b[1] || words[a[2]].localeCompare(words[b[2]]) || a[3] - b[3])
      return { mods: list.map(r => r.slice(1)), of: list.map(r => r[0]) }
    }
    const { mods, of } = rows(sets => Math.max(0, ...sets), tagSets)
    const bases = tagSets.map(t => [t.names.sort(), of.flatMap((m, i) => { const w = spawn(m, t.tags); return w === mods[i][5] ? [] : [[i, w]] })])
      .filter(b => b[1].length).sort((a, b) => a[0][0].localeCompare(b[0][0]))
    const influence = {}
    for (const [suffix, name] of Object.entries(INFLUENCES)) {
      // An influenced item gains its class's influence tag ("2h_sword_shaper"); the elevated tiers don't roll on it.
      const tag = domain === 'item' && src.item_classes[cls]?.influence_tags?.find(t => t.endsWith(`_${suffix}`))
      if (tag) influence[name] = rows(sets => sets[0], [{ tags: new Set([tag]) }]).mods
    }
    const essence = []
    for (const e of essences) {
      const id = e.mods[cls]
      const m = id && src.mods[id]
      if (!m) continue
      const text = modText(src, m.stats ?? [], m.grants_effects)
      if (!text) continue
      count(textId(text), m)
      essence.push([m.generation_type === 'prefix' ? 1 : 2, wordId((m.groups ?? []).join('+')), m.required_level || 1, textId(text), wordId(e.name)])
    }
    classes[key] = { cls, tag: armour ? `${armour}_armour` : '', mods, essence, desecrated: [], ...(bases.length ? { bases } : {}), ...(Object.keys(influence).length ? { influence } : {}) }
  }
  // The bench's: a ladder is one wording on one side, the highest first.
  const benches = {}
  for (const cls of new Set(Object.values(classes).map(c => c.cls))) {
    const crafts = []
    for (const b of bench) {
      const m = b.classes.has(cls) && src.mods[b.mod]
      const text = m && modText(src, m.stats ?? [], m.grants_effects)
      if (!text) continue
      count(textId(text), m)
      const groups = (m.groups ?? []).join('+')
      crafts.push({ m, text, side: b.side, cost: costId(b.cost), family: wordId(groups), ladder: `${b.side}|${groups}|${text.replace(/\(?-?[\d.]+(?:--?[\d.]+\))?/g, '#')}`, level: m.required_level || 1 })
    }
    benches[cls] = crafts.map(r => {
      const levels = [...new Set(crafts.filter(x => x.ladder === r.ladder).map(x => x.level))].sort((a, b) => b - a)
      return [r.side, r.family, r.level, textId(r.text), wordId(r.m.name || ''), levels.indexOf(r.level) + 1, levels.length, blockTags(r.m), r.cost]
    }).sort((a, b) => a[0] - b[0] || words[a[1]].localeCompare(words[b[1]]) || a[2] - b[2])
  }
  const list = s => [...s].sort((a, b) => a - b)
  return {
    texts,
    words,
    types: types.list(),
    costs,
    tags: [...tags].map(([t, l]) => [t, list(l)]).sort((a, b) => a[0].localeCompare(b[0])),
    turns: [...turns].map(([k, l]) => [...k.split('|'), list(l)]).sort((a, b) => a.slice(0, 3).join().localeCompare(b.slice(0, 3).join())),
    bench: benches,
    classes
  }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const dir = process.argv.slice(2).find(a => !a.startsWith('--'))
  let essences = []
  let version = ''
  let crafts
  if (!dir) {
    const { openGame } = await import('../../scripts/game-data/game-data.mjs')
    const game = await openGame('poe1')
    version = game.version
    essences = await loadEssences(game)
    crafts = await loadCrafts(game)
  }
  const built = buildCraftMods(sources(await load(dir)), essences, crafts)
  const rows = Object.values(built.classes).reduce((n, c) => n + c.mods.length, 0)
  if (rows < 5000) throw new Error(`only ${rows} mod rows: the game data changed shape?`)
  const previous = existsSync(OUT) ? JSON.parse(readFileSync(OUT, 'utf8')) : null
  if (previous) {
    const before = Object.values(previous.classes).reduce((n, c) => n + c.mods.length, 0)
    console.log(`mod rows: ${before} -> ${rows}`)
  }
  const out = JSON.stringify({ v: 1, source: dir ? `files in ${dir}` : `game files ${version} (scripts/game-data)`, built: new Date().toISOString().slice(0, 10), ...built })
  writeFileSync(OUT, out)
  const ess = Object.values(built.classes).reduce((n, c) => n + c.essence.length, 0)
  const crafted = Object.values(built.bench).reduce((n, b) => n + b.length, 0)
  if (crafts && (crafted < 1500 || built.turns.length < 100)) throw new Error(`only ${crafted} bench rows, ${built.turns.length} mods Harvest turns`)
  console.log(`${rows} mod rows, ${ess} essence rows, ${crafted} bench rows, ${built.texts.length} texts, ${out.length} bytes -> ${OUT}`)
}
