// Builds the mod pools the price check's item pickers offer (web/price-check/
// filters/pickers): the lines an item can roll that no trade stat lists as one
// option set. From the game's own data files (scripts/game-data).
//
//   public/data/bespoke-pools.json (PoE 1)
//     cluster: { "<cluster type>": { size, notables: [name, ...] } }: the
//       notables a cluster jewel with that enchant can roll, in the game's mod
//       order (PassiveTreeExpansionSkills.Tag against each notable mod's spawn
//       weights).
//     cane: [{ gen, from, lines }]: what Cane of Kulemak's veils unveil into on
//       a staff: Catarina's Veiled prefixes (her own and Chosen), of the Veil
//       suffixes (of the Order).
//   public/data/poe2/bespoke-pools.json (PoE 2)
//     grip: [{ lord, lines }]: Grip of Kulemak's PassageUnique mods.
//     lich: [{ lines }], lichSkills: [name]: The Unborn Lich's UniqueKulemak
//       mods and the skills it can grant.
//
//   npm run bespoke-pools
import { writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const OUT1 = join(here, '../public/data/bespoke-pools.json')
const OUT2 = join(here, '../public/data/poe2/bespoke-pools.json')

// PassiveTreeExpansionJewelSizes rows, in the table's order.
const SIZES = ['Small', 'Medium', 'Large']
// Cane of Kulemak's base (a Serpentine Staff): the tags its unveiled mods
// spawn by, most specific first, as the game tries them.
const STAFF_TAGS = ['staff', 'two_hand_weapon', 'twohand', 'weapon', 'default']
// Its prefixes are Catarina's Veiled: the item counts as tagged
// catarina_veiled_prefix too, which her own mods spawn by.
const CATARINA_TAGS = ['catarina_veiled_prefix', ...STAFF_TAGS]

// '[Blind]' / '[Pin|Pin Buildup]': the game's markup, as shown.
const unmark = s => s.replace(/\[([^\]|]+)\|([^\]]+)\]/g, '$2').replace(/\[([^\]]+)\]/g, '$1')
const weightOn = (spawn, tags) => {
  for (const w of spawn ?? []) if (tags.includes(w.tag)) return Number(w.weight) || 0
  return 0
}

/**
 * @param expansion PassiveTreeExpansionSkills rows (PassiveSkillsKey, TagsKey, PassiveTreeExpansionJewelSizesKey)
 * @param passives PassiveSkills rows (Name)
 * @param tagId a Tags key to its Id
 * @param notables [{ id, name, spawn }] the cluster notable mods, in the game's order
 */
export function clusterPools (expansion, passives, tagId, notables) {
  const out = {}
  for (const r of expansion) {
    const size = SIZES[r.PassiveTreeExpansionJewelSizesKey]
    const type = passives[r.PassiveSkillsKey]?.Name
    if (!size || !type) continue
    const tag = tagId(r.TagsKey)
    const names = notables.filter(n => (n.spawn ?? []).some(w => w.tag === tag && Number(w.weight) > 0)).map(n => n.name)
    // A type no notable rolls on (Small jewels) gets none.
    out[type] = { size, notables: [...new Set(names)] }
  }
  return out
}

/** @param mods RePoE-shaped PoE 1 mods (game-sources.mjs) */
export function canePool (mods, lines, gems = {}) {
  const out = []
  for (const [id, m] of Object.entries(mods)) {
    if (m.domain !== 'unveiled') continue
    const from = m.name
    const tagsFor = m.generation_type === 'prefix' ? CATARINA_TAGS : m.generation_type === 'suffix' ? STAFF_TAGS : null
    if (!tagsFor || weightOn(m.spawn_weights, tagsFor) <= 0) continue
    const text = lines(Object.fromEntries(m.stats.map(s => [s.id, [s.min, s.max]]))).map(unmark)
    // A granted support shows as its own line, as the item writes it.
    for (const g of m.grants_effects ?? []) {
      const gem = gems[g.granted_effect_id]
      if (gem?.display_name && gem.is_support) text.unshift(`Socketed Gems are Supported by Level ${g.level} ${gem.display_name.replace(/ Support$/, '')}`)
    }
    if (!text.length) throw new Error(`unveiled mod ${id} has no wording`)
    out.push({ gen: m.generation_type, from, lines: text })
  }
  return out
}

const LORDS = ['Amanamu', 'Kurgal', 'Ulaman', 'Tecrod', 'Kulemak']
/** @param mods poe2-mods.mjs mods */
export function gripPool (mods, lines) {
  return Object.values(mods).filter(m => /^PassageUnique/.test(m.id)).map(m => {
    const lord = LORDS.find(l => m.id.includes(l)) ?? ''
    const text = lines(Object.fromEntries(m.stats.map(s => [s.id, [s.min, s.max]])))
    if (!text.length) throw new Error(`Grip of Kulemak mod ${m.id} has no wording`)
    return { lord, lines: text }
  })
}

/** @param grants a granted skill mod id -> the skill's name */
export function lichPool (mods, lines, grants) {
  const own = Object.values(mods).filter(m => /^UniqueKulemak/.test(m.id))
  const skills = []
  const pool = []
  for (const m of own) {
    if (/Veiled/.test(m.id)) continue
    const skill = grants(m)
    if (skill) { skills.push(skill); continue }
    const text = lines(Object.fromEntries(m.stats.map(s => [s.id, [s.min, s.max]])))
    if (text.length) pool.push({ lines: text })
  }
  return { lich: pool, lichSkills: skills }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { gameSources } = await import('../../scripts/game-data/game-sources.mjs')
  const { poe2Mods } = await import('../../scripts/game-data/poe2-mods.mjs')
  const { statText } = await import('../../scripts/game-data/stat-text.mjs')

  const g1 = await openGame('poe1')
  const [raw1, expansion, passives, tags, words1] = await Promise.all([
    gameSources(g1),
    g1.table('PassiveTreeExpansionSkills', ['PassiveSkillsKey', 'TagsKey', 'PassiveTreeExpansionJewelSizesKey']),
    g1.table('PassiveSkills', ['Name']),
    g1.table('Tags', ['Id']),
    statText(g1, 'stat_descriptions')
  ])
  const notableMods = Object.entries(raw1.mods)
    .filter(([id, m]) => /^AfflictionNotable/.test(id) && m.domain === 'affliction_jewel')
    .map(([id, m]) => {
      // "1 Added Passive Skill is Renewal": the notable's name.
      const text = words1.lines(Object.fromEntries(m.stats.map(s => [s.id, s.max])))[0] ?? ''
      const name = /^1 Added Passive Skill is (.+)$/.exec(text)?.[1]
      if (!name) throw new Error(`cluster notable mod ${id} reads "${text}"`)
      return { id, name, spawn: m.spawn_weights }
    })
  const cluster = clusterPools(expansion, passives, k => tags[k].Id, notableMods)
  const cane = canePool(raw1.mods, v => words1.lines(v), raw1.gems)
  if (Object.keys(cluster).length < 50 || cane.length < 20) throw new Error(`only ${Object.keys(cluster).length} cluster types, ${cane.length} Cane mods: the game's tables changed?`)
  writeFileSync(OUT1, JSON.stringify({ patch: g1.version, cluster, cane }) + '\n')
  console.log(`PoE 1 patch ${g1.version}: ${Object.keys(cluster).length} cluster types, ${cane.length} Cane mods -> ${OUT1}`)

  const g2 = await openGame('poe2')
  const [raw2, words2] = await Promise.all([poe2Mods(g2), statText(g2, 'stat_descriptions')])
  const lines2 = v => words2.lines(v).map(unmark)
  const grip = gripPool(raw2.mods, lines2)
  // A granted skill mod reads "Grants Skill: Level # His Winnowing Flame" or the like.
  const { lich, lichSkills } = lichPool(raw2.mods, lines2, m => {
    if (!/^UniqueKulemakHis/.test(m.id)) return null
    return m.id.replace(/^UniqueKulemak/, '').replace(/_\d+$/, '').replace(/([a-z])([A-Z])/g, '$1 $2')
  })
  if (grip.length < 40 || lich.length < 4 || lichSkills.length < 4) throw new Error(`only ${grip.length} Grip mods, ${lich.length} Lich mods, ${lichSkills.length} skills: the game's tables changed?`)
  writeFileSync(OUT2, JSON.stringify({ patch: g2.version, grip, lich, lichSkills }) + '\n')
  console.log(`PoE 2 patch ${g2.version}: ${grip.length} Grip mods, ${lich.length} Lich mods, ${lichSkills.length} Lich skills -> ${OUT2}`)
}
