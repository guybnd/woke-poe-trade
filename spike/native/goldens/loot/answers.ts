// What a filter does with items: the rule that decides (its line in the file),
// what it does, and the rules before it that might have.
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import type { MatchResult } from '@/web/woke/loot-filter/match'

export type Answer = [visibility: string, line: number, unsure: number[]]
export const answers = <T>(doc: FilterDoc, items: T[], match: (doc: FilterDoc, item: T) => MatchResult): Answer[] => items.map(i => {
  const m = match(doc, i)
  return [m.visibility, m.final?.block.line ?? 0, m.uncertain.map(u => u.block.line)]
})
