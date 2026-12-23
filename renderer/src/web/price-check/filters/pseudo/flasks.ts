import { stat } from '@/assets/data'
import { ItemRarity } from '@/parser'
import { ModifierType } from '@/parser/modifiers'
import type { FiltersCreationContext } from '../create-stat-filters'
import { findAndResolveByRef, statToNotFilter } from './utils'

const CHARGE_RECOVERY = stat('#% increased Charge Recovery')
const EFFECT = stat('#% increased effect')

// Increased Charge Recovery is a prefix of its own, and also half of one that
// takes effect away. A search for the first finds the second too, so it asks
// for flasks without the effect line.
export function applyFlaskHybridMod ({ item, filters }: FiltersCreationContext) {
  if (item.rarity !== ItemRarity.Magic) return
  const recovery = filters.findIndex(filter => filter.statRef === CHARGE_RECOVERY)
  if (recovery === -1 || filters.some(filter => filter.statRef === EFFECT)) return

  const type = ModifierType.Explicit
  filters.splice(recovery + 1, 0, statToNotFilter({
    stat: findAndResolveByRef(EFFECT, type, item.category),
    type,
    negateString: true,
    disabled: false
  }))
}
