// Every item in the game, for Ctrl+Space's rows without a price. Read once,
// and again after a data download.
import { ITEMS_ITERATOR } from '@/assets/data'
import type { BaseType } from '@/assets/data/interfaces'
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { hasUniques } from '../shared/uniques-on-base'
import { searchNamed } from './search'

const NAMESPACES = new Set<BaseType['namespace']>(['ITEM', 'UNIQUE', 'GEM', 'DIVINATION_CARD'])
let all: BaseType[] | null = null
let withUniques: BaseType[] = []
let uniques = new Map<string, BaseType>()
onSharedDataChange(() => { all = null })

export function gameItems (): BaseType[] {
  if (!all) {
    const byName = new Map<string, BaseType>()
    for (const item of ITEMS_ITERATOR('"namespace":"')) {
      if (NAMESPACES.has(item.namespace) && !byName.has(item.name)) byName.set(item.name, item)
    }
    // The data isn't loaded yet: try again on the next search.
    if (!byName.size) return []
    all = [...byName.values()]
    withUniques = all.filter(i => i.namespace === 'ITEM' && hasUniques(i.refName))
    uniques = new Map(all.filter(i => i.namespace === 'UNIQUE').map(i => [i.refName, i]))
  }
  return all
}

/** A unique by its English name. */
export function uniqueByRef (ref: string): BaseType | undefined {
  gameItems()
  return uniques.get(ref)
}

// Only a query naming a few bases: "shagreen" is three, "boots" is dozens.
const BASE_MATCH_MAX = 3
/** The bases a query names that have uniques. */
export function basesWithUniques (query: string): BaseType[] {
  gameItems()
  const bases = searchNamed(withUniques, query, i => i.name, BASE_MATCH_MAX + 1)
  return bases.length > BASE_MATCH_MAX ? [] : bases
}
