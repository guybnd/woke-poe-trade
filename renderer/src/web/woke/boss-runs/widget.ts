import type { Widget, Anchor } from '@/web/overlay/widgets'
import type { BossPrefs } from './calc'

export const BOSS_RUNS_TYPE = 'woke-boss-runs'

export type BossSort = 'hour' | 'run' | 'safe'

// One game's boss settings: PoE 1's are the widget itself, PoE 2's its `poe2`
// (game-prefs.ts).
export interface GameBossPrefs extends BossPrefs {
  selected: string
}

export interface BossRunsWidget extends Widget, GameBossPrefs {
  anchor: Anchor
  sort: BossSort
  tier: 'all' | 'uber' | 'pinnacle' | 'nightmare'
  poe2?: GameBossPrefs
}
