import { STAT_BY_REF_V2, type Stat } from '@/assets/data'
import type { ItemCategory } from '@/parser'
import type { ModifierType } from '@/parser/modifiers'
import { resolveStatGroup } from '@/parser/stat-translations'
import { FilterTag, type InternalTradeId, type StatFilter } from '../interfaces'

/** Which of the stats that share a ref: "100%" and a flag are written as stats of their own. */
type ResolveHint =
  | { expected: 'percent-merge', pick: 'percent' | 'value' }
  | { expected: 'flag-merge', pick: 'flag' | 'value' }

/** The stat with this ref that an item of the category can have as such a mod. */
export function tryFindAndResolveByRef (
  ref: string,
  modType: ModifierType,
  itemCategory: ItemCategory | undefined,
  hint?: ResolveHint
): Stat | undefined {
  const found = STAT_BY_REF_V2(ref)
  if (!found) return undefined

  let stat: Stat | undefined
  if (!('stats' in found)) {
    stat = found
  } else if (found.resolve.strat === 'select' || found.resolve.strat === 'trivial-merge') {
    stat = resolveStatGroup(found, { matchStr: '', itemCategory, modType, roll: undefined })
  } else if (hint?.expected === found.resolve.strat) {
    stat = found.stats[(found.resolve.kind as string[]).indexOf(hint.pick)]
  }
  return stat && modType in stat.trade.ids ? stat : undefined
}

export function findAndResolveByRef (...args: Parameters<typeof tryFindAndResolveByRef>): Stat {
  const stat = tryFindAndResolveByRef(...args)
  if (!stat) throw new Error(`Unexpected stat shape: ${args[0]}`)
  return stat
}

/** A row that asks for items without the stat. */
export function statToNotFilter ({ stat, type, negateString = false, disabled }: {
  stat: Stat
  type: ModifierType
  /** Worded as its opposite ("less" for "more"). */
  negateString?: boolean
  disabled: boolean
}): StatFilter {
  const wording = stat.matchers.find(({ negate = false }) => negate === negateString) ?? stat.matchers[0]
  return {
    tradeId: stat.trade.ids[type],
    statRef: stat.ref,
    text: wording.string,
    tag: type,
    sources: [],
    disabled,
    not: true
  }
}

const groupHead = (id: InternalTradeId, text: string) => ({ disabled }: { disabled: boolean }): StatFilter =>
  ({ tradeId: [id], statRef: text, text, tag: FilterTag.FilterGroup, sources: [], disabled })

/** The head of a group that asks for none of its rows. */
export const metaNotFilter = groupHead('item.not_group', 'Not')
/** The head of a group that asks for at least one of its rows. */
export const metaCountOneFilter = groupHead('item.count_one_group', 'Count (1)')
