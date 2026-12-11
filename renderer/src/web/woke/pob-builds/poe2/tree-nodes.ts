// PoE 2's passive tree in the shape the PoB builds tool reads (passive-tree.ts
// TreeNode), so its point counts and named nodes (next step, compare, the
// dock card) work in PoE 2 from PoE 2's own tree (WOKEPOET-801's data).
import { loadPoe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import type { Poe2NodeKind, Poe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import type { NodeKind, TreeNode } from '../passive-tree'

const KIND: Record<Poe2NodeKind, NodeKind> = {
  small: 'small', notable: 'notable', keystone: 'key', jewel: 'jewel', mastery: 'mastery', start: 'start', ascstart: 'ascstart'
}

export function toTreeNodes (tree: Poe2PassiveTree): Map<number, TreeNode> {
  const out = new Map<number, TreeNode>()
  for (const n of tree.file.nodes) {
    const asc = n.asc != null && n.kind !== 'ascstart'
    out.set(n.id, {
      id: n.id,
      x: n.x,
      y: n.y,
      // As in PoE 1's data: every ascendancy node is 'asc', and only its
      // notables are named, so lists name them and skip the small ones.
      kind: asc ? 'asc' : KIND[n.kind],
      name: asc && n.kind === 'small' ? '' : n.name,
      stats: n.stats,
      out: [...tree.neighbours(n.id)],
      icon: n.icon,
      group: n.group,
      radius: 0,
      angle: 0,
      ...(n.asc ? { asc: n.asc } : {}),
      ...(n.choiceOf != null ? { option: true as const } : {})
    })
  }
  return out
}

export async function loadNodes (): Promise<Map<number, TreeNode>> {
  return toTreeNodes(await loadPoe2PassiveTree())
}
