// PoE 2's tables joined into bases, item classes, runes, mods and stat
// descriptions, so renderer/scripts/refresh-poe2-data.mjs
// builds stats.ndjson and items.ndjson from the game itself. Only the fields
// that build reads are filled.
//
//   const src = await poe2Sources(await openGame('poe2'), STAT_FILES)
//   src.baseItems['Metadata/Items/Armours/BodyArmours/FourBodyStr1'] ->
//     { name: 'Rusted Cuirass', item_class: 'Body Armour', tags: [...], inventory_width: 2,
//       inventory_height: 3, properties: { armour: { min: 45, max: 45 } }, release_state: 'released',
//       requirements: { level: 1, strength: 7, dexterity: 0, intelligence: 0 }, implicits: [] }
//   src.augments['Metadata/Items/SoulCores/AmanamusGaze'].categories['Body Armour'] ->
//     { stats: [{ id }], stat_text: ['+2 to [Armour] per 1 [Spirit]'] }
import { parseStatDescriptions } from './stat-descriptions.mjs'
import { wordings } from './stat-text.mjs'

// Mods.Domain / GenerationType numbers the build reads (area mods' stats are
// waystone mods). Learned by joining PoE 2's mods with RePoE's on Id (0.5).
const DOMAIN = { 1: 'item', 2: 'flask', 3: 'monster', 4: 'chest', 5: 'strongbox', 6: 'area' }
const GENERATION = { 1: 'prefix', 2: 'suffix', 3: 'unique', 5: 'corrupted' }

/**
 * @param game openGame('poe2')
 * @param statFiles the stat description files to read, by name ("stat_descriptions")
 */
export async function poe2Sources (game, statFiles) {
  if (game.game !== 'poe2') throw new Error('poe2Sources: PoE 2 only')
  const [mods, stats, tags, bases, classes, categories, armours, cores, coreStats, coreCats, attrReqs, weapons] = await Promise.all([
    game.table('Mods', ['Id', 'Domain', 'GenerationType', 'SpawnWeight_Tags', 'SpawnWeight_Values', ...[1, 2, 3, 4, 5, 6, 7, 8].flatMap(k => [`Stat${k}`, `Stat${k}Value`])]),
    game.table('Stats', ['Id']),
    game.table('Tags', ['Id']),
    game.table('BaseItemTypes', ['Id', 'Name', 'ItemClass', 'Width', 'Height', 'Tags', 'InheritsFrom', 'DropLevel', 'ModDomain', 'Implicit_Mods']),
    game.table('ItemClasses', ['Id', 'ItemClassCategory']),
    game.table('ItemClassCategories', ['Id']),
    game.table('ArmourTypes', ['BaseItemType', 'Armour', 'Evasion', 'EnergyShield']),
    game.table('SoulCores', ['BaseItemType']),
    game.table('SoulCoreStats', ['SoulCore', 'StatCategory', 'Stats', 'StatsValues']),
    game.table('SoulCoreStatCategories', ['Id']),
    game.table('AttributeRequirements', ['BaseItemType', 'ReqStr', 'ReqDex', 'ReqInt']),
    game.table('WeaponTypes', ['BaseItemType', 'CritChance', 'Speed', 'DamageMin', 'DamageMax'])
  ])

  const translations = await poe2StatFiles(game, statFiles)

  // A mod's text as the item shows it, "(min-max)" for a roll range. A
  // wording the reader can't handle (a new handler) leaves the mod without
  // text, counted below; RePoE's export has text for the same mods.
  const text = wordings([translations.stat_descriptions])
  const noText = []
  const outMods = {}
  for (const m of mods) {
    const modStats = []
    for (let k = 1; k <= 8; k++) {
      if (m[`Stat${k}`] == null) continue
      const [min, max] = m[`Stat${k}Value`] ?? [0, 0]
      modStats.push({ id: stats[m[`Stat${k}`]].Id, min, max })
    }
    let lines
    try { lines = text.lines(Object.fromEntries(modStats.map(st => [st.id, [st.min, st.max]])), { fileOrder: true }) } catch { noText.push(m.Id) }
    outMods[m.Id] = {
      domain: DOMAIN[m.Domain] ?? `other_${m.Domain}`,
      generation_type: GENERATION[m.GenerationType] ?? `other_${m.GenerationType}`,
      stats: modStats,
      spawn_weights: (m.SpawnWeight_Tags ?? []).map((k, i) => ({ tag: tags[k].Id, weight: m.SpawnWeight_Values[i] })),
      ...(lines?.length ? { text: lines.join('\n') } : {})
    }
  }
  if (noText.length) console.warn(`PoE 2 game files: ${noText.length} mods have a stat wording the reader can't write (scripts/game-data/stat-text.mjs HANDLERS): ${noText.slice(0, 10).join(' ')}`)
  // Vaal Orb outcomes (corruption.json) are read by their text: none may go missing.
  const lostCorrupt = noText.filter(id => outMods[id].generation_type === 'corrupted' && outMods[id].domain === 'item')
  if (lostCorrupt.length) throw new Error(`PoE 2 game files: corrupted mods with no text: ${lostCorrupt.join(' ')}: add their handlers to stat-text.mjs`)

  // A base's tags: its own, then every tag its item files inherit, less any "remove_tag".
  const inherited = new Map()
  async function itTags (p) {
    if (!p) return []
    if (inherited.has(p)) return inherited.get(p)
    const job = (async () => {
      let text
      try { text = await game.text(`${p}.it`) } catch (e) { if (e?.name === 'NoFileInfoError') return []; throw e }
      const parent = /^extends\s+"([^"]+)"/m.exec(text)?.[1]
      const own = [...text.matchAll(/^\s*tag\s*=\s*"([^"]+)"/gm)].map(m => m[1])
      const removed = new Set([...text.matchAll(/^\s*remove_tag\s*=\s*"([^"]+)"/gm)].map(m => m[1]))
      const parentTags = parent && parent !== 'nothing' ? await itTags(parent) : []
      return [...own, ...parentTags.filter(t => !removed.has(t))]
    })()
    inherited.set(p, job)
    return job
  }
  const armourOf = new Map(armours.map(a => [a.BaseItemType, a]))
  const attrOf = new Map(attrReqs.map(a => [a.BaseItemType, a]))
  const weaponOf = new Map(weapons.map(w => [w.BaseItemType, w]))
  const range = v => ({ min: v, max: v })
  const baseItems = {}
  for (const b of bases) {
    // Placeholders ("[DNT] ...") stay: the trade site lists a few, and only
    // what it lists becomes an item line.
    if (!b.Name) continue
    const a = armourOf.get(b._index)
    const properties = {}
    if (a?.Armour) properties.armour = range(a.Armour)
    if (a?.Evasion) properties.evasion = range(a.Evasion)
    if (a?.EnergyShield) properties.energy_shield = range(a.EnergyShield)
    // A weapon's, as RePoE names them: attack time in ms, crit in hundredths of a %.
    const w = weaponOf.get(b._index)
    if (w) Object.assign(properties, { physical_damage_min: w.DamageMin, physical_damage_max: w.DamageMax, attack_time: w.Speed, critical_strike_chance: w.CritChance })
    baseItems[b.Id] = {
      name: b.Name,
      item_class: classes[b.ItemClass]?.Id ?? '',
      tags: [...new Set([...(b.Tags ?? []).map(k => tags[k].Id), ...await itTags(b.InheritsFrom)])],
      inventory_width: b.Width,
      inventory_height: b.Height,
      drop_level: b.DropLevel,
      domain: DOMAIN[b.ModDomain] ?? `other_${b.ModDomain}`,
      properties,
      release_state: 'released',
      // As RePoE words them: a base needs the level it drops at (the game's
      // tooltip on a white base says so), and its attributes from AttributeRequirements.
      requirements: { level: b.DropLevel, strength: attrOf.get(b._index)?.ReqStr ?? 0, dexterity: attrOf.get(b._index)?.ReqDex ?? 0, intelligence: attrOf.get(b._index)?.ReqInt ?? 0 },
      implicits: (b.Implicit_Mods ?? []).map(k => mods[k].Id)
    }
  }

  const itemClasses = {}
  for (const c of classes) {
    const cat = categories[c.ItemClassCategory]?.Id
    itemClasses[c.Id] = cat ? { category_id: cat } : {}
  }

  // Runes, soul cores and talismans: their lines per kind of item, worded
  // as the item shows them.
  const augments = {}
  for (const c of cores) augments[bases[c.BaseItemType].Id] = { categories: {} }
  for (const s of coreStats) {
    const base = bases[cores[s.SoulCore].BaseItemType]
    const cat = coreCats[s.StatCategory]
    const ids = (s.Stats ?? []).map(k => stats[k].Id)
    const values = Object.fromEntries(ids.map((id, i) => [id, s.StatsValues[i]]))
    augments[base.Id].categories[cat.Id] = { stats: ids.map(id => ({ id })), stat_text: text.lines(values) }
  }

  // Waystone mods are found by these names: a patch that renumbers them must stop the build, not drop them quietly.
  if (!Object.entries(outMods).some(([id, m]) => id.startsWith('Map') && m.domain === 'area' && m.generation_type === 'prefix')) throw new Error('PoE 2 game files: no area prefix mods (Mods.Domain/GenerationType renumbered?): map them in poe2-sources.mjs')

  // Kinds of item in name order, as RePoE lists them (the lines' order in items.ndjson).
  for (const a of Object.values(augments)) a.categories = Object.fromEntries(Object.entries(a.categories).sort(([x], [y]) => x < y ? -1 : x > y ? 1 : 0))

  return { statFiles: translations, baseItems, itemClasses, augments, mods: outMods }
}

/**
 * The stat description files asked for that the game has, parsed. These are
 * text files, so they read even when our layouts don't match
 * a patched table yet (refresh-poe2-data.mjs --stats-only on launch day).
 */
export async function poe2StatFiles (game, statFiles) {
  const translations = {}
  for (const n of statFiles) {
    let text
    try { text = await game.text(`data/statdescriptions/${n}.csd`) } catch (e) { if (e?.name === 'NoFileInfoError') continue; throw e }
    // A gem_quality wording is a gem's quality line only: no stat line takes it.
    const parsed = parseStatDescriptions(text)
    const entries = parsed.map(t => ({ ...t, English: t.English.filter(e => !e.gem_quality) }))
    // Keep the file's no_description list (wordings() reads it across files).
    Object.defineProperty(entries, 'hidden', { value: parsed.hidden, enumerable: false })
    translations[n] = entries
  }
  if (!translations.stat_descriptions?.length) throw new Error('PoE 2 game files have no stat_descriptions')
  return translations
}

/**
 * The names a stat's number stands for, by the handler that writes them: { [handler]: { [number]: name } }.
 * Headhunter's corruption lines ("When stealing Increased Area of Effect, instead ...") name a rare monster's modifier.
 */
export async function poe2NamedNumbers (game) {
  const [indexed, named] = await Promise.all([game.table('IndexableMonsterMods', ['Index', 'Mod']), game.table('ArchnemesisMods', ['Mod', 'Name'])])
  const nameOf = new Map(named.map(m => [m.Mod, m.Name]))
  const names = Object.fromEntries(indexed.map(m => [m.Index, nameOf.get(m.Mod)]))
  if (!indexed.length || Object.values(names).some(n => !n)) throw new Error('PoE 2 game files: IndexableMonsterMods has a modifier with no name in ArchnemesisMods')
  return { headhunter_indexable_monster_mod_name: names }
}

/**
 * Opens PoE 2's files and reads them, for a build script. The reader's
 * packages load here, so a test can import this file without them.
 */
export async function openPoe2Sources (statFiles = ['stat_descriptions']) {
  const { openGame } = await import('./game-data.mjs')
  const game = await openGame('poe2')
  return { version: game.version, ...await poe2Sources(game, statFiles) }
}
