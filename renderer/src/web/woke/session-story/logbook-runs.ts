// Expedition logbook runs count as maps in Session story (Guy's pick B,
// 2026-12-02): a night of logbooks read as one long break and two hours of
// "Other". Only Session story (the night card, map history, the map toast and
// its Ctrl+Space list) reads them this way; the Drop counter, Death recap and
// Net worth keep counting device maps only (shared/map-runs.ts GAME_RULES).
//
// Area ids from real logs:
// - PoE 2: "ExpeditionLogBook_Tundra" (Frigid Bluffs), and the boss areas a
//   logbook opens, "ExpeditionSubArea_OlrothBoss". Its other sub-areas
//   ("ExpeditionSubArea_Cavern") stay part of the run they were entered from.
// - PoE 1: "ExpeditionKaruiWargraves", "ExpeditionDesertRuins".
import { isFarmedMap, isMapArea } from '../shared/map-areas'
import { staysInRun, type MapRunRules } from '../shared/map-runs'

export function isLogbookRun (areaId: string): boolean {
  if (/^ExpeditionSubArea_/i.test(areaId)) return /Boss$/i.test(areaId)
  return /^Expedition/i.test(areaId) && !/hub|town/i.test(areaId)
}

function isLogbookSide (areaId: string): boolean {
  return /^ExpeditionSubArea_/i.test(areaId) && !/Boss$/i.test(areaId)
}

export const STORY_RULES: MapRunRules = {
  isMap: id => isMapArea(id) || isLogbookRun(id),
  staysInRun: id => staysInRun(id) || isLogbookSide(id),
  isFarmed: id => isFarmedMap(id) || isLogbookRun(id)
}

// The item a logbook run shows as (its icon and tooltip).
export const LOGBOOK_ITEM = 'Expedition Logbook'

// The area id of a run's key ("ExpeditionLogBook_Tundra:970789879").
export function isLogbookKey (key: string): boolean {
  const i = key.lastIndexOf(':')
  return isLogbookRun(i < 0 ? key : key.slice(0, i))
}
