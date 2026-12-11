// Death recap in PoE 2 (WOKEPOET-729 wave 2). Loaded with import() only when
// the overlay runs for PoE 2: PoE 1 keeps death-log.ts's own rules.
//
// What differs from PoE 1:
// - Maps are known by the area table (data/poe2/areas.json), not by the id's
//   "Map" prefix: towers, unique maps and the Realmgate all start with "Map".
// - A waystone never names its map, so a check matches by tier alone, like
//   PoE 1's 3.30 maps with no area name: never more than "likely".
// - A waystone's tier sets the map's level: tier + 64 (T1 = level 65, the
//   table's base level for every map; T16 = 80).
import { loadPoe2Areas } from '@/assets/data/poe2/areas'
import type { Poe2Areas } from '@/assets/data/poe2/areas'
import type { AreaRules, CheckMatch, MapCheck } from '../death-log'
import { POE2_SIDE_AREA, isClaimable, isLeagueRun } from '../../poe2/area-rules'

// A check older than this is too likely to be another waystone of that tier.
const CHECK_MAX_AGE_MS = 30 * 60 * 1000
const BASE_LEVEL = 64

// Reached from inside a map, they stay that map's run (poe2/area-rules.ts).
const SIDE_AREA = POE2_SIDE_AREA

export function waystoneFits (tier: number, level: number): boolean {
  return tier >= 16 ? level >= BASE_LEVEL + 16 : level === BASE_LEVEL + tier
}

// The newest waystone checked in the last 30 minutes whose tier fits the map's level.
// A league area (a castle, a point of interest) takes none: no match.
export function matchWaystone (checks: MapCheck[], map: { key?: string, level: number, at: number }): CheckMatch | null {
  if (map.key && isLeagueRun(map.key)) return null
  const fits = checks.filter(c =>
    c.at <= map.at + 1000 &&
    map.at - c.at <= CHECK_MAX_AGE_MS &&
    c.tier != null &&
    waystoneFits(c.tier, map.level))
  if (!fits.length) return null
  const check = fits.reduce((a, b) => b.at >= a.at ? b : a)
  return { check, match: 'likely', candidates: fits.length, byTier: true }
}

export function poe2AreaRules (areas: Poe2Areas): AreaRules {
  return {
    // A claimable hideout is run with a waystone, as Session story counts it.
    isMap: (id) => isClaimable(id) || areas.isMap(id),
    staysInRun: (id) => SIDE_AREA.test(id),
    name: (id) => areas.name(id)
  }
}

// A mod line the stat data couldn't read, without the copy's roll range:
// "+26(26-30)% to ..." -> "+26% to ...".
export function cleanUnknown (text: string): string {
  return text.replace(/(\d+(?:\.\d+)?)\((?:\d+(?:\.\d+)?)-(?:\d+(?:\.\d+)?)\)/g, '$1').replace(/ — Unscalable Value$/, '')
}

export interface Poe2DeathRules {
  areas: AreaRules
  match: typeof matchWaystone
  clean: typeof cleanUnknown
}

export async function loadPoe2DeathRules (): Promise<Poe2DeathRules> {
  const areas = await loadPoe2Areas()
  return { areas: poe2AreaRules(areas), match: matchWaystone, clean: cleanUnknown }
}
