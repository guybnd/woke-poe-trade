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
const DOMAINS = new Set(['item', ...Object.values(JEWEL_KINDS).map(k => k[2])])

// The mod tags the bench's "Cannot roll ... Modifiers" crafts go by, as the row's number.
const blockTags = m => (m.implicit_tags?.includes('attack') ? 1 : 0) + (m.implicit_tags?.includes('caster') ? 2 : 0)
const spawn = (m, tags) => { for (const w of m.spawn_weights ?? []) if (tags.has(w.tag)) return Number(w.weight) || 0; return 0 }

/**
 * @param src sources(raw) of build-mod-tiers.mjs
 * @param essences [{ name, mods: { [itemClass]: modId } }] or [] when unknown
 */
export function buildCraftMods (src, essences = []) {
  const texts = []
  const words = []
  const textIndex = new Map()
  const wordIndex = new Map()
  const types = catalystTypes('poe1')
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
        types.add(textId(r.text), r.m.implicit_tags)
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
      types.add(textId(text), m.implicit_tags)
      essence.push([m.generation_type === 'prefix' ? 1 : 2, wordId((m.groups ?? []).join('+')), m.required_level || 1, textId(text), wordId(e.name)])
    }
    classes[key] = { cls, tag: armour ? `${armour}_armour` : '', mods, essence, desecrated: [], ...(bases.length ? { bases } : {}), ...(Object.keys(influence).length ? { influence } : {}) }
  }
  return { texts, words, types: types.list(), classes }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const dir = process.argv.slice(2).find(a => !a.startsWith('--'))
  let essences = []
  let version = ''
  if (!dir) {
    const { openGame } = await import('../../scripts/game-data/game-data.mjs')
    const game = await openGame('poe1')
    version = game.version
    essences = await loadEssences(game)
  }
  const built = buildCraftMods(sources(await load(dir)), essences)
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
  console.log(`${rows} mod rows, ${ess} essence rows, ${built.texts.length} texts, ${out.length} bytes -> ${OUT}`)
}
