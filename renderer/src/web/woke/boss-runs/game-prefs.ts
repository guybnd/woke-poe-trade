// Boss runs per game (WOKEPOET-729 brief 20). PoE 2 keeps its own kills,
// rates, run times and prices on the same widget under `poe2`, so the two
// games' bosses never mix and PoE 1's settings stay exactly as they were. In
// PoE 1 this hands back the widget itself. Kept outside a poe2/ folder: it is
// the game switch itself (like trade-searches/game-list.ts).
import { toRaw } from 'vue'
import { isPoe2Data } from '@/assets/data'
import type { BossPrefs } from './calc'
import type { BossRunsWidget, GameBossPrefs } from './widget'

export function emptyBossPrefs (): GameBossPrefs {
  return { selected: '', runSeconds: {}, rates: {}, extraDrops: {}, kills: {}, ownEntry: false, plannedRuns: 0, dropToggles: {}, priceModes: {}, customPrices: {} }
}

// The prefs the current game uses. PoE 2's are made the first time, on the
// raw object, so a computed reading this never mutates what it tracks.
export function gamePrefs (widget: BossRunsWidget, poe2 = isPoe2Data()): BossPrefs & { selected: string } {
  if (!poe2) return widget
  const raw = toRaw(widget)
  if (!raw.poe2 || typeof raw.poe2 !== 'object') raw.poe2 = emptyBossPrefs()
  else {
    // A field added later starts at its default.
    const p = raw.poe2 as unknown as Record<string, unknown>
    for (const [k, v] of Object.entries(emptyBossPrefs())) if (p[k] == null) p[k] = v
  }
  return widget.poe2!
}
