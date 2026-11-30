// Ctrl+Space in PoE 2: campaign zones (poe2/campaign/zones.ts), one card per
// zone with its act, level, suggested levels and the route's steps there.
import type { Poe2SearchProvider } from './registry'
import { zoneCards } from '../../poe2/campaign/zones'

export const provider: Poe2SearchProvider = { id: 'campaign', order: 80, lookup: () => (query) => zoneCards(query) }
