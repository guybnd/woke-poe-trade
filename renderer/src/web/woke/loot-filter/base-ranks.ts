// Our own base ranks (base-ranks.json, NeverSink retirement M2), seeded from
// NeverSink 8.21.1: the exotic bases worth about a divine or more (x1) and
// the rest (x2), and the three ranks of rare crafting bases (r1 best).
// Loaded with the filter (store.ts), so startup JS doesn't grow; empty until
// then.
//
// PoE 2 has its own table (poe2/shadow/base-ranks2.json): four ranks of gear
// bases and four of jewellery. The rare score has three ranks, so r3 and r4
// share r3, and jewellery takes the rank of the same number. Its base facts
// (poe2/base-facts2.json) load with it.
import { isPoe2Loot } from './loot-game'
import { setBaseFacts2 } from './base-facts'

export interface BaseRankTable { x1: string[], x2: string[], r1: string[], r2: string[], r3: string[] }

const EMPTY: BaseRankTable = { x1: [], x2: [], r1: [], r2: [], r3: [] }
let table: BaseRankTable | null = null
let table2: BaseRankTable | null = null
let loading: Promise<void> | null = null
let loading2: Promise<void> | null = null

interface Table2 { x1: string[], x2: string[], r1: string[], r2: string[], r3: string[], r4: string[], j1: string[], j2: string[], j3: string[], j4: string[] }
// `fresh`: bases new in 1.0 (poe2/shadow/new-bases10.json). Guy 2026-12-12:
// any of them without a rank yet is rank 3, so nothing hides it by accident.
export function ranks2 (t: Table2, fresh: readonly string[] = []): BaseRankTable {
  const out = { x1: t.x1, x2: t.x2, r1: [...t.r1, ...t.j1], r2: [...t.r2, ...t.j2], r3: [...t.r3, ...t.r4, ...t.j3, ...t.j4] }
  const ranked = new Set([...out.x1, ...out.x2, ...out.r1, ...out.r2, ...out.r3])
  for (const b of fresh) if (!ranked.has(b)) out.r3.push(b)
  return out
}

export function loadBaseRanks (): Promise<void> {
  if (isPoe2Loot()) {
    loading2 ??= Promise.all([import('./poe2/shadow/base-ranks2.json'), import('./poe2/base-facts2.json'), import('./poe2/shadow/new-bases10.json')])
      .then(([r, f, n]) => { table2 = ranks2(r.default as unknown as Table2, n.default.bases); setBaseFacts2(f.default as Record<string, [number, number, number]>) })
      .catch(() => { loading2 = null })
    return loading2
  }
  loading ??= import('./base-ranks.json').then(m => { table = m.default as BaseRankTable }).catch(() => { loading = null })
  return loading
}

// Tests: PoE 2's table without the dynamic import.
export function setBaseRanks2 (t: BaseRankTable | null) { table2 = t }

export const baseRankTable = (): BaseRankTable => (isPoe2Loot() ? table2 : table) ?? EMPTY
