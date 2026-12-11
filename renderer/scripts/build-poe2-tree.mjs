// Builds PoE 2's passive tree (public/data/poe2/passive-tree.json) from GGG's
// own export, grindinggear/poe2-skilltree-export (WOKEPOET-801). Groundwork for
// PoE 2 builds (WOKEPOET-735): every node of the main tree and of every
// ascendancy, the links between them, the classes with their start nodes and
// ascendancies, and the Abyssal Lich style ascendancies that swap some nodes
// for others. The art (sprite sheets in the export's assets folder) is not
// copied: nothing draws the tree yet.
//
// A new patch is a rerun on a fresh checkout:
//
//   git clone --depth 1 https://github.com/grindinggear/poe2-skilltree-export
//   node scripts/build-poe2-tree.mjs poe2-skilltree-export/data.json [version]
//
// The version defaults to the checkout's last commit message, which GGG sets
// to the patch ("0.5.5"). The tree and its text are GGG's.
import fs from 'fs'
import path from 'path'
import { execFileSync } from 'child_process'
import { fileURLToPath } from 'url'

const OUT = path.join(path.dirname(fileURLToPath(import.meta.url)), '../public/data/poe2/passive-tree.json')

// GGG's text carries keyword links, "[Minion|Minions]" or "[Shock]", and
// styling, "<underline>{Hollow Form}": keep the words the game shows, which is
// what PoB and build totals read.
export const plain = text => text
  .replace(/\[([^\]|]+)\|([^\]]+)\]/g, '$2').replace(/\[([^\]|]+)\]/g, '$1')
  .replace(/<[^>]*>\{([^}]*)\}/g, '$1')

// "Grants Skill: Hollow Form" -> "Hollow Form".
const grantedSkill = stats => stats.map(s => /^Grants Skill: (.+)$/.exec(s)?.[1]).find(Boolean)

const attributesOf = n => n.grantedStrength || n.grantedDexterity || n.grantedIntelligence
  ? [n.grantedStrength ?? 0, n.grantedDexterity ?? 0, n.grantedIntelligence ?? 0]
  : undefined

const round = n => Math.round(n * 10) / 10

export function kindOf (n) {
  if (n.classStartIndex != null) return 'start'
  if (n.isAscendancyStart) return 'ascstart'
  if (n.isKeystone) return 'keystone'
  if (n.isJewelSocket) return 'jewel'
  if (n.isMastery) return 'mastery'
  if (n.isNotable) return 'notable'
  return 'small'
}

// One node, with only the fields it has. id is GGG's skill hash, the number
// builds and the game's tree URLs use.
export function readNode (n) {
  const out = {
    id: n.skill,
    kind: kindOf(n),
    name: plain(n.name ?? ''),
    stats: (n.stats ?? []).map(plain),
    icon: n.icon ?? '',
    x: round(n.x),
    y: round(n.y),
    group: n.group,
    orbit: n.orbit,
    orbitIndex: n.orbitIndex
  }
  if (n.ascendancyId) out.asc = n.ascendancyId
  // "+5 to any Attribute": the player picks which one.
  if (n.isGenericAttribute) out.anyAttribute = true
  const attributes = attributesOf(n)
  if (attributes) out.attributes = attributes
  // An ascendancy notable that opens a choice, and the options under it.
  if (n.isMultipleChoice) out.choice = true
  if (n.multipleChoiceParent != null) out.choiceOf = n.multipleChoiceParent
  // Only takes a point once these nodes are taken (and, with asc, in that ascendancy).
  if (n.unlockConstraint) {
    out.unlock = { nodes: n.unlockConstraint.nodes ?? [] }
    if (n.unlockConstraint.ascendancy) out.unlock.asc = n.unlockConstraint.ascendancy
  }
  if (n.grantedSkill) out.skill = n.grantedSkill.typeLine || n.grantedSkill.baseType || grantedSkill(out.stats)
  if (n.grantedPassivePoints) out.passivePoints = n.grantedPassivePoints
  if (n.weaponPassivePointsGranted || n.passivePointsGranted) {
    out.pointsMoved = { passive: n.passivePointsGranted ?? 0, weapon: n.weaponPassivePointsGranted ?? 0 }
  }
  // Taken with the ascendancy at no point cost.
  if (n.isFree) out.free = true
  // Sockets only a jewel opens (no links of their own).
  if (n.isBlighted && n.isJewelSocket) out.sinister = true
  // Notables only an anoint gives (Delirium's): not on the tree, no links.
  if (n.isBlighted && !n.isJewelSocket) out.anointOnly = true
  if (n.keystonesInRadius?.length) out.keystonesInRadius = n.keystonesInRadius
  // The three Distilled Emotions that anoint it, by item name ("Liquid Paranoia").
  if (n.recipe?.length) out.recipe = n.recipe.map(r => r.replace(/([a-z])([A-Z])/g, '$1 $2'))
  if (n.flavourText?.length) out.flavour = n.flavourText.map(plain)
  if (n.hideConnection) out.hideLinks = true
  return out
}

export function buildTree (data, meta) {
  const nodes = []
  const variantLinks = []
  const startOf = new Map()
  const ascStart = new Map()
  for (const [key, n] of Object.entries(data.nodes)) {
    if (key === 'root') continue
    if (n.skill == null || String(n.skill) !== key) throw new Error(`Node ${key} has skill ${n.skill}`)
    const node = readNode(n.variantEffects?.length ? { ...n, isMultipleChoice: true } : n)
    nodes.push(node)
    // From 1.0 a choice notable lists its options as variants, each a skill
    // override, where before each was a node of its own: read them back as
    // option nodes on the notable's spot, so lists and builds find them.
    for (const v of n.variantEffects ?? []) {
      const o = data.skillOverrides?.[v.effect]
      if (!o || data.nodes[v.effect]) throw new Error(`Choice ${v.effect} of ${key}: no override, or a node has its id`)
      const stats = [...(o.stats ?? [])]
      for (const st of v.stats ?? []) if (!stats.includes(st)) stats.push(st)
      nodes.push(readNode({ ...o, skill: v.effect, stats, grantedSkill: o.grantedSkill ?? v.grantedSkill, x: n.x, y: n.y, group: n.group, orbit: n.orbit, orbitIndex: n.orbitIndex, ascendancyId: n.ascendancyId, multipleChoiceParent: n.skill }))
      variantLinks.push([n.skill, v.effect])
    }
    for (const i of n.classStartIndex ?? []) startOf.set(i, node.id)
    if (n.isAscendancyStart) ascStart.set(n.ascendancyId, node.id)
  }
  nodes.sort((a, b) => a.id - b.id)
  const ids = new Set(nodes.map(n => n.id))

  // Ascendancies that have nodes but no entry under a class yet (Duelist and
  // Shadow's before they ship): listed by id with no name, under the class the
  // id names.
  const listed = new Set(data.classes.flatMap(c => (c.ascendancies ?? []).map(a => a.id)))
  const unlisted = [...new Set(nodes.map(n => n.asc).filter(a => a && !listed.has(a)))].sort()

  // Node id -> override id, without nodes no longer on the tree.
  const pairs = p => {
    if (!p || Array.isArray(p)) return null
    const kept = Object.entries(p).filter(([k]) => ids.has(Number(k)))
    return kept.length ? Object.fromEntries(kept) : null
  }
  const classes = data.classes.map((c, i) => {
    const ascendancies = (c.ascendancies ?? []).map(a => {
      const out = { id: a.id, name: a.name ?? null }
      const start = ascStart.get(a.id)
      if (start != null) out.start = start
      // A variant of another ascendancy (Abyssal Lich of Lich): these nodes
      // read as the override with that id instead.
      const overrides = pairs(a.overridePairs)
      if (overrides) {
        out.overrides = overrides
        // It shares the base ascendancy's nodes and start: "Witch3b" is Witch3's.
        const base = /^(.*\d)[a-z]$/.exec(a.id)?.[1]
        if (base) out.variantOf = base
      }
      return out
    })
    for (const id of unlisted) {
      if (id.replace(/\d.*$/, '') === c.name) ascendancies.push({ id, name: null, start: ascStart.get(id) })
    }
    const out = { name: c.name, str: c.base_str, dex: c.base_dex, int: c.base_int, start: startOf.get(i), ascendancies }
    // Two classes share each start; the second reads some nearby nodes as
    // others (Witch's "Raw Destruction" where Sorceress has "Raw Power").
    const overrides = pairs(c.overridePairs)
    if (overrides) out.overrides = overrides
    return out
  })
  for (const c of classes) if (c.start == null) throw new Error(`No start node for ${c.name}`)

  // Links, each once, as [from, to] or, drawn as an arc, [from, to, centre x, centre y].
  const links = []
  for (const e of data.edges ?? edgesOf(data.nodes)) {
    if (e.from === 'root') continue
    if (!ids.has(e.from) || !ids.has(e.to)) throw new Error(`Link ${e.from} - ${e.to} to a missing node`)
    // GGG's data links one node to itself.
    if (e.from === e.to) continue
    links.push(e.orbitX != null ? [e.from, e.to, round(e.orbitX), round(e.orbitY)] : [e.from, e.to])
  }
  links.push(...variantLinks)

  const overrides = {}
  for (const [k, o] of Object.entries(data.skillOverrides ?? {})) {
    const stats = (o.stats ?? []).map(plain)
    overrides[k] = { name: plain(o.name ?? ''), stats, icon: o.icon ?? '' }
    // GGG's flag, unreliable: a node keeps its own frame. Only says whether
    // it reads like a notable, for lists.
    if (o.isNotable) overrides[k].notable = true
    const attributes = attributesOf(o)
    if (attributes) overrides[k].attributes = attributes
    const skill = o.grantedSkill ? grantedSkill(stats) ?? String(o.grantedSkill).split('/').pop() : undefined
    if (skill) overrides[k].skill = skill
  }

  const groups = {}
  for (const [k, g] of Object.entries(data.groups)) groups[k] = [round(g.x), round(g.y)]

  return {
    source: meta.source,
    version: meta.version,
    bounds: [data.min_x, data.min_y, data.max_x, data.max_y],
    classes,
    // The jewel socket node ids in the game's own order.
    jewelSlots: data.jewelSlots,
    groups,
    nodes,
    links,
    overrides
  }
}

// From 1.0 the export lists each node's links on the node ("out"), with an
// arc's centre under "connections"; before, as one "edges" list.
function edgesOf (nodes) {
  const edges = []
  for (const [key, n] of Object.entries(nodes)) {
    if (key === 'root') continue
    const arcs = new Map((n.connections ?? []).map(c => [String(c.to), c]))
    for (const to of n.out ?? []) {
      const arc = arcs.get(String(to))
      edges.push({ from: Number(key), to: Number(to), ...(arc?.orbitX != null ? { orbitX: arc.orbitX, orbitY: arc.orbitY } : {}) })
    }
  }
  return edges
}

function gitVersion (dir) {
  try {
    const out = execFileSync('git', ['-C', dir, 'log', '-1', '--format=%H %s'], { encoding: 'utf8' }).trim()
    const [commit, ...subject] = out.split(' ')
    return { commit: commit.slice(0, 7), subject: subject.join(' ') }
  } catch { return null }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [file, versionArg] = process.argv.slice(2)
  if (!file) throw new Error('Usage: node scripts/build-poe2-tree.mjs <poe2-skilltree-export>/data.json [version]')
  const git = gitVersion(path.dirname(path.resolve(file)))
  const version = versionArg ?? (git && /^\d+\.\d+/.test(git.subject) ? git.subject : null)
  if (!version) throw new Error('No version: pass it after the file (e.g. 0.5.5)')
  const tree = buildTree(JSON.parse(fs.readFileSync(file, 'utf8')), {
    source: `https://github.com/grindinggear/poe2-skilltree-export${git ? ` (commit ${git.commit})` : ''}`,
    version
  })
  // One node or link per line: diffs between patches stay readable.
  const lines = ['{']
  const head = { ...tree }
  for (const k of ['groups', 'nodes', 'links', 'overrides']) delete head[k]
  for (const [k, v] of Object.entries(head)) lines.push(`${JSON.stringify(k)}:${JSON.stringify(v)},`)
  lines.push(`"groups":${JSON.stringify(tree.groups)},`)
  lines.push('"nodes":[', tree.nodes.map(n => JSON.stringify(n)).join(',\n'), '],')
  lines.push(`"links":${JSON.stringify(tree.links)},`)
  lines.push('"overrides":{', Object.entries(tree.overrides).map(([k, v]) => `${JSON.stringify(k)}:${JSON.stringify(v)}`).join(',\n'), '}', '}')
  fs.mkdirSync(path.dirname(OUT), { recursive: true })
  fs.writeFileSync(OUT, lines.join('\n') + '\n')
  console.log(`${tree.nodes.length} nodes, ${tree.links.length} links, ${tree.classes.length} classes -> ${path.relative(process.cwd(), OUT)} (${version})`)
}
