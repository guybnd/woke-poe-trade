// Builds public/data/tree/timeless.json: what the Timeless jewel seed finder
// (woke/megalo/timeless) needs to work out what any seed does. PoE 1 only:
// PoE 2's Timeless jewels carry a modifier meant to break calculators. Run it
// after passive-tree.json when a league changes the tree or the jewels:
//
//   node renderer/scripts/build-timeless-data.mjs [--steam <PoE folder>]
//
// skills: a passive's replacements. adds: the stats a jewel adds to one.
// nodes: every passive as [id, type, spread weight, linked ids], the links in
// the game's own order, since an Abyss jewel's random spread depends on it.
// asc: each ascendancy as [name, class start, its own start, notables, their
// pictures], for
// Zorath's jewel, whose seed also changes one ascendancy notable.
// art: the pictures in public/images/timeless, one per passive picture used:
// each stat's (a row's `icon` is its place in the list), the conquerors'
// keystones and the passives sockets are named after.
import { mkdirSync, readdirSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { openGame } from '../../scripts/game-data/game-data.mjs'
import { unmark } from '../../scripts/game-data/poe2-mods.mjs'
import { statText } from '../../scripts/game-data/stat-text.mjs'
import { decodeDds, encodePng, resize } from './build-poe2-game-art.mjs'
import { bcFormat, decodeBcDds } from './dds-bc.mjs'

const TREE = join(dirname(fileURLToPath(import.meta.url)), '../public/data/tree')
const ART = join(dirname(fileURLToPath(import.meta.url)), '../public/images/timeless')
// Drawn 16 to 20 px, up to twice that with the window's size.
const ART_PX = 40
const steam = process.argv.indexOf('--steam')
const game = await openGame('poe1', steam > 0 ? { steam: process.argv[steam + 1] } : {})
const text = await statText(game, 'passive_skill_stat_descriptions')
const statIds = (await game.table('Stats', ['Id'])).map(s => s.Id)
const versions = await game.table('AlternateTreeVersions', ['Id'])

// The jewels by the game's own name for their tree, so a reordered table can't mix them up.
const JEWELS = ['Vaal', 'Karui', 'Maraketh', 'Templar', 'Eternal', 'Kalguuran', 'AbyssMurderous', 'AbyssSearching', 'AbyssHypnotic', 'AbyssGhastly', 'AbyssSpecial']
const jewelOf = new Map(JEWELS.map(id => {
  const v = versions.find(v => v.Id === id)
  if (!v) throw new Error(`No AlternateTreeVersions row called ${id}`)
  return [v._index, JEWELS.indexOf(id) + 1]
}))

const stats = []
const statAt = id => { const i = stats.indexOf(id); return i < 0 ? stats.push(id) - 1 : i }
function row (r, name, rolls, add) {
  const got = r.StatsKeys.map((k, i) => {
    const [lo, hi] = rolls[i] ?? []
    if (lo == null || hi == null) throw new Error(`${r.Id}: no roll for stat ${i + 1}`)
    return [statIds[k], lo, hi]
  })
  const lines = text.lines(Object.fromEntries(got.map(([id, lo, hi]) => [id, [lo, hi]]))).flatMap(l => l.split('\n')).map(unmark)
  return { id: r.Id, jewel: jewelOf.get(r.AlternateTreeVersionsKey), types: r.PassiveType, weight: r.SpawnWeight, ...(name ? { name } : {}), stats: got.map(([id, lo, hi]) => [statAt(id), lo, hi]), ...(add ? { add } : {}), lines }
}
// A keystone becomes the conqueror's whatever the seed, so there is nothing to look up.
const ours = r => jewelOf.has(r.AlternateTreeVersionsKey) && !r.PassiveType.every(t => t === 4)
const alternates = await game.table('AlternatePassiveSkills')
const skills = alternates.filter(ours).map(r => row(r, r.Name.trim(),
  [1, 2, 3, 4].map(n => [r[`Stat${n}Min`], r[`Stat${n}Max`]]), r.RandomMin || r.RandomMax ? [r.RandomMin, r.RandomMax] : null))
// The second stat's roll sits in two columns dat-schema hasn't named.
const adds = (await game.table('AlternatePassiveAdditions', ['Id', 'AlternateTreeVersionsKey', 'SpawnWeight', 'StatsKeys', 'Stat1Min', 'Stat1Max', '_6', '_7', 'PassiveType'])).filter(ours)
  .map(r => row(r, '', [[r.Stat1Min, r.Stat1Max], [r._6, r._7]], null))

// ---- the passives and how they link (PassiveSkillGraph.psg) ----
function readGraph (/** @type {Buffer} */ b) {
  let o = 2
  o += 1 + b[2]
  const roots = b.readUInt32LE(o)
  o += 4 + roots * 8
  const groups = b.readUInt32LE(o)
  o += 4
  const out = new Map()
  for (let i = 0; i < groups; i++) {
    o += 17
    const count = b.readUInt32LE(o)
    o += 4
    for (let k = 0; k < count; k++) {
      const id = b.readUInt32LE(o)
      const links = b.readUInt32LE(o + 12)
      o += 16
      const to = []
      for (let n = 0; n < links; n++, o += 8) to.push(b.readUInt32LE(o))
      out.set(id, to)
    }
  }
  if (o !== b.length) throw new Error(`PassiveSkillGraph.psg: ${b.length - o} bytes left over: its layout changed`)
  return out
}
const graph = readGraph(Buffer.from(await game.file('Metadata/PassiveSkillGraph.psg')))
const links = new Map([...graph.keys()].map(id => [id, []]))
const link = (a, b) => { const l = links.get(a); if (l && !l.includes(b)) l.push(b) }
// A passive's links: those that point at it first, then its own.
for (const [a, to] of graph) for (const b of to) link(b, a)
for (const [a, to] of graph) for (const b of to) link(a, b)

const passives = new Map((await game.table('PassiveSkills')).map(p => [p.PassiveSkillGraphId, p]))
const treeNodes = JSON.parse(readFileSync(join(TREE, 'passive-tree.json'), 'utf8')).nodes
const onTree = new Set(treeNodes.map(n => n[0]))
const ATTRIBUTES = new Set(['base_strength', 'base_dexterity', 'base_intelligence'])
const oneAttribute = p => p.Stats.length === 1 && ATTRIBUTES.has(statIds[p.Stats[0]])

// type: 1 a small attribute passive, 2 a small one, 3 a notable, 4 a keystone, 0 anything a jewel leaves alone.
function typeOf (p) {
  if (p.IsJewelSocket || p.IsProxyPassive || p.IsJustIcon || p.MasteryGroup != null || p.AscendancyKey != null || p.Characters?.length) return 0
  return p.IsKeystone ? 4 : p.IsNotable ? 3 : oneAttribute(p) ? 1 : 2
}
// How likely an Abyss jewel's spread is to take a passive next. The hidden
// Blight ring around the large sockets, masteries and class starts never are;
// ascendancy passives and cluster sockets take up steps though the jewel does nothing there.
function weightOf (id, p) {
  if (/^blight/.test(p.Id) && !onTree.has(id)) return 0
  if (p.IsJewelSocket || p.IsProxyPassive) return 5
  if (p.IsJustIcon || p.MasteryGroup != null) return 0
  if (p.AscendancyKey != null) return p.IsMultipleChoiceOption ? 5 : p.IsNotable ? 25 : oneAttribute(p) ? 1 : 5
  return p.Characters?.length ? 0 : [0, 1, 5, 25, 5][typeOf(p)]
}
const nodes = [...links].filter(([id]) => passives.has(id)).map(([id, to]) => {
  const p = passives.get(id)
  const w = weightOf(id, p)
  return [id, onTree.has(id) ? typeOf(p) : 0, w, w ? to.filter(n => passives.has(n)) : []]
})
// Links to what the spread can never take are dead weight.
const taken = new Set(nodes.filter(n => n[2]).map(n => n[0]))
for (const n of nodes) n[3] = n[3].filter(id => taken.has(id))

// The ascendancies. Notables that grant passive points or give a choice are never picked.
const asc = (await game.table('Ascendancy', ['Name'])).flatMap(a => {
  const own = [...passives.values()].filter(p => p.AscendancyKey === a._index && links.has(p.PassiveSkillGraphId))
  const start = own.find(p => p.IsAscendancyStartingNode)?.PassiveSkillGraphId
  const from = start && links.get(start).find(id => passives.get(id)?.Characters?.length)
  if (!from) return []
  const pickable = p => p.IsNotable && !p.SkillPointsGranted && !p.IsMultipleChoice && !p.IsMultipleChoiceOption && !p.IsProxyPassive && !p.IsJewelSocket && !p.IsJustIcon && p.MasteryGroup == null && !p.IsAscendancyStartingNode
  return [[a.Name, from, start, own.filter(pickable).map(p => p.PassiveSkillGraphId)]]
})

// ---- pictures ----
// A stat wears the picture of the tree's own passives with it: the one most of
// them have, small passives with nothing else first.
const kindOf = new Map(treeNodes.map(n => [n[0], n[3]]))
const worn = new Map()
for (const p of passives.values()) {
  const kind = kindOf.get(p.PassiveSkillGraphId)
  if (kind !== 'small' && kind !== 'notable') continue
  for (const k of p.Stats) {
    const m = worn.get(statIds[k]) ?? worn.set(statIds[k], new Map()).get(statIds[k])
    m.set(p.Icon_DDSFile, (m.get(p.Icon_DDSFile) ?? 0) + (p.Stats.length === 1 ? 100 : 1) + (kind === 'small' ? 10 : 0))
  }
}
const pictureOf = id => [...(worn.get(id) ?? [])].sort((a, b) => b[1] - a[1])[0]?.[0]
// Where most passives with the stat are about something else too (poison comes
// with cast speed, spell block with mana), the picture of a plainer stat.
const RATHER = {
  'base_poison_damage_+%': 'base_avoid_poison_%',
  'faster_poison_%': 'base_avoid_poison_%',
  'minions_chance_to_poison_on_hit_%': 'base_avoid_poison_%',
  'base_spell_block_%': 'dual_wield_or_shield_block_%',
  'chance_to_block_spells_%_if_damaged_by_a_hit_recently': 'dual_wield_or_shield_block_%',
  'base_cooldown_speed_+%': 'skill_effect_duration_+%',
  'shock_effect_+%': 'lightning_damage_+%',
  'projectile_attack_damage_+%': 'projectile_damage_+%'
}
// Stats no passive on the tree has: the nearest one that a passive does.
const LIKE = [
  [/^minion_.*(attack_and_cast|_speed)/, 'minion_attack_speed_+%'], [/^minion_.*life/, 'minion_maximum_life_+%'], [/^minion_/, 'minion_damage_+%'],
  [/block/, 'dual_wield_or_shield_block_%'],
  [/critical_strike_multiplier/, 'base_critical_strike_multiplier_+'], [/critical_strike_chance/, 'critical_strike_chance_+%'],
  [/^cast_speed/, 'base_cast_speed_+%'], [/^attack_speed/, 'attack_speed_+%'], [/movement_speed/, 'base_movement_velocity_+%'],
  [/evasion/, 'evasion_rating_+%'], [/energy_shield/, 'maximum_energy_shield_+%'], [/mana_regen/, 'mana_regeneration_rate_+%'], [/life_regen/, 'life_regeneration_rate_per_minute_%'],
  [/intimidate/, 'attacks_intimidate_on_hit_%'], [/blind/, 'attacks_chance_to_blind_on_hit_%'], [/taunt/, 'taunted_enemies_by_warcry_damage_taken_+%'], [/hinder|curse/, 'curse_effect_+%'], [/wither/, 'withered_effect_+%'],
  [/strength/, 'base_strength'], [/dexterity/, 'base_dexterity'], [/intelligence/, 'base_intelligence'],
  [/burn|fire_damage/, 'fire_damage_+%'], [/cold_damage/, 'cold_damage_+%'], [/lightning_damage/, 'lightning_damage_+%'],
  [/chaos_damage/, 'chaos_damage_+%'], [/physical_damage/, 'physical_damage_+%'], [/flask/, 'charges_gained_+%'],
  [/stun/, 'base_stun_threshold_reduction_+%'], [/onslaught/, 'attack_and_cast_speed_+%'], [/damage_over_time|damage_taken_over_time/, 'damage_over_time_+%'],
  [/elemental_resistance/, 'base_attack_damage_penetrates_elemental_resist_%'], [/^damage_\+%/, 'damage_+%']
]
const art = []
const nameOf = dds => dds.split('/').pop().replace(/\.(dds|png)$/i, '').toLowerCase()
const files = new Map()
function use (dds) {
  const file = dds.replace(/\.png$/i, '.dds')
  let name = nameOf(dds)
  // Two folders can have a picture of the same name: the later one takes its folder's name too.
  if (files.has(name) && files.get(name).toLowerCase() !== file.toLowerCase()) name = `${dds.split('/').at(-2).toLowerCase()}-${name}`
  if (!files.has(name)) { files.set(name, file); art.push(name) }
  return art.indexOf(name)
}
const own = new Map(alternates.map(r => [r.Id, r.DDSIcon]))
// Devotion and Ward are on the jewels' own passives only.
const alone = new Map(alternates.filter(r => r.StatsKeys.length === 1).map(r => [statIds[r.StatsKeys[0]], r.DDSIcon]))
const plain = []
for (const r of [...skills, ...adds]) {
  const ids = r.stats.map(s => stats[s[0]])
  const like = LIKE.find(([is]) => ids.some(id => is.test(id)))?.[1]
  const dds = ids.map(id => pictureOf(RATHER[id] ?? id)).find(Boolean) ?? (like && pictureOf(like)) ?? (skills.includes(r) ? own.get(r.id) : alone.get(ids[0]))
  if (dds) r.icon = use(dds)
  else plain.push(ids.join('+'))
}
// By name, as the app's own list of conquerors has them.
const keystones = Object.fromEntries(alternates.filter(r => jewelOf.has(r.AlternateTreeVersionsKey) && r.PassiveType.includes(4)).map(r => [r.Name.trim(), use(r.DDSIcon)]))
// What a socket is named after: the keystones, and the notable nearest each.
for (const n of treeNodes) if (n[3] === 'key' && n[7]) use(n[7])
for (const s of treeNodes.filter(n => n[3] === 'jewel' && n[4])) {
  const far = n => Math.hypot(n[1] - s[1], n[2] - s[2])
  const near = treeNodes.filter(n => n[3] === 'notable' && n[0] < 0x10000).sort((a, b) => far(a) - far(b))[0]
  if (near?.[7]) use(near[7])
}
// The app's tree data has no pictures of ascendancy passives.
for (const a of asc) a.push(a[3].map(id => use(passives.get(id).Icon_DDSFile)))
mkdirSync(ART, { recursive: true })
for (const f of readdirSync(ART)) if (!files.has(f.replace(/\.png$/, ''))) unlinkSync(join(ART, f))
for (const [name, dds] of files) {
  const b = Buffer.from(await game.file(dds))
  writeFileSync(join(ART, `${name}.png`), encodePng(resize(bcFormat(b) ? decodeBcDds(b) : decodeDds(b), ART_PX, ART_PX)))
}

writeFileSync(join(TREE, 'timeless.json'), JSON.stringify({ patch: game.version, stats, art, keystones, skills, adds, asc, nodes: nodes.filter(n => n[2] || n[1]) }) + '\n')
console.log(`${skills.length} replacements, ${adds.length} additions, ${nodes.length} passives (patch ${game.version})`)
console.log(`${art.length} pictures; no picture: ${[...new Set(plain)].join(', ') || 'none'}`)
