// Builds public/data/mod-tiers.json: every prefix and suffix that can roll on
// each kind of gear, with its tier family, level and value ranges, from the
// game's own data files (our extraction, scripts/game-data). The build window's
// tooltips use it to give a PoB or character item's mods their tier and roll,
// as the trade site does for listings.
//
//   npm run mod-tiers                  (reads the game files from GGG's patch servers)
//   npm run mod-tiers -- <dir>         (reads mods/base_items/stat_translations/
//                                       gems/item_classes .json from <dir>: a
//                                       scripts/game-data/dump.mjs folder, or RePoE's files)
//
// Sections, as the file had them when it came from poedb (until 2026-12):
//   classes: plain mods; more: Jun's (veiled:), the six influences
//   (shaper:, elder:, crusader:, redeemer:, hunter:, warlord:, Maven tiers
//   included), Delve (delve:) and Temple (incursion:). Since 2026-12 also the
//   mods only an Essence adds (essence:, from the game's Essences table) and
//   PoE 1's rare jewels (Jewels_Crimson ... Abyss_Jewels_Ghastly, as the Craft
//   tool's craft-mods.json keys them).
// RePoE doesn't say which gear the fossil-only Delve mods and the Temple mods
// roll on, so those rows are carried over from the file as it was. Each run
// prints what changed against the previous file and stops if plain tiers went
// missing (pass --accept to write anyway).
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/mod-tiers.json')
const FILES = ['mods', 'base_items', 'stat_translations', 'gems', 'item_classes']

const ARMOUR = ['str', 'dex', 'int', 'str_dex', 'str_int', 'dex_int']
// The app's class key -> [RePoE item class, armour tag the bases must have].
export const CLASSES = {
  ...Object.fromEntries([['Helmets', 'Helmet'], ['Gloves', 'Gloves'], ['Boots', 'Boots'], ['Shields', 'Shield']].flatMap(([k, c]) => ARMOUR.map(a => [`${k}_${a}`, [c, `${a}_armour`]]))),
  ...Object.fromEntries([...ARMOUR, 'str_dex_int'].map(a => [`Body_Armours_${a}`, ['Body Armour', `${a}_armour`]])),
  Rings: ['Ring'],
  Amulets: ['Amulet'],
  Belts: ['Belt'],
  Quivers: ['Quiver'],
  One_Hand_Swords: ['One Hand Sword'],
  Thrusting_One_Hand_Swords: ['Thrusting One Hand Sword'],
  One_Hand_Axes: ['One Hand Axe'],
  One_Hand_Maces: ['One Hand Mace'],
  Sceptres: ['Sceptre'],
  Daggers: ['Dagger'],
  Rune_Daggers: ['Rune Dagger'],
  Claws: ['Claw'],
  Wands: ['Wand'],
  Two_Hand_Swords: ['Two Hand Sword'],
  Two_Hand_Axes: ['Two Hand Axe'],
  Two_Hand_Maces: ['Two Hand Mace'],
  Staves: ['Staff'],
  Warstaves: ['Warstaff'],
  Bows: ['Bow'],
  // Ward bases (Runic Helm, Gages, Sollerets...): their own ward_armour tag,
  // so they roll Ward mods and none of the str/dex/int ones. Last, so the
  // other classes' text numbers stay as they were.
  ...Object.fromEntries([['Helmets', 'Helmet'], ['Gloves', 'Gloves'], ['Boots', 'Boots']].map(([k, c]) => [`${k}_ward`, [c, 'ward_armour']]))
}
// PoE 1's jewels, one kind per base: each base spawns its own mods (Crimson
// the strength ones, Murderous Eye the melee ones). Cluster jewels wait for
// their enchant setup; Timeless, Mycelium Core and Assembled Eye roll none.
// [item class, base, mod domain]. Shared with build-craft-mods.mjs.
export const JEWEL_KINDS = {
  Jewels_Crimson: ['Jewel', 'Crimson Jewel', 'jewel'],
  Jewels_Viridian: ['Jewel', 'Viridian Jewel', 'jewel'],
  Jewels_Cobalt: ['Jewel', 'Cobalt Jewel', 'jewel'],
  Jewels_Prismatic: ['Jewel', 'Prismatic Jewel', 'jewel'],
  Abyss_Jewels_Murderous: ['AbyssJewel', 'Murderous Eye Jewel', 'abyss_jewel'],
  Abyss_Jewels_Searching: ['AbyssJewel', 'Searching Eye Jewel', 'abyss_jewel'],
  Abyss_Jewels_Hypnotic: ['AbyssJewel', 'Hypnotic Eye Jewel', 'abyss_jewel'],
  Abyss_Jewels_Ghastly: ['AbyssJewel', 'Ghastly Eye Jewel', 'abyss_jewel']
}
// The Essences table's column for each item class (build-essence-data.mjs SLOTS).
export const ESSENCE_COLUMN = {
  'Amulet': 'Amulet_ModsKey',
  'Belt': 'Belt_ModsKey',
  'Body Armour': 'BodyArmour_ModsKey',
  'Boots': 'Boots_ModsKey',
  'Bow': 'Bow_ModsKey',
  'Claw': 'Claw_ModsKey',
  'Dagger': 'Dagger_ModsKey',
  'Rune Dagger': 'Dagger_ModsKey',
  'Gloves': 'Gloves_ModsKey',
  'Helmet': 'Helmet_ModsKey',
  'One Hand Axe': 'OneHandAxe_ModsKey',
  'One Hand Mace': 'OneHandMace_ModsKey',
  'One Hand Sword': 'OneHandSword_ModsKey',
  'Thrusting One Hand Sword': 'OneHandThrustingSword_ModsKey',
  'Quiver': 'Display_Quiver_ModsKey',
  'Ring': 'Ring_ModsKey',
  'Sceptre': 'Sceptre_ModsKey',
  'Shield': 'Shield_ModsKey',
  'Staff': 'Staff_ModsKey',
  'Warstaff': 'Staff_ModsKey',
  'Two Hand Axe': 'TwoHandAxe_ModsKey',
  'Two Hand Mace': 'TwoHandMace_ModsKey',
  'Two Hand Sword': 'TwoHandSword_ModsKey',
  'Wand': 'Wand_ModsKey'
}

// The Essences table: each essence's mod per item class, by mod id.
export async function loadEssences (game) {
  const [essences, bases, mods] = await Promise.all([game.table('Essences'), game.table('BaseItemTypes', ['Name']), game.table('Mods', ['Id'])])
  const out = []
  for (const e of essences) {
    const name = bases[e.BaseItemTypesKey]?.Name
    if (!name || out.some(x => x.name === name)) continue
    const byClass = {}
    for (const [cls, column] of Object.entries(ESSENCE_COLUMN)) {
      const k = e[column]
      if (k != null && mods[k]) byClass[cls] = mods[k].Id
    }
    if (Object.keys(byClass).length) out.push({ name, mods: byClass })
  }
  return out
}

// RePoE's influence tag suffix -> the file's section name.
export const INFLUENCES = { shaper: 'shaper', elder: 'elder', crusader: 'crusader', eyrie: 'redeemer', basilisk: 'hunter', adjudicator: 'warlord' }
// Sections RePoE can't place on gear: kept from the previous file.
export const CARRIED = ['delve', 'incursion']

// The game's number handlers (stat_translations index_handlers).
const HANDLERS = {
  negate: v => -v,
  per_minute_to_per_second: v => Math.round(v / 6) / 10,
  per_minute_to_per_second_0dp: v => Math.round(v / 60),
  per_minute_to_per_second_1dp: v => Math.round(v / 6) / 10,
  per_minute_to_per_second_2dp: v => Math.round(v / 0.6) / 100,
  per_minute_to_per_second_2dp_if_required: v => Math.round(v / 0.6) / 100,
  locations_to_metres: v => v / 10,
  milliseconds_to_seconds: v => v / 1000,
  milliseconds_to_seconds_0dp: v => Math.round(v / 1000),
  milliseconds_to_seconds_1dp: v => Math.round(v / 100) / 10,
  milliseconds_to_seconds_2dp: v => Math.round(v / 10) / 100,
  milliseconds_to_seconds_2dp_if_required: v => Math.round(v / 10) / 100,
  deciseconds_to_seconds: v => v / 10,
  divide_by_two_0dp: v => Math.round(v / 2),
  divide_by_three: v => v / 3,
  divide_by_four: v => v / 4,
  divide_by_five: v => v / 5,
  divide_by_six: v => v / 6,
  divide_by_ten_0dp: v => Math.round(v / 10),
  divide_by_ten_1dp: v => Math.round(v) / 10,
  divide_by_ten_1dp_if_required: v => Math.round(v) / 10,
  divide_by_twelve: v => v / 12,
  divide_by_fifteen_0dp: v => Math.round(v / 15),
  divide_by_twenty_then_double_0dp: v => Math.round(v / 20) * 2,
  divide_by_fifty: v => v / 50,
  divide_by_one_hundred: v => v / 100,
  divide_by_one_hundred_0dp: v => Math.round(v / 100),
  divide_by_one_hundred_1dp: v => Math.round(v / 10) / 10,
  divide_by_one_hundred_2dp: v => Math.round(v) / 100,
  divide_by_one_hundred_2dp_if_required: v => Math.round(v) / 100,
  divide_by_one_hundred_and_negate: v => -v / 100,
  divide_by_one_thousand: v => v / 1000,
  times_twenty: v => v * 20,
  times_one_point_five: v => v * 1.5,
  double: v => v * 2,
  multiply_by_four: v => v * 4,
  multiplicative_damage_modifier: v => v + 100,
  '30%_of_value': v => v * 0.3,
  '60%_of_value': v => v * 0.6,
  old_leech_percent: v => v / 5,
  old_leech_permyriad: v => v / 50,
  canonical_line: v => v,
  canonical_stat: v => v,
  plus_two_hundred: v => v + 200,
  negate_and_double: v => -v * 2
}
// Handlers that never reach gear mods.
const IGNORED_HANDLERS = /^fishing_/
const num = v => String(Math.round(v * 100) / 100)

function fmt (lo, hi, format, handlers) {
  let a = lo
  let b = hi
  for (const h of handlers ?? []) {
    const fn = HANDLERS[h]
    // A new handler would silently print the raw number: stop instead.
    if (!fn) { if (IGNORED_HANDLERS.test(h)) continue; throw new Error(`unknown stat handler ${h}: add it to HANDLERS`) }
    a = fn(a)
    b = fn(b)
  }
  if (a > b) [a, b] = [b, a]
  const v = a === b ? num(a) : `(${num(a)}-${num(b)})`
  if (format === '+#') return (a >= 0 ? '+' : '') + v
  if (format === '#%') return v + '%'
  return v
}

// A mod's lines as the game writes them, with value ranges: "+(8-12) to Strength".
// opts.lines: a translation of several lines stays several lines (the game's
// layout); otherwise they're joined with a space, as the tier file has them.
// opts.template: each value as a bare '#' ("# to maximum Life"), numbers the
// wording itself has ("for 4 seconds") kept: the app's stat strings' form.
export function modText (src, stats, grants = [], opts = {}) {
  // An aura on nearby enemies carries its effect as a second, undisplayed
  // stat ("-9% to Fire Resistance"): the game shows only the aura line.
  if (stats.some(s => s.id.startsWith('local_display_nearby_enemy'))) stats = stats.filter(s => s.id.startsWith('local_display'))
  const lines = []
  const done = new Set()
  const val = id => stats.find(s => s.id === id)
  for (const s of stats) {
    if (done.has(s.id)) continue
    const tr = src.translation.get(s.id)
    if (!tr) continue
    for (const id of tr.ids) done.add(id)
    // The wording for these values ("an additional Arrow" for 1, "2 additional Arrows").
    const fits = e => (e.condition ?? []).every((c, i) => {
      const x = val(tr.ids[i])
      const v = x ? x.max : 0
      const inRange = (c?.min == null || v >= c.min) && (c?.max == null || v <= c.max)
      // "!0": any value but this one.
      return c?.negated ? !inRange : inRange
    })
    const en = (tr.English ?? []).find(fits)
    if (!en) continue
    const kept = []
    for (const part of en.string.split('\n')) {
      // One translation can cover several stats, a line each ("+# to Level of
      // all Raise Zombie Gems", "... Spectre Gems"): the game shows only the
      // lines whose stats the mod has.
      const used = [...part.matchAll(/\{(\d+)/g)].map(m => Number(m[1])).filter(i => (en.format?.[i] ?? '#') !== 'ignore')
      // A stat the mod lists at 0 isn't shown either.
      if (used.length && used.every(i => { const x = val(tr.ids[i]); return !x || (x.min === 0 && x.max === 0) })) continue
      kept.push(part.replace(/\{(\d+)(?::[^}]*)?\}/g, (_, i) => {
        i = Number(i)
        const format = en.format?.[i] ?? '#'
        if (format === 'ignore') return ''
        const x = val(tr.ids[i])
        if (opts.template) return '#'
        return fmt(x ? x.min : 0, x ? x.max : 0, format, en.index_handlers?.[i])
      }).replace(/\s+/g, ' ').trim())
    }
    // "[PlayerItemRarity|Item Rarity]" -> "Item Rarity", "[Life]" -> "Life".
    const clean = kept.filter(Boolean).join(opts.lines ? '\n' : ' ').replace(/\[([^\]|]+)\|([^\]]+)\]/g, '$2').replace(/\[([^\]]+)\]/g, '$1')
    if (clean) lines.push([src.order.get(tr), clean])
  }
  // Lines in the game's tooltip order.
  const out = lines.sort((a, b) => a[0] - b[0]).map(l => l[1])
  for (const g of grants ?? []) {
    const gem = src.gems[g.granted_effect_id]
    if (!gem?.display_name) continue
    const level = opts.template ? '#' : g.level
    out.push(gem.is_support ? `Socketed Gems are Supported by Level ${level} ${gem.display_name}` : `Grants Level ${level} ${gem.display_name}`)
  }
  return out.join('\n')
}

// RePoE's files, indexed. `raw` holds the parsed JSON under FILES' names.
export function sources (raw) {
  const translation = new Map()
  const order = new Map()
  raw.stat_translations.forEach((tr, i) => {
    for (const id of tr.ids ?? []) if (!translation.has(id)) { translation.set(id, tr); order.set(tr, i) }
  })
  return { ...raw, translation, order }
}

// The weight a mod spawns with on an item with these tags: the first of its
// spawn tags the item has decides.
const spawn = (m, tags) => { for (const w of m.spawn_weights ?? []) if (tags.has(w.tag)) return w.weight; return 0 }

// previous: the file as it was. Its Maven tiers decide which of RePoE's
// elevated mods count: RePoE also lists some the game no longer makes, and a
// new one would shift every tier number of its ladder.
// essences: [{ name, mods: { [itemClass]: modId } }] (loadEssences
// above), or [] when unknown: the essence-only mods then stay out.
export function buildModTiers (src, previous = null, essences = []) {
  const tierKey = r => `${r[1]}|${r[2]}|${r[3]}`
  // Per class: the Maven tiers of quivers aren't those of gloves.
  const known = previous ? new Map(Object.entries(previous.more ?? {}).map(([cls, rows]) => [cls, new Set(rows.map(tierKey))])) : null
  const texts = []
  const textIndex = new Map()
  const textId = t => { let i = textIndex.get(t); if (i == null) { i = texts.length; texts.push(t); textIndex.set(t, i) } return i }
  const affix = m => (m.generation_type === 'prefix' || m.generation_type === 'suffix') && !m.is_essence_only
  const all = Object.entries(src.mods)
  // Royale mods are the battle royale event's, not the league's.
  // A mod replaced by an "...New" copy is the old version, no longer made.
  const replaced = id => Object.hasOwn(src.mods, `${id}New`)
  // "...reservation_efficiency_-2%_per_1" is the retired form of reservation mods.
  const retired = m => (m.stats ?? []).some(s => s.id.endsWith('_-2%_per_1'))
  const plain = all.filter(([id, m]) => m.domain === 'item' && affix(m) && !/Royale/i.test(id) && !replaced(id) && !retired(m))
  const veiled = all.filter(([, m]) => m.domain === 'unveiled' && affix(m))
  const delve = all.filter(([, m]) => m.domain === 'delve' && affix(m))
  const classes = {}
  const more = {}
  for (const [key, [cls, armour]] of Object.entries(CLASSES)) {
    // Each released base's tags, plus its item class's own ("rune_dagger").
    const tagSets = []
    for (const b of Object.values(src.base_items)) {
      if (b.item_class !== cls || b.release_state !== 'released' || b.domain !== 'item') continue
      if (armour && !b.tags.includes(armour)) continue
      const k = [...b.tags].sort().join(',')
      if (!tagSets.some(t => t.k === k)) tagSets.push({ k, tags: new Set([...b.tags, cls.toLowerCase().replace(/ /g, '_')]) })
    }
    const row = (m, section) => {
      const text = modText(src, m.stats ?? [], m.grants_effects)
      return text ? [textId(text), section + (m.groups ?? []).join('+'), m.generation_type === 'prefix' ? 1 : 2, m.required_level || 1] : null
    }
    const rolls = (list, sets) => list.filter(([, m]) => sets.some(t => spawn(m, t.tags) > 0)).map(([, m]) => m)
    classes[key] = rolls(plain, tagSets).map(m => row(m, '')).filter(Boolean)
    const extra = rolls(veiled, tagSets).map(m => row(m, 'veiled:'))
    for (const [suffix, section] of Object.entries(INFLUENCES)) {
      // An influenced item gains its class's influence tag ("2h_sword_shaper").
      const infTag = (src.item_classes[cls]?.influence_tags ?? []).find(t => t.endsWith(`_${suffix}`))
      if (!infTag) continue
      // Only the influence tag: the base's own tags would let plain mods in.
      const sets = [{ tags: new Set([infTag]) }]
      // Elevated (Maven) tiers name the influence tag with weight 0: only an
      // Orb of Dominance makes them, yet they're tiers of the same ladder.
      for (const [id, m] of plain) {
        const w = (m.spawn_weights ?? []).find(x => sets[0].tags.has(x.tag))
        if (!w) continue
        const maven = w.weight <= 0
        if (maven && !/Maven/i.test(id)) continue
        const r = row(m, `${section}:`)
        if (r && maven && known && !known.get(key)?.has(tierKey(r))) continue
        extra.push(r)
      }
    }
    for (const m of rolls(delve, tagSets)) extra.push(row(m, 'delve:'))
    const rows = extra.filter(Boolean)
    if (rows.length) more[key] = rows
  }
  // After every gear class, so their text numbers stay as they were.
  // Mods only an Essence adds ("Socketed Gems deal #% more Elemental Damage",
  // the Desolation set): no spawn weight, so only the Essences table says
  // which gear they go on. A ladder of their own ("essence:..."), like Jun's.
  // The game flags an essence's copy of a plain mod (its life, its armour)
  // essence-only too: those read as the plain mod's tier, so only wordings
  // no other mod of the class has (plain, Jun's, an influence's, Delve's,
  // Temple's) are kept: a line on the item with one can only be an Essence's.
  const wording = text => text.replace(/\+?\(-?\d+(?:\.\d+)?--?\d+(?:\.\d+)?\)|[+-]?\d+(?:\.\d+)?/g, '#')
  for (const [key, [cls]] of Object.entries(CLASSES)) {
    const plainWords = new Set([...(classes[key] ?? []), ...(more[key] ?? []), ...(previous?.more?.[key] ?? []).filter(r => CARRIED.includes(r[1].split(':')[0])).map(r => [textId(previous.texts[r[0]])])].flatMap(r => texts[r[0]].split('\n').map(wording)))
    const seen = new Set()
    for (const e of essences) {
      const id = e.mods?.[cls]
      const m = id && src.mods[id]
      if (!m || !m.is_essence_only || m.domain !== 'item' || seen.has(id)) continue
      if (m.generation_type !== 'prefix' && m.generation_type !== 'suffix') continue
      seen.add(id)
      const text = modText(src, m.stats ?? [], m.grants_effects)
      if (!text || text.split('\n').every(l => plainWords.has(wording(l)))) continue
      ;(more[key] ??= []).push([textId(text), 'essence:' + (m.groups ?? []).join('+'), m.generation_type === 'prefix' ? 1 : 2, m.required_level || 1])
    }
  }
  // PoE 1's rare jewels, one class per base, from the jewel mod domains.
  for (const [key, [cls, base, domain]] of Object.entries(JEWEL_KINDS)) {
    const b = Object.values(src.base_items).find(x => x.item_class === cls && x.name === base && x.release_state === 'released')
    if (!b) continue
    const tags = new Set([...b.tags, cls.toLowerCase().replace(/ /g, '_')])
    const mods = all.filter(([id, m]) => m.domain === domain && affix(m) && !/Royale/i.test(id) && !replaced(id) && !retired(m) && spawn(m, tags) > 0)
    const rows = mods.map(([, m]) => {
      const text = modText(src, m.stats ?? [], m.grants_effects)
      return text ? [textId(text), (m.groups ?? []).join('+'), m.generation_type === 'prefix' ? 1 : 2, m.required_level || 1] : null
    }).filter(Boolean)
    if (rows.length) classes[key] = rows
  }
  return { texts, classes, more }
}

// Adds the previous file's rows in the sections RePoE can't place, unless the
// new build already has that tier (same family, side and level).
export function carryOver (built, previous) {
  if (!previous?.more) return 0
  const textIndex = new Map(built.texts.map((t, i) => [t, i]))
  const textId = t => { let i = textIndex.get(t); if (i == null) { i = built.texts.length; built.texts.push(t); textIndex.set(t, i) } return i }
  const key = r => `${r[1]}|${r[2]}|${r[3]}`
  let n = 0
  for (const [cls, rows] of Object.entries(previous.more)) {
    // A tier can hold several mods ("(-34--20)" and "(-75--50) Physical
    // Damage taken" are both Delve's level 1), so rows are told apart by
    // their text as well: every one RePoE didn't make is kept.
    const have = new Set((built.more[cls] ?? []).map(r => `${key(r)}|${built.texts[r[0]]}`))
    // A tier the game now has on the other side (Delve's "of Damage is taken
    // from Mana before Life" on body armours moved from suffix to prefix) is
    // the old side's leftover, never carried.
    const sideless = r => `${r[1]}|${r[3]}`
    const moved = new Set((built.more[cls] ?? []).map(r => `${sideless(r)}|${built.texts[r[0]]}`))
    for (const r of rows) {
      const text = previous.texts[r[0]]
      const k = `${key(r)}|${text}`
      if (!CARRIED.includes(r[1].split(':')[0]) || have.has(k) || moved.has(`${sideless(r)}|${text}`)) continue
      ;(built.more[cls] ??= []).push([textId(text), r[1], r[2], r[3]])
      have.add(k)
      n++
    }
  }
  return n
}

// What changed against the previous file, by tier (family, side, level), so
// a reworded line doesn't count as a change.
export function compare (previous, next) {
  const key = r => `${r[1]}|${r[2]}|${r[3]}`
  const report = {}
  for (const part of ['classes', 'more']) {
    for (const cls of new Set([...Object.keys(previous?.[part] ?? {}), ...Object.keys(next[part] ?? {})])) {
      const a = new Set((previous?.[part]?.[cls] ?? []).map(key))
      const b = new Set((next[part]?.[cls] ?? []).map(key))
      for (const k of a) {
        if (b.has(k)) continue
        const s = (report[k.split('|')[0].includes(':') ? k.split(':')[0] : 'plain'] ??= { lost: [], gained: [] })
        s.lost.push(`${cls} ${k}`)
      }
      for (const k of b) {
        if (a.has(k)) continue
        const s = (report[k.split('|')[0].includes(':') ? k.split(':')[0] : 'plain'] ??= { lost: [], gained: [] })
        s.gained.push(`${cls} ${k}`)
      }
    }
  }
  return report
}

// The mod data: from a folder of RePoE-shaped files, or (no folder) read from
// the game files themselves. The extractor is loaded only then, so tests and
// folder runs don't need scripts/game-data's packages.
export async function load (dir) {
  if (!dir) {
    const { openGame } = await import('../../scripts/game-data/game-data.mjs')
    const { gameSources } = await import('../../scripts/game-data/game-sources.mjs')
    return gameSources(await openGame('poe1'))
  }
  const raw = {}
  for (const f of FILES) raw[f] = JSON.parse(readFileSync(join(dir, `${f}.json`), 'utf8'))
  return raw
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const args = process.argv.slice(2)
  const dir = args.find(a => !a.startsWith('--'))
  const previous = existsSync(OUT) ? JSON.parse(readFileSync(OUT, 'utf8')) : null
  // The Essences table is in the game files only, not in a RePoE folder.
  let essences = []
  if (!dir) {
    const { openGame } = await import('../../scripts/game-data/game-data.mjs')
    essences = await loadEssences(await openGame('poe1'))
  }
  const built = buildModTiers(sources(await load(dir)), previous, essences)
  const carried = carryOver(built, previous)
  const report = compare(previous, built)
  let stop = false
  for (const [section, { lost, gained }] of Object.entries(report)) {
    console.log(`${section}: ${lost.length} tiers gone, ${gained.length} new`)
    for (const l of lost.slice(0, 5)) console.log(`  - ${l}`)
    for (const l of gained.slice(0, 5)) console.log(`  + ${l}`)
    // Every section is checked, Jun's and the influences as much as plain mods.
    if (previous && lost.length > 10) stop = true
  }
  if (stop && !args.includes('--accept')) {
    console.error('tiers would go missing: check RePoE\'s export and the list above, or pass --accept')
    process.exit(1)
  }
  const rows = Object.values(built.classes).reduce((n, r) => n + r.length, 0)
  if (rows < 5000) throw new Error(`only ${rows} plain tiers: RePoE changed shape?`)
  const essenceRows = Object.values(built.more).flat().filter(r => r[1].startsWith('essence:')).length
  console.log(`${essenceRows} essence-only rows, jewel classes: ${Object.keys(JEWEL_KINDS).filter(k => built.classes[k]).map(k => `${k} ${built.classes[k].length}`).join(', ')}`)
  const out = JSON.stringify({ v: 1, source: dir ? `files in ${dir}` : 'game files (scripts/game-data); delve and incursion rows carried over from poedb.tw', built: new Date().toISOString().slice(0, 10), ...built })
  writeFileSync(OUT, out)
  console.log(`${rows} plain tiers, ${carried} Delve/Temple rows carried over, ${built.texts.length} texts, ${out.length} bytes -> ${OUT}`)
}
