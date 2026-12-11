// PoE 2's waystone and precursor tablet mods from the game's own tables, in
// the shape of public/data/poe2/waystone-mods.json
// (renderer/scripts/build-poe2-waystone-mods.mjs writes it; Map mods (PoE 2)
// reads it through map-mods/poe2/waystone-rules.ts).
//
//   waystone: [{ lines: ['Monsters deal #% of Damage as Extra Fire'], kind: 'P',
//     source: 'waystone' | 'desecrated', rewards: { effect: 16, waystones: 15 },
//     tiers: [[[5, 9]], [[10, 14]], ...] }]   (lowest tier first; no tiers when no numbers)
//   tablet: [{ lines, kind, name, rolls: [[10, 15]], tablets: null | ['Breach', ...] }]
//
// Where the game keeps them:
// - Waystone mods: Mods domain 6 (area), prefix or suffix, spawn tags
//   map_key_low..highest (one mod per tier), worded by map_stat_descriptions.
//   A few the game ships with no spawn weight (Splitting, Rare Monsters have an
//   additional Modifier) still sit on waystones: every Map* prefix or suffix
//   of the domain is taken.
// - Desecrated waystone mods (Abyss): domain 28, spawn tag "map".
// - Tablet mods: domain 34, worded by tablet_stat_descriptions; "default"
//   rolls on every tablet, tower_augment_<type> on that type only.
// - Every waystone mod's fixed reward ("15% more Waystones found in Area")
//   is a *_final_from_map stat. A desecrated mod's magic or rare pack stat is
//   its Magic and Rare reward too: the game shows no line for it.
import { unmark, PREFIX, SUFFIX, domainOf } from './poe2-mods.mjs'
import { statText } from './stat-text.mjs'

const AREA = 6
const DESECRATED = 28
const TIERS = ['map_key_low', 'map_key_medium', 'map_key_high', 'map_key_highest']

// The reward each *_final_from_map stat stands for (the keys Map mods shows).
const REWARD = {
  'map_monster_potency_+%_final_from_map': 'effect',
  'map_item_drop_rarity_+%_final_from_map': 'rarity',
  'map_pack_size_+%_final_from_map': 'pack',
  'map_map_item_drop_chance_+%_final_from_map': 'waystones',
  'map_number_of_magic_and_rare_packs_+%_final_and_rare_monster_modifiers_chance_+%_final_from_map': 'magicRare'
}
// Rewards in the order a tooltip says them: the mod's own first, then waystones.
const REWARD_ORDER = ['effect', 'rarity', 'pack', 'magicRare', 'waystones']
const DESECRATED_REWARD = { 'map_number_of_magic_packs_+%': 'magicRare', 'map_number_of_rare_packs_+%': 'magicRare' }

// Where an older copy of the game words a line differently from today's
// description files: the line Map mods matches (a real Waystone (Tier 14)
// copy, testing/fixtures/poe2/RareMap.txt, reads "+26(26-30)% to Monster
// Critical Damage Bonus").
export const COPY_WORDING = {
  'Monsters have #% Critical Damage Bonus': '#% to Monster Critical Damage Bonus'
}

// A tablet's type, by the tag its own mods spawn on.
const TABLET_TYPE = {
  tower_augment_abyss: 'Abyss',
  tower_augment_breach: 'Breach',
  tower_augment_delirium: 'Delirium',
  tower_augment_expedition: 'Expedition',
  tower_augment_incursion: 'Temple',
  tower_augment_map_boss: 'Overseer',
  tower_augment_ritual: 'Ritual'
}

// "(5-9)% of Damage" -> "#% of Damage", with each roll's [min, max].
const NUM = /\+?\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)|[+-]?\d+(?:\.\d+)?/g
export function template (line) {
  const rolls = []
  const text = line.replace(NUM, (m, a, b) => {
    rolls.push(a !== undefined ? [Number(a), Number(b)] : [Number(m), Number(m)])
    return '#'
  })
  return { text: COPY_WORDING[text] ?? text, rolls }
}

// The same lines in any order, as one key.
const setKey = (source, lines) => `${source ?? ''}\n${[...lines].sort().join('\n')}`

/**
 * @param game openGame('poe2')
 * @param old the file this replaces, if any: a mod of several lines whose
 *   lines it already has keeps their order there. The description files don't
 *   settle the order of lines from different files, and a family's first line
 *   is what Map mods stores its rating under.
 */
export async function poe2WaystoneMods (game, old = null) {
  if (game.game !== 'poe2') throw new Error('poe2WaystoneMods: PoE 2 only')
  const [modRows, stats, tags, mapText, tabletText] = await Promise.all([
    game.table('Mods', ['Id', 'Domain', 'Name', 'GenerationType', 'SpawnWeight_Tags', 'SpawnWeight_Values', ...[1, 2, 3, 4, 5, 6, 7, 8].flatMap(k => [`Stat${k}`, `Stat${k}Value`])]),
    game.table('Stats', ['Id']),
    game.table('Tags', ['Id']),
    statText(game, 'map_stat_descriptions'),
    statText(game, 'tablet_stat_descriptions')
  ])
  const mods = modRows.map(m => ({
    id: m.Id,
    domain: m.Domain,
    gen: m.GenerationType,
    name: m.Name,
    stats: [1, 2, 3, 4, 5, 6, 7, 8].filter(k => m[`Stat${k}`] != null).map(k => ({ id: stats[m[`Stat${k}`]].Id, min: m[`Stat${k}Value`][0], max: m[`Stat${k}Value`][1] })),
    spawn: (m.SpawnWeight_Tags ?? []).map((k, i) => ({ tag: tags[k].Id, weight: m.SpawnWeight_Values[i] }))
  }))

  const oldOrder = new Map()
  for (const r of [...(old?.waystone ?? []), ...(old?.tablet ?? [])]) if (r.lines.length > 1) oldOrder.set(setKey(r.source, r.lines), r.lines)

  // A mod's lines (as # templates) and its rewards. Lines in the description
  // file's order, as an item lists them, or the old file's order.
  function word (m, text, rewardStats, source) {
    const values = {}
    const rewards = {}
    for (const s of m.stats) {
      const key = rewardStats[s.id]
      if (key) rewards[key] = Math.max(rewards[key] ?? 0, s.max)
      else values[s.id] = [s.min, s.max]
    }
    const lines = text.lines(values, { fileOrder: true }).flatMap(l => unmark(l).split('\n')).map(template)
    const was = lines.length > 1 && oldOrder.get(setKey(source, lines.map(l => l.text)))
    if (was) lines.sort((a, b) => was.indexOf(a.text) - was.indexOf(b.text))
    return { lines, rewards }
  }

  const families = new Map()
  for (const m of mods) {
    if (m.gen !== PREFIX && m.gen !== SUFFIX) continue
    const tags = m.spawn.filter(s => s.weight > 0).map(s => s.tag)
    let source
    if (m.domain === AREA && /^Map/.test(m.id) && (tags.length === 0 || tags.some(t => TIERS.includes(t) || t === 'default'))) source = 'waystone'
    else if (m.domain === DESECRATED && tags.includes('map')) source = 'desecrated'
    else continue
    const { lines, rewards } = word(m, mapText, source === 'desecrated' ? { ...REWARD, ...DESECRATED_REWARD } : REWARD, source)
    if (!lines.length) continue
    const key = `${source}\n${lines.map(l => l.text).join('\n')}`
    let fam = families.get(key)
    if (!fam) families.set(key, fam = { lines: lines.map(l => l.text), kind: m.gen === SUFFIX ? 'S' : 'P', source, rewards, tiers: [] })
    for (const [k, v] of Object.entries(rewards)) fam.rewards[k] = Math.max(fam.rewards[k] ?? 0, v)
    const rolls = lines.flatMap(l => l.rolls)
    if (!fam.tiers.some(t => JSON.stringify(t) === JSON.stringify(rolls))) fam.tiers.push(rolls)
  }
  const waystone = [...families.values()]
  for (const fam of waystone) {
    fam.rewards = Object.fromEntries(REWARD_ORDER.filter(k => fam.rewards[k] !== undefined).map(k => [k, fam.rewards[k]]))
    // Lowest roll first, so the last tier is the strongest.
    fam.tiers.sort((a, b) => Math.abs(a[0]?.[1] ?? 0) - Math.abs(b[0]?.[1] ?? 0))
    if (fam.tiers.every(t => t.length === 0)) delete fam.tiers
  }

  // Tablet mods' domain: 34 up to 0.5, 36 from 1.0.
  const TABLET = domainOf(mods, 'TowerAddIrradiatedToMapsImplicit', 34)
  const tabletMods = new Map()
  for (const m of mods) {
    if (m.domain !== TABLET || (m.gen !== PREFIX && m.gen !== SUFFIX)) continue
    const tags = m.spawn.filter(s => s.weight > 0).map(s => s.tag)
    const own = tags.map(t => TABLET_TYPE[t]).filter(Boolean)
    if (!own.length && !tags.includes('default')) continue
    const { lines } = word(m, tabletText, {}, undefined)
    if (!lines.length) continue
    const key = lines.map(l => l.text).join('\n')
    let mod = tabletMods.get(key)
    if (!mod) tabletMods.set(key, mod = { lines: lines.map(l => l.text), kind: m.gen === SUFFIX ? 'S' : 'P', name: m.name ?? '', rolls: lines.flatMap(l => l.rolls), tablets: own.length ? [] : null })
    if (mod.tablets) for (const t of own) if (!mod.tablets.includes(t)) mod.tablets.push(t)
  }
  return { waystone, tablet: [...tabletMods.values()] }
}
