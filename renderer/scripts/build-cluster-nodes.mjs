// Writes src/web/woke/loot-filter/cluster-nodes.ts: every cluster jewel passive
// type by size, with the name the loot filter's EnchantmentPassiveNode tests
// and the lines its enchant shows on the item. From the game's own data files
// (scripts/game-data): PassiveTreeExpansionSkills lists the types (each a
// PassiveSkills row and a jewel size); the passive's Name is the filter's node
// name and its stats, worded by passive_skill_stat_descriptions, are what the
// item shows after "Added Small Passive Skills grant: ".
//
//   npm run cluster-nodes
import { writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const OUT = join(here, '../src/web/woke/loot-filter/cluster-nodes.ts')

// PassiveTreeExpansionJewelSizes rows, in the table's order.
const SIZES = ['Small', 'Medium', 'Large']

/**
 * @param expansion rows of PassiveTreeExpansionSkills: PassiveSkillsKey, PassiveTreeExpansionJewelSizesKey
 * @param passives rows of PassiveSkills: Name, Stats, Stat1Value..Stat5Value
 * @param statId a Stats row key to its Id
 * @param lines the stat wordings (stat-text.mjs `lines`)
 */
export function clusterNodes (expansion, passives, statId, lines) {
  const out = []
  for (const r of expansion) {
    const size = SIZES[r.PassiveTreeExpansionJewelSizesKey]
    const p = passives[r.PassiveSkillsKey]
    if (!size || !p?.Name) continue
    const values = {}
    p.Stats.forEach((k, i) => { values[statId(k)] = p[`Stat${i + 1}Value`] ?? 0 })
    const text = lines(values)
    if (!text.length) throw new Error(`cluster passive ${p.Name} (${size}) has no wording`)
    out.push({ size, node: p.Name, lines: text })
  }
  return out
}

export function render (nodes) {
  const q = (s) => `'${s.replace(/\\/g, '\\\\').replace(/'/g, "\\'")}'`
  const rows = nodes.map(n => `  { size: ${q(n.size)}, node: ${q(n.node)}, lines: [${n.lines.map(q).join(', ')}] }`).join(',\n')
  return `// Cluster jewel passive types, built from the game's own data files by
// scripts/build-cluster-nodes.mjs: don't edit by hand, run npm run cluster-nodes.
// node: the name the loot filter's EnchantmentPassiveNode tests. lines: what the
// item shows after "Added Small Passive Skills grant: ", in the game's order.

export interface ClusterNode { size: 'Small' | 'Medium' | 'Large', node: string, lines: string[] }

export const CLUSTER_NODES: ClusterNode[] = [
${rows}
]
`
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const { openGame } = await import('../../scripts/game-data/game-data.mjs')
  const { statText } = await import('../../scripts/game-data/stat-text.mjs')
  const game = await openGame('poe1')
  const [expansion, passives, stats, words] = await Promise.all([
    game.table('PassiveTreeExpansionSkills', ['PassiveSkillsKey', 'PassiveTreeExpansionJewelSizesKey']),
    game.table('PassiveSkills', ['Name', 'Stats', 'Stat1Value', 'Stat2Value', 'Stat3Value', 'Stat4Value', 'Stat5Value']),
    game.table('Stats', ['Id']),
    statText(game, 'passive_skill_stat_descriptions')
  ])
  const nodes = clusterNodes(expansion, passives, k => stats[k].Id, v => words.lines(v))
  if (nodes.length < 50) throw new Error(`only ${nodes.length} cluster passive types: the game's tables changed?`)
  writeFileSync(OUT, render(nodes))
  console.log(`patch ${game.version}: ${nodes.length} cluster passive types -> ${OUT}`)
}
