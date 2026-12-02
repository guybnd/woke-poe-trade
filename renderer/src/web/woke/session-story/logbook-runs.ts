// Expedition logbook runs count as maps in Session story (Guy's pick B,
// 2026-12-02): a night of logbooks read as one long break and two hours of
// "Other". Only Session story (the night card, map history, the map toast and
// its Ctrl+Space list) reads them this way. Session story's saved records hold
// them, so readers that want device maps only leave them out by `isLogbookKey`:
// Net worth's runs (run-store.ts), PoE 2's atlas progress and map cards, the
// usual map time. The Drop counter and Death recap count from Client.txt with
// shared/map-runs.ts GAME_RULES.
//
// Area ids from real logs:
// - PoE 2: "ExpeditionLogBook_Tundra" (Frigid Bluffs), and the boss areas a
//   logbook opens, "ExpeditionSubArea_OlrothBoss". Its other sub-areas
//   ("ExpeditionSubArea_Cavern") stay part of the run they were entered from.
// - PoE 1: "ExpeditionKaruiWargraves", "ExpeditionDesertRuins".
import { isFarmedMap, isMapArea } from '../shared/map-areas'
import { staysInRun, type MapRunRules } from '../shared/map-runs'

// Not the Expedition pinnacle (PoE 2's "ExpeditionLeagueBoss", Kalguuran Tomb):
// a boss fight, as Boss runs and the zone kind read it.
export function isLogbookRun (areaId: string): boolean {
  if (/^ExpeditionSubArea_/i.test(areaId)) return /Boss$/i.test(areaId)
  return /^Expedition/i.test(areaId) && !/hub|town|LeagueBoss$/i.test(areaId)
}

function isLogbookSide (areaId: string): boolean {
  // PoE 2's campaign sub-areas ("ExpeditionSubArea_Kalguur_Act1") aren't, as in poe2/area-rules.ts.
  return /^ExpeditionSubArea_(?!Kalguur_Act)/i.test(areaId) && !/Boss$/i.test(areaId)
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
