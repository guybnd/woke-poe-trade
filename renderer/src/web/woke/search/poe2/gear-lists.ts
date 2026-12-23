// PoE 2's gear lists in Ctrl+Space ("crossbow bases", "ring mods", "spirit"),
// shared with PoE 1. A provider of registry.ts.
import { gearLookup } from '../lookups/both-games'
import type { Poe2SearchProvider } from './registry'

export const provider: Poe2SearchProvider = { id: 'gear-lists', order: 56, lookup: gearLookup }
