// What the app ships as defaults for the filter it writes (Guy 2026-12-17:
// "update all that stuff EXCEPT stuff the user set manually"). When an update
// changes them, the store writes the filter again by itself (store.ts, the
// savedDefaultsSig watch), so players get the new defaults without pressing
// Save. Your own settings are kept: the file is built from them, with the new
// defaults only under what you set.
//
// The base rank table (base-ranks.json, PoE 2's base-ranks2.json) counts by
// itself. For any other default the file follows (a tuning table, a list, a
// rule's shape), raise DEFAULTS_V in the same pull request.
import type { BaseRankTable } from './base-ranks'

// 2: chancing bases from prices (chancing.ts), on from the start.
export const DEFAULTS_V = 2

export function defaultsStamp (ranks: BaseRankTable, hash: (text: string) => string): string {
  return hash(JSON.stringify([DEFAULTS_V, ranks.x1, ranks.x2, ranks.r1, ranks.r2, ranks.r3]))
}
