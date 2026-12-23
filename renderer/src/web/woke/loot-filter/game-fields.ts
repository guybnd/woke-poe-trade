// PoE 1 and PoE 2 each have their own loot filter: their own folder, file,
// edits, Loot tab settings, strictness, rules and profiles. The editor's code
// reads them at the top level of the widget as always;
// shared/swap-game-fields.ts swaps them at startup. Hotkeys, the window's
// place and size and the reload settings stay shared.
import { swapGameFields } from '../shared/swap-game-fields'
import type { GameFieldsHolder } from '../shared/swap-game-fields'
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
export type LootGameFieldsWidget = GameFieldsHolder<Field> & { wmType: string }

// A game's first start: our own filter. The widget fills in the rest as a
// new install has it when it mounts (normalizeLootFilterWidget), and
// `lootFresh` tells it to turn the Loot tab on (freshGameDefaults).
export function freshLootFields (): Partial<Record<Field, unknown>> {
  return { ownBase: true, lootFresh: true }
}

export function swapLootGameFields (w: LootGameFieldsWidget, game: Game): boolean {
  return swapGameFields(w, game, LOOT_GAME_FIELDS, freshLootFields())
}

// Every loot filter widget in the config, for this start's game.
export function swapLootFilterGameFields (widgets: readonly LootGameFieldsWidget[], game: Game): boolean {
  let changed = false
  for (const w of widgets) {
    if (w.wmType === LOOT_FILTER_TYPE && swapLootGameFields(w, game)) changed = true
  }
  return changed
}
