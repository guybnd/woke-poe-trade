// The game's tables joined into the shape RePoE's JSON has (mods.json,
// base_items.json, stat_translations.json, gems.json, item_classes.json), so
// a data build written against RePoE reads our own extraction unchanged.
// Only the fields our builds use are filled.
//
//   const raw = await gameSources(await openGame('poe1'))
//   raw.mods.Strength1 -> { domain: 'item', generation_type: 'suffix', groups: ['Strength'],
//     required_level: 1, stats: [{ id, min, max }], implicit_tags: ['attribute'],
//     spawn_weights: [{ tag, weight }], ... }
import { parseStatDescriptions } from './stat-descriptions.mjs'

// Mods.Domain and Mods.GenerationType numbers, by RePoE's names. Learned by
// joining every one of the 41,336 PoE 1 mods with RePoE on Id (3.30): each
// number maps to one name. A number not listed here stops the build.
const DOMAIN = { 1: 'item', 2: 'flask', 3: 'monster', 4: 'chest', 5: 'area', 7: 'templar_relic', 9: 'crafted', 10: 'jewel', 11: 'atlas', 12: 'leaguestone', 13: 'abyss_jewel', 14: 'map_device', 15: 'dummy', 16: 'delve', 17: 'delve_area', 18: 'synthesis_a', 19: 'synthesis_globals', 20: 'synthesis_bonus', 21: 'affliction_jewel', 22: 'heist_area', 23: 'heist_npc', 24: 'heist_trinket', 25: 'watchstone', 26: 'veiled', 27: 'expedition_relic', 28: 'unveiled', 29: 'primordial_altar', 30: 'sentinel', 31: 'memory_lines', 32: 'sanctum_relic', 33: 'crucible_remnant', 34: 'tincture', 35: 'affliction_charm', 36: 'necropolis_monster', 37: 'map_relic', 38: 'brequel_graft', 39: 'deepwater_chart', 40: 'deepwater_border', 41: 'mercenary', 42: 'ducat_crafted', 43: 'harvest_tree', 44: 'legion_monolith' }
const GENERATION = { 1: 'prefix', 2: 'suffix', 3: 'unique', 4: 'nemesis', 5: 'corrupted', 6: 'bloodlines', 7: 'torment', 8: 'tempest', 9: 'talisman', 10: 'enchantment', 11: 'essence', 13: 'bestiary', 14: 'delve_area', 15: 'synthesis_a', 16: 'synthesis_globals', 17: 'synthesis_bonus', 18: 'blight', 19: 'blight_tower', 20: 'monster_affliction', 21: 'flask_enchantment_enkindling', 22: 'flask_enchantment_instilling', 23: 'expedition_logbook', 24: 'scourge_benefit', 25: 'scourge_detriment', 26: 'scourge_gimmick', 28: 'searing_exarch_implicit', 29: 'eater_of_worlds_implicit', 31: 'crucible_tree', 32: 'crucible_tree_mutation', 33: 'azmeri_empowered_monster', 34: 'necropolis_monster', 35: 'necropolis_devoted_monster', 36: 'memory_altar', 37: 'deepwater_voyage_planner' }

// A number a patch added reads as "unknown_<n>", with a warning: monster or
// area kinds don't matter to the builds. One on an item affix stops the build
// (checked after the join).
const warned = new Set()
const named = (table, n, what) => {
  const name = table[n]
  if (name != null) return name
  if (!warned.has(`${what}${n}`)) { warned.add(`${what}${n}`); console.warn(`game data: unknown ${what} number ${n}: map it in game-sources.mjs`) }
  return `unknown_${n}`
}

/** PoE 1 only for now. @param game openGame('poe1') */
export async function gameSources (game) {
  if (game.game !== 'poe1') throw new Error('gameSources: PoE 1 only so far')
  const [mods, stats, tags, families, modTypes, perLevel, effects, skillGems, gemEffects, bases, classes, influenceTags, statText] = await Promise.all([
    game.table('Mods'),
    game.table('Stats', ['Id']),
    game.table('Tags', ['Id']),
    game.table('ModFamily', ['Id']),
    game.table('ModType', ['Name']),
    game.table('GrantedEffectsPerLevel', ['GrantedEffect', 'Level']),
    game.table('GrantedEffects', ['Id', 'IsSupport']),
    game.table('SkillGems', ['BaseItemTypesKey', 'GemVariants', 'GemColour']),
    game.table('GemEffects', ['Name', 'GrantedEffect']),
    game.table('BaseItemTypes', ['Id', 'Name', 'ItemClassesKey', 'TagsKeys', 'ModDomain', 'InheritsFrom']),
    game.table('ItemClasses', ['Id']),
    game.table('InfluenceTags', ['ItemClass', 'Tag']),
    game.text('Metadata/StatDescriptions/stat_descriptions.csd')
  ])

  const outMods = {}
  for (const m of mods) {
    const modStats = []
    for (let k = 1; k <= 8; k++) {
      const key = m[`StatsKey${k}`]
      if (key == null) continue
      modStats.push({ id: stats[key].Id, min: m[`Stat${k}Min`], max: m[`Stat${k}Max`] })
    }
    outMods[m.Id] = {
      domain: named(DOMAIN, m.Domain, 'mod domain'),
      generation_type: named(GENERATION, m.GenerationType, 'mod generation type'),
      groups: (m.Families ?? []).map(k => families[k].Id),
      required_level: m.Level,
      name: m.Name,
      type: m.ModTypeKey != null ? modTypes[m.ModTypeKey].Name : undefined,
      is_essence_only: Boolean(m.IsEssenceOnlyModifier),
      stats: modStats,
      // The tags Alt shows on a mod ("Attack, Critical"), as RePoE names them.
      implicit_tags: (m.ImplicitTagsKeys ?? []).map(k => tags[k].Id),
      spawn_weights: (m.SpawnWeight_TagsKeys ?? []).map((k, i) => ({ tag: tags[k].Id, weight: m.SpawnWeight_Values[i] })),
      grants_effects: (m.GrantedEffectsPerLevelKeys ?? []).map(k => ({ granted_effect_id: effects[perLevel[k].GrantedEffect].Id, level: perLevel[k].Level }))
    }
  }

  // The skills gems grant, by their gem's name. A gem's variants (GemEffects)
  // each grant an effect; a transfigured variant has its own name, the plain
  // one goes by the gem's base name. Skills no gem grants (a mod's triggered
  // Spectral Wolf) are left out, as the game shows no "Grants" line for them.
  const gemName = new Map()
  for (const g of skillGems) {
    for (const v of g.GemVariants ?? []) {
      const ge = gemEffects[v]
      if (ge?.GrantedEffect != null && !gemName.has(ge.GrantedEffect)) gemName.set(ge.GrantedEffect, ge.Name || bases[g.BaseItemTypesKey].Name)
    }
  }
  const gems = {}
  effects.forEach((e, i) => {
    const display = gemName.get(i)
    if (display) gems[e.Id] = { display_name: display, is_support: Boolean(e.IsSupport) }
  })

  // A base's tags: its own, then every tag its item files inherit
  // ("helmet" from AbstractHelmet.it, "armour" from AbstractArmour.it, ...).
  const inherited = new Map()
  async function itTags (p) {
    if (!p) return []
    if (inherited.has(p)) return inherited.get(p)
    const job = (async () => {
      let text
      // Only "no such file" means no tags; a failed download must stop the build.
      try { text = await game.text(`${p}.it`) } catch (e) { if (e?.name === 'NoFileInfoError') return []; throw e }
      const parent = /^extends\s+"([^"]+)"/m.exec(text)?.[1]
      const own = [...text.matchAll(/^\s*tag\s*=\s*"([^"]+)"/gm)].map(m => m[1])
      // "remove_tag" drops a tag the parents gave (a fishing rod isn't a "weapon").
      const removed = new Set([...text.matchAll(/^\s*remove_tag\s*=\s*"([^"]+)"/gm)].map(m => m[1]))
      const inheritedTags = parent && parent !== 'nothing' ? await itTags(parent) : []
      return [...own, ...inheritedTags.filter(t => !removed.has(t))]
    })()
    inherited.set(p, job)
    return job
  }
  const baseTags = await Promise.all(bases.map(async b => [...new Set([...(b.TagsKeys ?? []).map(k => tags[k].Id), ...await itTags(b.InheritsFrom)])]))

  // The game files don't say which bases are released. Placeholders ("[DNT]",
  // "[UNUSED]") and dev bases are left out; the rest count as released (the
  // mod tier build gives the same result either way on 3.30).
  const baseItems = {}
  for (const [i, b] of bases.entries()) {
    if (/^\[/.test(b.Name ?? '') || /(Dev|Temp)$/.test(b.Id)) continue
    baseItems[b.Id] = {
      name: b.Name,
      item_class: classes[b.ItemClassesKey]?.Id,
      tags: baseTags[i],
      domain: DOMAIN[b.ModDomain] ?? 'item',
      release_state: 'released'
    }
  }

  const itemClasses = {}
  for (const c of classes) itemClasses[c.Id] = { influence_tags: [] }
  for (const t of influenceTags) itemClasses[classes[t.ItemClass].Id]?.influence_tags.push(tags[t.Tag].Id)

  // A gear affix of a kind we can't name would land in the wrong ladder: stop.
  const GEAR = new Set(['item', 'crafted', 'unveiled', 'delve'])
  for (const [id, m] of Object.entries(outMods)) {
    if (m.domain.startsWith('unknown_') && /^(prefix|suffix)$/.test(m.generation_type)) throw new Error(`game data: ${id} has an unknown mod domain: map it in game-sources.mjs`)
    if (GEAR.has(m.domain) && m.generation_type.startsWith('unknown_')) throw new Error(`game data: ${id} has an unknown generation type: map it in game-sources.mjs`)
  }

  // A gem_quality wording is only a gem's quality line ("+# to Quality of
  // Skills"): RePoE's stat_translations never had them, and a mod must not
  // take one.
  const translations = parseStatDescriptions(statText).map(t => ({ ...t, English: t.English.filter(e => !e.gem_quality) }))
  return { mods: outMods, base_items: baseItems, gems, item_classes: itemClasses, stat_translations: translations }
}
