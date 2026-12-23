// Small parts every rule writer of the loot filter shares: a condition, an
// action, and putting rules into the file.
import type { FilterAction, FilterBlock, FilterCondition, FilterDoc } from './parse'

export const cond = (key: string, op: string, values: ReadonlyArray<string | number>): FilterCondition => ({ key, op, count: null, values: values.map(String) })
export const act = (key: string, ...args: Array<string | number>): FilterAction => ({ key, args: args.map(String) })

export const copyConds = (conds: readonly FilterCondition[]): FilterCondition[] => conds.map(x => ({ ...x, values: [...x.values] }))
export const copyActions = (actions: readonly FilterAction[]): FilterAction[] => actions.map(x => ({ ...x, args: [...x.args] }))

// A rule's list of exact base names.
export const baseTypeCond = (b: Pick<FilterBlock, 'conditions'>): FilterCondition | undefined =>
  b.conditions.find(x => x.key === 'BaseType' && (x.op === '==' || x.op === '='))

// Rules go in at a spot in the file's chunks; they take the line of the rule
// they go above.
export function insertBlocks (doc: FilterDoc, at: number, blocks: FilterBlock[]): void {
  if (!blocks.length) return
  const after = doc.chunks.slice(at).find((ch): ch is FilterBlock => ch.kind === 'block')
  doc.chunks.splice(at, 0, ...blocks)
  const line = after?.line ?? doc.blocks[doc.blocks.length - 1]?.line ?? 1
  blocks.forEach(b => { b.line = line })
  const i = after ? doc.blocks.indexOf(after) : doc.blocks.length
  doc.blocks.splice(i < 0 ? doc.blocks.length : i, 0, ...blocks)
  doc.blocks.forEach((b, k) => { b.index = k })
}

// Where the file's first rule is (its end without one).
export function firstBlockAt (doc: FilterDoc): number {
  const at = doc.chunks.findIndex(ch => ch.kind === 'block')
  return at < 0 ? doc.chunks.length : at
}

export function insertBefore (doc: FilterDoc, anchor: FilterBlock, block: FilterBlock): void {
  const at = doc.chunks.indexOf(anchor)
  if (at >= 0) insertBlocks(doc, at, [block])
}

export function removeBlock (doc: FilterDoc, b: FilterBlock): void {
  doc.chunks.splice(doc.chunks.indexOf(b), 1)
  doc.blocks.splice(doc.blocks.indexOf(b), 1)
  doc.blocks.forEach((x, i) => { x.index = i })
}
