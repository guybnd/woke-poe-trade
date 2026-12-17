// PoE 2's skill lists in Ctrl+Space ("crossbow skills", "minion supports"):
// lookups/skill-lists.ts, shared with PoE 1. A provider of registry.ts.
import { skillData, skillListLookup } from '../lookups/skill-lists'
import type { Poe2SearchProvider } from './registry'

export const provider: Poe2SearchProvider = {
  id: 'skill-lists',
  order: 57,
  lookup: () => {
    const list = skillData()
    return list ? skillListLookup(list) : () => []
  }
}
