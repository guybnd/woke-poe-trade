// How Client.txt area ids read, for the game this start. PoE 1's rules are the
// ones in map-areas.ts, campaign/log-parse.ts, session-story/story.ts and
// session-story/map-log.ts; with no rules set they run as they always did.
// PoE 2 sets its own at start (poe2/area-rules.ts, from its area table), so
// Session story counts waystone maps and hideout time there.
// Kept free of imports: the files above are in startup JS.
export interface AreaRules {
  // A map run from the map device.
  isMap: (areaId: string) => boolean
  // An area reached from inside a map: its time is the map's.
  isSide: (areaId: string) => boolean
  // A boss arena (PoE 2's pinnacles and citadels): a fight, not a map. PoE 1
  // reads its arenas from boss-areas.ts.
  isBoss?: (areaId: string) => boolean
  // A town, hideout or hub: time there is hideout time.
  isTownLike: (areaId: string) => boolean
  // Endgame play out of maps (boss arenas, league areas).
  isEndgame: (areaId: string, areaLevel: number) => boolean
  // A map's name from its area id.
  mapName: (areaId: string) => string
  // "T15", or "Level 82". `name`: the map's, when known (PoE 2's league
  // areas have a level of their own, not a waystone tier).
  tierText: (areaLevel: number, name?: string) => string
  // The item a map run shows as (its icon).
  mapItem: (name: string, areaLevel?: number) => string
  // A map run that is no item (PoE 2's league castles): its hover is its name
  // and run, never an item's price.
  notItem?: (name: string) => boolean
}

let rules: AreaRules | null = null

// null: back to PoE 1's.
export function useAreaRules (r: AreaRules | null): void { rules = r }
export function areaRules (): AreaRules | null { return rules }
