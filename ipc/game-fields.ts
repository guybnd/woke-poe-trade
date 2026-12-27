// The settings a tool keeps apart for PoE 1 and PoE 2 (shared/swap-game-fields.ts
// in the renderer): the top level of its widget has the game `fieldsGame` says,
// the other game's are under `byGame`.

export const LOOT_GAME_FIELDS = [
  'folder', 'sourceName', 'sourceOnline', 'sourceTitle', 'saveMode', 'edits', 'fallbackAreaLevel',
  'buildRules', 'savedBuildSig', 'savedExtraSig', 'savedLootSig', 'savedDefaultsSig', 'savedUserSig', 'savedPricesAt', 'savedPricesLeague',
  'noApp', 'savedSettings', 'savedStepTs', 'savedLevel', 'priceTiers', 'safetyNet', 'history',
  'neversink', 'ownBase', 'ownBaseSavePending', 'strictAuto', 'rules', 'presets', 'netDismissed',
  'timeline', 'noticesOff', 'noticesSeen', 'profiles', 'activeProfile', 'lastProfileId', 'lootFresh'
] as const

export const POB_GAME_FIELDS = [
  'buildsDir', 'pobExe', 'pinned', 'activeBuild', 'followChars', 'followOff', 'loadouts',
  'unlinkedSets', 'tradeFolders', 'buildOrder', 'sortBy', 'folders', 'folderOrder', 'closedFolders', 'myNotes'
] as const

const FIELDS: Record<string, readonly string[]> = { 'woke-loot-filter': LOOT_GAME_FIELDS, 'woke-pob-builds': POB_GAME_FIELDS }

type Obj = Record<string, unknown>
export const gameOfFields = (w: Obj): string => typeof w.fieldsGame === 'string' ? w.fieldsGame : 'poe1'

/** The same widget with `game`'s settings at its top level, whichever page saved it. */
export function withGameOnTop (w: Obj, game: string): Obj {
  const fields = FIELDS[String(w.wmType)]
  const was = gameOfFields(w)
  if (!fields || was === game) return w
  const { [game]: back, ...others } = (w.byGame ?? {}) as Record<string, Obj | undefined>
  const out: Obj = { ...w }
  const kept: Obj = {}
  for (const k of fields) {
    if (out[k] !== undefined) kept[k] = out[k]
    if (back?.[k] !== undefined) out[k] = back[k]
    else delete out[k]
  }
  out.byGame = { ...others, [was]: kept }
  if (game === 'poe1') delete out.fieldsGame
  else out.fieldsGame = game
  return out
}
