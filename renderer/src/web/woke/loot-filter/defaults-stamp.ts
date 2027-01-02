// What the app ships as defaults for the filter it writes ("update all that
// stuff EXCEPT stuff the user set manually"). When an update changes them,
// the store writes the filter again by itself (store.ts, the savedDefaultsSig
// watch), so players get the new defaults without pressing Save. Your own
// settings are kept: the file is built from them, with the new defaults only
// under what you set.
//
// The base rank table (base-ranks.json, PoE 2's base-ranks2.json) counts by
// itself, and so does the app's version: every update writes the file once,
// so a new rule reaches the game without anyone remembering to raise
// DEFAULTS_V (lineage supports stayed out of the file after the update that
// added them). DEFAULTS_V is still there for a change that must reach the
// file without an update (a dev build).
import type { BaseRankTable } from './base-ranks'

// 2: chancing bases from prices (chancing.ts), on from the start.
// 3: quieter maps. 4: waystones' text by rarity.
export const DEFAULTS_V = 4

// `app`: the running app's version ('' when not known yet). Kept out of the
// list when empty, so a stamp from before it existed differs only by it.
export function defaultsStamp (ranks: BaseRankTable, hash: (text: string) => string, app = ''): string {
  return hash(JSON.stringify([DEFAULTS_V, ranks.x1, ranks.x2, ranks.r1, ranks.r2, ranks.r3, ...(app ? [app] : [])]))
}
