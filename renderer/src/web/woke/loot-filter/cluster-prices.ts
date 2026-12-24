// poe.ninja's cluster jewel prices, by size, passive count, item level band
// and passive type, and the settings for them.
import { CLUSTER_TYPES } from '../cluster-type/types'
import type { ClusterSize } from '../cluster-type/types'
import { clusterNodeOf } from './cluster-node-text'

// One poe.ninja ClusterJewel line: name is the enchant text, variant
// "8 passives", levelRequired the item level it rolled at (1, 50, 68, 75, 84).
export interface NinjaClusterLine {
  name: string
  baseType: string
  variant: string
  levelRequired: number
  chaosValue: number
  listingCount?: number
}

export interface ClusterPrice {
  size: ClusterSize
  passives: number
  ilvl: number
  node: string
  chaos: number
  listings: number
}

// Your say per passive type and size: always top, always good, or never.
type ClusterPin = 'top' | 'good' | 'never'

export interface ClusterPriceSettings {
  on: boolean
  // Worth at least this many chaos: the top rule (t1), then the good one (t2).
  top: number
  good: number
  // `${size}|${node}` → pin.
  pins: Record<string, ClusterPin>
}

export const DEFAULT_CLUSTER_PRICES: ClusterPriceSettings = { on: true, top: 100, good: 15, pins: {} }

const PREFIX = 'Added Small Passive Skills grant: '

// Enchant text as poe.ninja writes it ("Minions deal 10% increased Damage")
// → the game's passive type name ("Minion Damage"), which the filter uses.
const NODE_OF_TEXT: Map<string, { size: ClusterSize, node: string }> = (() => {
  const m = new Map<string, { size: ClusterSize, node: string }>()
  for (const size of Object.keys(CLUSTER_TYPES) as ClusterSize[]) {
    for (const t of CLUSTER_TYPES[size]) {
      const lines = t.enchants.map(e => e.replace(PREFIX, ''))
      // The game's own name: the tree's "Aura Effect (Legacy)" is "Aura Effect" to a filter.
      const node = clusterNodeOf(lines[0], size) ?? t.name
      m.set(`${size}|${lines.join(', ')}`, { size, node })
      m.set(`${size}|${[...lines].reverse().join(', ')}`, { size, node })
    }
  }
  return m
})()

export function sizeOf (baseType: string): ClusterSize | null {
  const m = /^(Small|Medium|Large) Cluster Jewel$/.exec(baseType)
  return m ? m[1] as ClusterSize : null
}

export function readClusterLines (lines: NinjaClusterLine[]): ClusterPrice[] {
  const out: ClusterPrice[] = []
  for (const l of lines) {
    const size = sizeOf(l.baseType)
    const passives = Number(/^(\d+) passives?$/.exec(l.variant ?? '')?.[1])
    if (!size || !passives || typeof l.chaosValue !== 'number' || typeof l.levelRequired !== 'number') continue
    const hit = NODE_OF_TEXT.get(`${size}|${l.name}`)
    if (!hit) continue
    out.push({ size, passives, ilvl: l.levelRequired, node: hit.node, chaos: l.chaosValue, listings: l.listingCount ?? 0 })
  }
  return out
}

export function normalizeClusterPrices (v: unknown): ClusterPriceSettings {
  const d = DEFAULT_CLUSTER_PRICES
  const x = (v && typeof v === 'object' ? v : {}) as Partial<ClusterPriceSettings>
  const num = (n: unknown, dflt: number) => typeof n === 'number' && Number.isFinite(n) && n > 0 ? Math.min(100000, n) : dflt
  const pins: Record<string, ClusterPin> = {}
  if (x.pins && typeof x.pins === 'object') {
    for (const [k, p] of Object.entries(x.pins)) {
      // Only the game's own passive types: a pin's name goes into the filter.
      const [size, node] = k.split('|') as [ClusterSize, string]
      if ((p === 'top' || p === 'good' || p === 'never') && (size in CLUSTER_TYPES) && nodesOf(size).includes(node)) pins[k] = p
    }
  }
  const top = num(x.top, d.top)
  return { on: typeof x.on === 'boolean' ? x.on : d.on, top, good: Math.min(num(x.good, d.good), top), pins }
}

// Every passive type a size can have, for the pick list.
function nodesOf (size: ClusterSize): string[] {
  return CLUSTER_TYPES[size].map(t => t.name).filter(n => !/\(Legacy\)$/.test(n))
}
