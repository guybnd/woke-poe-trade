// PoE 2's tree laid out for drawing a build (BuildTreePoe2.vue): the main
// tree where GGG puts it, and the build's ascendancy moved into the hole in
// the middle, where the game shows it. Other ascendancies aren't drawn.
import type { Poe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import { NODE_RADIUS } from '../passive-tree'
import type { TreeNode } from '../passive-tree'
import type { PobTreeSpec } from '../widget'
import { toTreeNodes } from './tree-nodes'

// The main tree's hole is about 1440 across from the middle (class starts
// sit on its edge); an ascendancy spans up to about 1400 from its own middle.
const HOLE = 1300

// The build's ascendancy id ("Monk1"): from PoB's ascendancyInternalId, else
// from its taken nodes. null: none taken.
export function ascendancyIn (tree: Poe2PassiveTree, spec: PobTreeSpec): string | null {
  if (spec.ascendancy && tree.ascendancy(spec.ascendancy)) {
    // A variant (Abyssal Lich) draws its base's nodes.
    return tree.ascendancy(spec.ascendancy)!.asc.variantOf ?? spec.ascendancy
  }
  for (const id of spec.nodes ?? []) {
    const asc = tree.node(id)?.asc
    if (asc) return asc
  }
  return null
}

const baseNodes = new WeakMap<Poe2PassiveTree, Map<number, TreeNode>>()

export function placedNodes (tree: Poe2PassiveTree, asc: string | null): Map<number, TreeNode> {
  let base = baseNodes.get(tree)
  if (!base) {
    base = toTreeNodes(tree)
    baseNodes.set(tree, base)
  }
  if (!asc) return base
  const mine = [...base.values()].filter(n => n.asc === asc)
  if (!mine.length) return base
  const cx = mine.reduce((s, n) => s + n.x, 0) / mine.length
  const cy = mine.reduce((s, n) => s + n.y, 0) / mine.length
  const span = Math.max(1, ...mine.map(n => Math.hypot(n.x - cx, n.y - cy)))
  const k = Math.min(1, HOLE / span)
  const out = new Map(base)
  for (const n of mine) out.set(n.id, { ...n, x: (n.x - cx) * k, y: (n.y - cy) * k, placed: true })
  return out
}

// Drawn size in tree units; 0: not drawn (other ascendancies, masteries).
export function nodeRadius (n: TreeNode): number {
  if ((n.kind === 'asc' || n.kind === 'ascstart') && !n.placed) return 0
  if (n.kind === 'mastery') return 0
  if (n.kind === 'asc') return n.name ? 60 : 40
  return NODE_RADIUS[n.kind] ?? 0
}

const ATTRIBUTE = { str: 'Strength', dex: 'Dexterity', int: 'Intelligence' } as const

// "+5 to any Attribute" reads as the attribute PoB picked for it.
export function withAttributes (nodeOf: (id: number) => TreeNode | undefined, picks: PobTreeSpec['attributes']): (id: number) => TreeNode | undefined {
  if (!picks) return nodeOf
  return (id) => {
    const n = nodeOf(id)
    const pick = picks[id]
    if (!n || !pick) return n
    return { ...n, stats: n.stats.map(s => s.replace(/\bany Attribute\b/, ATTRIBUTE[pick])) }
  }
}
