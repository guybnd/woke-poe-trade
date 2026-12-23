// PoE 2's passive tree in the shape the PoB builds tool reads (passive-tree.ts
// TreeNode), so its point counts and named nodes (next step, compare, the
// dock card) work in PoE 2 from PoE 2's own tree (WOKEPOET-801's data).
import { loadPoe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import type { Poe2NodeKind, Poe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import type { NodeKind, NodeText, TreeNode } from '../passive-tree'

const KIND: Record<Poe2NodeKind, NodeKind> = {
  small: 'small', notable: 'notable', keystone: 'key', jewel: 'jewel', mastery: 'mastery', start: 'start', ascstart: 'ascstart'
}

export function toTreeNodes (tree: Poe2PassiveTree): Map<number, TreeNode> {
  const out = new Map<number, TreeNode>()
  const reads = ownReads(tree)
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
      ...(n.choiceOf != null ? { option: true as const } : {}),
      ...(reads.has(n.id) ? { reads: reads.get(n.id) } : {})
    })
  }
  return out
}

// Node id -> what each class and ascendancy with its own version reads there.
function ownReads (tree: Poe2PassiveTree): Map<number, Record<string, NodeText>> {
  const out = new Map<number, Record<string, NodeText>>()
  const add = (key: string, ids: number[], className: string, asc?: string) => {
    for (const id of ids) {
      const n = tree.nodeIn(id, className, asc)
      if (!n) continue
      const own = out.get(id) ?? {}
      // A small ascendancy node keeps no name, as above.
      own[key] = { name: n.asc != null && n.kind === 'small' ? '' : n.name, stats: n.stats, icon: n.icon }
      out.set(id, own)
    }
  }
  for (const cls of tree.classes) {
    const shared = Object.keys(cls.overrides ?? {}).map(Number)
    add(cls.name, shared, cls.name)
    for (const asc of cls.ascendancies) add(asc.id, [...shared, ...Object.keys(asc.overrides ?? {}).map(Number)], cls.name, asc.id)
  }
  return out
}

export async function loadNodes (): Promise<Map<number, TreeNode>> {
  return toTreeNodes(await loadPoe2PassiveTree())
}
