// "megalo", "jewel searcher" or "pale sovereign" in PoE 2's Ctrl+Space: a
// card that opens the Jewel searcher (lookups/megalo.ts, shared with PoE 1),
// on the Pale Sovereign tab when that's asked for. A provider of registry.ts.
import { megaloLookupFor } from '../lookups/megalo'
import type { Poe2SearchProvider } from './registry'

export const poe2MegaloLookup = megaloLookupFor(true)

export const provider: Poe2SearchProvider = { id: 'megalo', order: 75, lookup: () => poe2MegaloLookup }
