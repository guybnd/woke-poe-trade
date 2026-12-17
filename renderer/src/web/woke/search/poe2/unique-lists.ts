// PoE 2's unique lists in Ctrl+Space ("unique crossbow", "chase uniques",
// "boots under 1 div"): lookups/unique-lists.ts, shared with PoE 1. A
// provider of registry.ts.
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { forgetUniques, loadUniques, uniqueListLookup } from '../lookups/unique-lists'
import type { Poe2SearchProvider } from './registry'

onSharedDataChange(forgetUniques)

export const provider: Poe2SearchProvider = {
  id: 'unique-lists',
  order: 55,
  lookup: () => uniqueListLookup(loadUniques())
}
