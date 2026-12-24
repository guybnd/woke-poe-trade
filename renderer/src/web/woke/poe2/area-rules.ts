// PoE 2's area rules (shared/area-rules.ts), from its area table
// (data/poe2/areas.json): which areas are waystone maps, which are hideouts,
// towns and hubs, and how a map's tier reads. Loaded only in PoE 2
// (web/woke/game.ts). Sessions reads maps and hideout time through these.
//
// Ids the table doesn't know (a newer game version) fall back to the shape of
// the id: "Map..." is a map unless NOT_A_MAP or a side area says otherwise.
import { loadPoe2Areas, type Poe2Areas } from '@/assets/data/poe2/areas'
import { onSharedDataChange } from '../app/live-data'
import { useAreaRules, type AreaRules } from '../shared/area-rules'

// Waystone tiers 1-16 are area levels 65-80. Higher (corrupted, Delirium)
// reads as a level.
const TIER_1_LEVEL = 65
const TOP_TIER = 16

export function poe2TierOf (areaLevel: number): number | null {
  const t = areaLevel - TIER_1_LEVEL + 1
  return t >= 1 && t <= TOP_TIER ? t : null
}

// Reached from inside a map, they go back to it: time there is the map's.
// From a real PoE 2 Client.txt: the Abyssal Depths and their bosses go back to
// the same map (48 of 51), and so does the Delirium boss. Expedition's
// sub-areas too, but not its logbook bosses (ExpeditionSubArea_*Boss), run
// from the hideout, nor the Vaal Ruins (IncursionHub), a hub of its own.
// The act ones are campaign side zones. The death log reads the same list.
const SIDE_RE = /^(?:Abyss_Depths|Abyss_Boss|Delirium_HungerBoss$|ExpeditionSubArea_(?!Kalguur_Act|\w*Boss$))/

// A hideout you can claim ("MapHideoutFelled_Claimable") is run from the map
// device with a waystone first: Guy's PoE 2 log has ten of them at area level
// 66-79. The area table files them as hideouts; they count as maps, their tier
// from the level like any waystone. Read by id alone (the helpers take no
// level); no _Claimable instance below level 65 has been seen.
export function isClaimable (areaId: string): boolean {
  return /^MapHideout\w*_Claimable$/i.test(areaId)
}

// 1.0's league areas (Conquerors of Wraeclast): its castles and points of
// interest count as map runs, but a castle's level is its own (80), not a
// waystone's, and whether the points of interest take a waystone isn't known.
// So they show their area level and their own name, never a waystone tier or
// a waystone's mods (death-recap/poe2/rules.ts).
export function isLeagueRun (areaId: string): boolean {
  return /^Conquerors_/.test(areaId)
}

// Area ids that start with "Map" but aren't a map run from the device:
// hideouts, the boss arenas, the league portal hub, the reliquary vault.
const NOT_A_MAP = /hideout|uberboss|^MapLeaguePortal|^MapVoidReliquary/i

// "MapAlpineRidge" -> "Alpine Ridge", "MapUniqueLake" -> "Lake".
function nameFromId (areaId: string): string {
  const rest = areaId.replace(/^Map(Unique)?_?/i, '').replace(/_+$/, '').replace(/_/g, ' ')
  return rest.replace(/([a-z])([A-Z])/g, '$1 $2').trim() || areaId
}

export function poe2AreaRules (areas: Poe2Areas | null): AreaRules {
  const kind = (id: string) => areas?.kind(id)
  // Map runs know their name, not always their id: the league's areas by name.
  const leagueNames = new Set(Object.entries(areas?.file.areas ?? {}).filter(([id]) => isLeagueRun(id)).map(([, a]) => a.name))
  const isSide = (id: string) => SIDE_RE.test(id)
  const isTownLike = (id: string) => {
    if (isClaimable(id)) return false
    // The Well of Souls: a league hub visited from the hideout between maps.
    if (/^Abyss_Hub$/i.test(id)) return true
    const k = kind(id)
    if (k) return k === 'town' || k === 'hideout' || k === 'hub'
    return /hideout|_town$/i.test(id)
  }
  const isMap = (id: string) => {
    if (isClaimable(id)) return true
    const k = kind(id)
    if (k) return k === 'map' || k === 'unique-map'
    return /^Map/i.test(id) && !NOT_A_MAP.test(id) && !isSide(id)
  }
  const isBoss = (id: string) => {
    const k = kind(id)
    if (k) return k === 'boss' || k === 'pinnacle'
    return /uberboss|_pinnacle$|^BreachDomain|LeagueBoss|_TowerBoss$|_HungerBoss$|^Abyss_Boss|_Vampire_Arena$/i.test(id)
  }
  return {
    isMap,
    isSide,
    isBoss,
    isTownLike,
    isEndgame (id, level) {
      if (isTownLike(id)) return false
      const a = areas?.get(id)
      // Campaign zones never; trials and league areas carry an act tag too but
      // run at endgame levels (Sekhemas, Trial of Chaos), so the level decides.
      if (a && (a.kind === 'act' || a.kind === 'interlude')) return false
      if (a && a.kind !== 'trial' && a.kind !== 'league' && (a.act != null || a.interlude != null)) return false
      if (a && (a.kind === 'boss' || a.kind === 'pinnacle')) return true
      return level >= TIER_1_LEVEL
    },
    mapName: id => areas?.name(id) ?? nameFromId(id),
    tierText (level, name) {
      const t = name && leagueNames.has(name) ? null : poe2TierOf(level)
      return t != null ? `T${t}` : `Level ${level}`
    },
    // The waystone of its tier; out of the tier range, the top or first one.
    // A league area (a castle) is no waystone: its own name.
    notItem: name => leagueNames.has(name),
    mapItem (name, level) {
      if (leagueNames.has(name)) return name
      const t = level == null ? 1 : poe2TierOf(level) ?? (level > TIER_1_LEVEL ? TOP_TIER : 1)
      return `Waystone (Tier ${t})`
    }
  }
}

// At start in PoE 2. Without the table (a failed fetch), the id shapes still work.
// Read again when newer data is downloaded: that comes after this at start.
let watching = false
let reads = 0
let haveTable = false
export async function usePoe2AreaRules (): Promise<void> {
  if (!watching) {
    watching = true
    onSharedDataChange(() => { usePoe2AreaRules().catch(() => {}) })
  }
  const mine = ++reads
  let areas: Poe2Areas | null = null
  try {
    areas = await loadPoe2Areas()
  } catch (e) {
    // Read again for newer data: the table already in use stays.
    if (haveTable) {
      console.warn('[game] PoE 2 area table did not load again', e)
      return
    }
    console.warn('[game] PoE 2 area table did not load; reading area ids by shape', e)
  }
  if (mine !== reads) return
  haveTable = !!areas
  useAreaRules(poe2AreaRules(areas))
}
