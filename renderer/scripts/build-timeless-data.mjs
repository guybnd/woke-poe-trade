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
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { openGame } from '../../scripts/game-data/game-data.mjs'
import { unmark } from '../../scripts/game-data/poe2-mods.mjs'
import { statText } from '../../scripts/game-data/stat-text.mjs'

const TREE = join(dirname(fileURLToPath(import.meta.url)), '../public/data/tree')
const steam = process.argv.indexOf('--steam')
const game = await openGame('poe1', steam > 0 ? { steam: process.argv[steam + 1] } : {})
const text = await statText(game, 'passive_skill_stat_descriptions')
const statIds = (await game.table('Stats', ['Id'])).map(s => s.Id)
const versions = await game.table('AlternateTreeVersions', ['Id'])

// The jewels by the game's own name for their tree, so a reordered table can't mix them up.
const JEWELS = ['Vaal', 'Karui', 'Maraketh', 'Templar', 'Eternal', 'Kalguuran', 'AbyssMurderous', 'AbyssSearching', 'AbyssHypnotic', 'AbyssGhastly']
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
const skills = (await game.table('AlternatePassiveSkills')).filter(ours).map(r => row(r, r.Name.trim(),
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
const onTree = new Set(JSON.parse(readFileSync(join(TREE, 'passive-tree.json'), 'utf8')).nodes.map(n => n[0]))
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

writeFileSync(join(TREE, 'timeless.json'), JSON.stringify({ patch: game.version, stats, skills, adds, nodes: nodes.filter(n => n[2] || n[1]) }) + '\n')
console.log(`${skills.length} replacements, ${adds.length} additions, ${nodes.length} passives (patch ${game.version})`)
