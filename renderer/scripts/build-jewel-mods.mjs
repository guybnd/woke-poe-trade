// Builds public/data/jewel-mods.json: every prefix and suffix that can roll on
// each PoE 1 rare jewel base (Crimson, Viridian, Cobalt and the four Abyss
// jewels), for the Jewel searcher's Rare jewels tab (web/woke/megalo/rare).
//
// Same shape as craft-mods.json (build-craft-mods.mjs), so the Craft tool's
// reader (web/woke/craft/pool.ts ModPool) serves it. PoE 2's jewels already
// sit in public/data/poe2/mod-tiers.json (Ruby, Emerald, Sapphire, Diamond and
// their Time-Lost kinds).
//
//   npm run jewel-mods            (game files from GGG's patch servers)
//   npm run jewel-mods -- <dir>   (RePoE-shaped mods/base_items/stat_translations/
//                                  gems/item_classes .json in <dir>)
//
// classes[kind] ("Crimson_Jewel", "Murderous_Eye_Jewel"):
//   cls: the game's item class ("Jewel", "AbyssJewel"); tag: "".
//   mods: [gen, family, level, text, name, weight, tier, tiers] as in craft-mods.json.
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { load, modText, sources } from './build-mod-tiers.mjs'

const OUT = join(dirname(fileURLToPath(import.meta.url)), '../public/data/jewel-mods.json')

// The app's kind -> [item class, base name].
export const JEWEL_KINDS = {
  Crimson_Jewel: ['Jewel', 'Crimson Jewel'],
  Viridian_Jewel: ['Jewel', 'Viridian Jewel'],
  Cobalt_Jewel: ['Jewel', 'Cobalt Jewel'],
  Murderous_Eye_Jewel: ['AbyssJewel', 'Murderous Eye Jewel'],
  Searching_Eye_Jewel: ['AbyssJewel', 'Searching Eye Jewel'],
  Hypnotic_Eye_Jewel: ['AbyssJewel', 'Hypnotic Eye Jewel'],
  Ghastly_Eye_Jewel: ['AbyssJewel', 'Ghastly Eye Jewel']
}
const DOMAINS = new Set(['jewel', 'abyss_jewel'])

const spawn = (m, tags) => { for (const w of m.spawn_weights ?? []) if (tags.has(w.tag)) return Number(w.weight) || 0; return 0 }

/** @param src sources(raw) of build-mod-tiers.mjs */
export function buildJewelMods (src) {
  const texts = []
  const words = []
  const textIndex = new Map()
  const wordIndex = new Map()
  const textId = t => { let i = textIndex.get(t); if (i == null) { i = texts.length; texts.push(t); textIndex.set(t, i) } return i }
  const wordId = t => { let i = wordIndex.get(t); if (i == null) { i = words.length; words.push(t); wordIndex.set(t, i) } return i }
  const replaced = id => Object.hasOwn(src.mods, `${id}New`)
  const plain = Object.entries(src.mods).filter(([id, m]) =>
    DOMAINS.has(m.domain) && (m.generation_type === 'prefix' || m.generation_type === 'suffix') &&
    !m.is_essence_only && !/Royale/i.test(id) && !replaced(id))

  const classes = {}
  const missing = []
  for (const [kind, [cls, name]] of Object.entries(JEWEL_KINDS)) {
    const base = Object.values(src.base_items).find(b => b.item_class === cls && b.name === name && b.release_state === 'released')
    if (!base) { missing.push(kind); continue }
    const tags = new Set([...base.tags, 'default'])
    // Abyss mods roll only on Abyss jewels, jewel mods only on the others.
    const domain = cls === 'AbyssJewel' ? 'abyss_jewel' : 'jewel'
    const rolled = []
    for (const [id, m] of plain) {
      if (m.domain !== domain) continue
      const weight = spawn(m, tags)
      if (weight <= 0) continue
      const text = modText(src, m.stats ?? [], m.grants_effects)
      if (!text) continue
      rolled.push({ id, m, weight, text })
    }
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
    const mods = rolled.map(r => {
      const [tier, tiers] = tierOf.get(r)
      return [r.m.generation_type === 'prefix' ? 1 : 2, wordId((r.m.groups ?? []).join('+')), r.m.required_level || 1, textId(r.text), wordId(r.m.name || ''), r.weight, tier, tiers]
    })
    mods.sort((a, b) => a[0] - b[0] || words[a[1]].localeCompare(words[b[1]]) || a[2] - b[2])
    classes[kind] = { cls, tag: '', mods, essence: [], desecrated: [] }
  }
  return { texts, words, classes, missing }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const dir = process.argv.slice(2).find(a => !a.startsWith('--'))
  let version = ''
  if (!dir) {
    const { openGame } = await import('../../scripts/game-data/game-data.mjs')
    version = (await openGame('poe1')).version
  }
  const { missing, ...built } = buildJewelMods(sources(await load(dir)))
  if (missing.length) throw new Error(`no base for ${missing.join(', ')}: has a base or item class been renamed?`)
  const counts = Object.entries(built.classes).map(([k, c]) => `${k} ${c.mods.length}`)
  if (Object.values(built.classes).some(c => c.mods.length < 20)) throw new Error(`too few mods: ${counts.join(', ')}`)
  const previous = existsSync(OUT) ? JSON.parse(readFileSync(OUT, 'utf8')) : null
  if (previous) console.log(`texts: ${previous.texts.length} -> ${built.texts.length}`)
  const out = JSON.stringify({ v: 1, source: dir ? `files in ${dir}` : `game files ${version} (scripts/game-data)`, built: new Date().toISOString().slice(0, 10), ...built })
  writeFileSync(OUT, out)
  console.log(`${counts.join(', ')}; ${built.texts.length} texts, ${out.length} bytes -> ${OUT}`)
}
