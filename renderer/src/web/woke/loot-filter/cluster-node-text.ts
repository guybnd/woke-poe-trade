// A cluster jewel's enchant line ("12% increased Lightning Damage", what follows
// "Added Small Passive Skills grant: ") → the passive type name the loot filter's
// EnchantmentPassiveNode tests ("Lightning Damage"), as the game names it
// (cluster-nodes.ts, from the game's own data). Numbers don't count, so an
// enchant scaled by "Added Small Passive Skills have 25% increased Effect"
// still finds its type.
import { CLUSTER_NODES, type ClusterNode } from './cluster-nodes'

const shape = (line: string) => line.replace(/[+-]?\d+(?:\.\d+)?/g, '#').replace(/\s+/g, ' ').trim()

let byShape: Map<string, ClusterNode[]> | null = null

export function clusterNodeOf (line: string, size?: string | null): string | undefined {
  if (!byShape) {
    byShape = new Map()
    for (const n of CLUSTER_NODES) {
      for (const l of n.lines) {
        const k = shape(l)
        byShape.set(k, [...(byShape.get(k) ?? []), n])
      }
    }
  }
  const hits = byShape.get(shape(line))
  if (!hits) return undefined
  // A known size takes only its own types (a Small jewel never has Large's Fire Damage).
  return (size ? hits.find(n => n.size === size) : hits[0])?.node
}

// A cluster jewel base type's size, or null.
export function clusterSizeOfBase (baseType: string | undefined): ClusterNode['size'] | null {
  const m = /^(Small|Medium|Large) Cluster Jewel$/.exec(baseType ?? '')
  return m ? m[1] as ClusterNode['size'] : null
}
