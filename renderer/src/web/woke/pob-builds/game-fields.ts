// PoE 1 and PoE 2 each have their own Path of Building and builds folder, so
// the PoB builds tool keeps its folder, exe and every per-build setting (pins,
// the active build, order, notes) per game. The tool's code reads them at the
// top level as always; shared/swap-game-fields.ts swaps them at startup.
import { swapGameFields as swap } from '../shared/swap-game-fields'
import type { GameFieldsHolder } from '../shared/swap-game-fields'
import type { Game } from '../game-profile'

export const POB_GAME_FIELDS = [
  'buildsDir', 'pobExe', 'pinned', 'activeBuild', 'followChars', 'followOff', 'loadouts',
  'unlinkedSets', 'tradeFolders', 'buildOrder', 'sortBy', 'folders', 'folderOrder', 'closedFolders', 'myNotes'
] as const

type Field = typeof POB_GAME_FIELDS[number]
export type GameFieldsWidget = GameFieldsHolder<Field> & { wmType: string }

// A game's first start: an empty list in PoB's own folder.
const FRESH: Partial<Record<Field, unknown>> = { buildsDir: '', pobExe: '', pinned: [], activeBuild: null, followChars: {}, followOff: [], loadouts: {} }

export function swapGameFields (w: GameFieldsWidget, game: Game): boolean {
  return swap(w, game, POB_GAME_FIELDS, FRESH)
}

// Every PoB builds widget in the config, for this start's game.
export function swapPobGameFields (widgets: readonly GameFieldsWidget[], game: Game): boolean {
  let changed = false
  for (const w of widgets) {
    if (w.wmType === 'woke-pob-builds' && swapGameFields(w, game)) changed = true
  }
  return changed
}
