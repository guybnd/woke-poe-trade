// PoE 1 and PoE 2 each have their own loot filter: their own folder, file,
// edits, Loot tab settings, strictness, rules and profiles. The editor's code
// reads them at the top level of the widget as always: at startup the top
// level is swapped to this start's game, the other game's kept aside under
// `byGame` (as the PoB builds tool does, pob-builds/game-fields.ts).
// `fieldsGame` says whose the top level is, so whichever window saves the
// config next, the two never mix. A config that never ran PoE 2 has no
// `fieldsGame` and is left exactly as it is. Hotkeys, the window's place and
// size and the reload settings stay shared.
import { toRaw } from 'vue'
import type { Game } from '../game-profile'

// widget.ts's LOOT_FILTER_TYPE: this file is in the startup bundle, widget.ts isn't.
const LOOT_FILTER_TYPE = 'woke-loot-filter'

export const LOOT_GAME_FIELDS = [
  'folder', 'sourceName', 'sourceOnline', 'sourceTitle', 'saveMode', 'edits', 'lastVersion', 'fallbackAreaLevel',
  'buildRules', 'savedBuildSig', 'savedExtraSig', 'savedClusterSig', 'savedLootSig', 'savedDefaultsSig', 'savedUserSig', 'savedPricesAt', 'savedPricesLeague',
  'noApp', 'savedSourceHash', 'savedSettings', 'savedStepTs', 'savedLevel', 'priceTiers', 'safetyNet', 'history',
  'neversink', 'ownBase', 'ownBaseSavePending', 'strictAuto', 'rules', 'presets', 'healthDismissed', 'netDismissed',
  'ruleNav', 'timeline', 'noticesOff', 'noticesSeen', 'profiles', 'activeProfile', 'lastProfileId', 'lootFresh'
] as const

type Field = typeof LOOT_GAME_FIELDS[number]
type Fields = Partial<Record<Field, unknown>>

export interface LootGameFieldsWidget extends Fields {
  wmType: string
  fieldsGame?: Game
  byGame?: Partial<Record<Game, Fields>>
}

// A game's first start: our own filter. The widget fills in the rest as a
// new install has it when it mounts (normalizeLootFilterWidget), and
// `lootFresh` tells it to turn the Loot tab on (freshGameDefaults).
export function freshLootFields (): Fields {
  return { ownBase: true, lootFresh: true }
}

export function swapLootGameFields (w: LootGameFieldsWidget, game: Game): boolean {
  const was = w.fieldsGame ?? 'poe1'
  if (was === game) return false
  const kept: Fields = {}
  const back = w.byGame?.[game] ?? freshLootFields()
  for (const k of LOOT_GAME_FIELDS) {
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

// Every loot filter widget in the config, for this start's game.
export function swapLootFilterGameFields (widgets: readonly LootGameFieldsWidget[], game: Game): boolean {
  let changed = false
  for (const w of widgets) {
    if (w.wmType === LOOT_FILTER_TYPE && swapLootGameFields(w, game)) changed = true
  }
  return changed
}
