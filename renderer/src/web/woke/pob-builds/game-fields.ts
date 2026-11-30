// PoE 1 and PoE 2 each have their own Path of Building and builds folder, so
// the PoB builds tool keeps its folder, exe and every per-build setting (pins,
// the active build, order, notes) per game. The tool's code reads them at the
// top level as always: at startup the top level is swapped to this start's
// game, the other game's kept aside under `byGame`. `fieldsGame` says whose
// the top level is, so whichever window saves the config next, the two never
// mix. A config that never ran PoE 2 has no `fieldsGame` and is left exactly
// as it is.
import { toRaw } from 'vue'
import type { Game } from '../game-profile'

export const POB_GAME_FIELDS = [
  'buildsDir', 'pobExe', 'pinned', 'activeBuild', 'followChars', 'followOff', 'loadouts',
  'unlinkedSets', 'tradeFolders', 'buildOrder', 'sortBy', 'folders', 'folderOrder', 'closedFolders', 'myNotes'
] as const

type Fields = Partial<Record<typeof POB_GAME_FIELDS[number], unknown>>

export interface GameFieldsWidget extends Fields {
  wmType: string
  fieldsGame?: Game
  byGame?: Partial<Record<Game, Fields>>
}

// A game's first start: an empty list in PoB's own folder.
const FRESH: Fields = { buildsDir: '', pobExe: '', pinned: [], activeBuild: null, followChars: {}, followOff: [], loadouts: {} }

export function swapGameFields (w: GameFieldsWidget, game: Game): boolean {
  const was = w.fieldsGame ?? 'poe1'
  if (was === game) return false
  const kept: Fields = {}
  const back = w.byGame?.[game] ?? FRESH
  for (const k of POB_GAME_FIELDS) {
    if (w[k] !== undefined) kept[k] = w[k]
    // undefined leaves the saved file (JSON drops it).
    w[k] = back[k] !== undefined ? structuredClone(toRaw(back[k])) : undefined
  }
  const others = Object.entries(w.byGame ?? {}).filter(([g]) => g !== game && g !== was)
  w.byGame = Object.fromEntries([...others, [was, kept]])
  if (game === 'poe1') delete w.fieldsGame
  else w.fieldsGame = game
  return true
}

// Every PoB builds widget in the config, for this start's game.
export function swapPobGameFields (widgets: readonly GameFieldsWidget[], game: Game): boolean {
  let changed = false
  for (const w of widgets) {
    if (w.wmType === 'woke-pob-builds' && swapGameFields(w, game)) changed = true
  }
  return changed
}
