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
export const HOLE = 1300

// The build's ascendancy id ("Monk1"): from PoB's ascendancyInternalId, else
// from its taken nodes. null: none taken.
export function ascendancyIn (tree: Poe2PassiveTree, spec: PobTreeSpec): string | null {
  // A variant (Abyssal Lich) stays itself here: placedNodes draws its base's
  // nodes and reads them as the variant's.
  if (spec.ascendancy && tree.ascendancy(spec.ascendancy)) return spec.ascendancy
  for (const id of spec.nodes ?? []) {
    const asc = tree.node(id)?.asc
    if (asc) return asc
  }
  return null
}

const baseNodes = new WeakMap<Poe2PassiveTree, Map<number, TreeNode>>()

// `asc`: the build's ascendancy id as PoB names it ("Witch3b"). Its class
// and the ascendancy itself read some nodes as others (Witch's own passives
// where Sorceress has hers, Abyssal Lich's over Lich's): those are swapped in.
export function placedNodes (tree: Poe2PassiveTree, asc: string | null): Map<number, TreeNode> {
  let base = baseNodes.get(tree)
  if (!base) {
    base = toTreeNodes(tree)
    baseNodes.set(tree, base)
  }
  const found = asc ? tree.ascendancy(asc) : undefined
  if (!asc || !found) return base
  const drawn = found.asc.variantOf ?? found.asc.id
  const out = new Map(base)
  const swapped = new Set([...Object.keys(found.cls.overrides ?? {}), ...Object.keys(found.asc.overrides ?? {})].map(Number))
  for (const id of swapped) {
    const n = base.get(id)
    const read = tree.nodeIn(id, found.cls.name, found.asc.id)
    if (!n || !read) continue
    out.set(id, { ...n, name: n.kind === 'asc' && n.name === '' ? '' : read.name, stats: read.stats, icon: read.icon })
  }
  const mine = [...out.values()].filter(n => n.asc === drawn)
  const fit = fitAscendancy(mine)
  if (!fit) return out
  const { cx, cy, k } = fit
  for (const n of mine) out.set(n.id, { ...n, x: (n.x - cx) * k, y: (n.y - cy) * k, placed: true })
  return out
}

// Where an ascendancy's nodes sit and how much they shrink to fit the hole.
function fitAscendancy (mine: Array<{ x: number, y: number }>): { cx: number, cy: number, k: number } | null {
  if (!mine.length) return null
  const cx = mine.reduce((s, n) => s + n.x, 0) / mine.length
  const cy = mine.reduce((s, n) => s + n.y, 0) / mine.length
  const span = Math.max(1, ...mine.map(n => Math.hypot(n.x - cx, n.y - cy)))
  return { cx, cy, k: Math.min(1, HOLE / span) }
}

// How much the build's ascendancy shrinks in the middle (1: not at all), so
// its art shrinks with it and frames don't overlap.
export function ascendancyScale (tree: Poe2PassiveTree, asc: string | null): number {
  const found = asc ? tree.ascendancy(asc) : undefined
  if (!found) return 1
  const drawn = found.asc.variantOf ?? found.asc.id
  return fitAscendancy(tree.file.nodes.filter(n => n.asc === drawn))?.k ?? 1
}

// Drawn size in tree units; 0: not drawn (other ascendancies, masteries).
export function nodeRadius (n: TreeNode): number {
  if (n.option) return 0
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
