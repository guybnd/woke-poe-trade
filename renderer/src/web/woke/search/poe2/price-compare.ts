// PoE 2's "xp 92 t15", "dps 45-87 1.5", "divine orb history" and "a vs b" in
// Ctrl+Space, shared with PoE 1. A provider of registry.ts.
import { sumsLookup } from '../lookups/both-games'
import type { Poe2SearchProvider } from './registry'

const lookup = sumsLookup('poe2')
export const provider: Poe2SearchProvider = { id: 'price-compare', order: 63, lookup: () => lookup }
