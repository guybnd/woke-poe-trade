// What the Campaign tool needs to know about the game it runs in: its route,
// its areas, and how to read an area id. PoE 1's is built in; PoE 2's loads
// as its own chunk (poe2/campaign), only in PoE 2.
import { actFromAreaId, actLabel, isTown } from './log-parse'
import { areaName, bundledRoute, routeData } from './route-data'
import type { Route, RouteData, RouteOptions } from './route-parse'
import { routeAsleepAfter } from './widget'
import type { CampaignProgress, CampaignWidget } from './widget'

// The level pill beside your level, when the game has its own (PoE 2).
export interface LevelPill {
  band: 'safe' | 'edge' | 'penalty'
  diff: number
  label: string
  // The square chip's words (pick C4): PoE 2's suggested range, or the gap.
  chip: string
  title: string
}

export interface CampaignGame {
  id: 'poe1' | 'poe2'
  route: (opts: RouteOptions) => Route
  data: RouteData
  areaName: (areaId: string) => string
  // The route's act number for a campaign area or town, null elsewhere.
  actOf: (areaId: string) => number | null
  isTown: (areaId: string) => boolean
  // Where a new character starts: entering it starts the route over.
  firstArea: string
  actLabel: (act: number | null) => string
  // The dock badge.
  actShort: (act: number) => string
  // Past the campaign (a map), or levelling again (a campaign zone).
  asleepAfter: (asleep: boolean, areaId: string) => boolean
  // PoE 1 leaves it out and the card works out its XP penalty.
  levelPill?: (charLevel: number, areaLevel: number, areaId: string, nextZone: boolean) => LevelPill | null
  // The route's own spelling of an area id from Client.txt (PoE 2: any case).
  areaId?: (logId: string) => string
  // PoE 2: what its acts past 4 are made of ('', a zone list or the guide).
  // A change moves the steps there, so saved places are found again.
  lateActs?: () => string
  // PoE 2: which edition of the guide the route is. A new one renumbers the steps.
  edition?: () => string
  // PoE 2: the acts that are a plain zone list, played in any order.
  listedActs?: () => number[]
  // Credit line in Settings.
  source: { name: string, url: string }
  // Route options Settings offers (PoE 1's bandits, library and league start).
  options: ReadonlyArray<keyof RouteOptions>
}

export const POE1_CAMPAIGN: CampaignGame = {
  id: 'poe1',
  route: bundledRoute,
  data: routeData,
  areaName,
  actOf: actFromAreaId,
  isTown,
  firstArea: '1_1_1',
  actLabel,
  actShort: act => (act === 11 ? 'Epilogue' : `A${act}`),
  asleepAfter: routeAsleepAfter,
  source: { name: 'exile-leveling', url: 'https://github.com/HeartofPhos/exile-leveling' },
  options: ['leagueStart', 'library', 'bandit']
}

// PoE 2's, fetched once.
let poe2: Promise<CampaignGame> | null = null
export function loadCampaignGame (game: 'poe1' | 'poe2'): Promise<CampaignGame> {
  if (game === 'poe1') return Promise.resolve(POE1_CAMPAIGN)
  if (!poe2) {
    poe2 = import('../poe2/campaign').then(m => m.loadPoe2Campaign())
      .catch(e => { poe2 = null; throw e })
  }
  return poe2
}

// One game's progress: PoE 1's on the widget itself (as it always was),
// PoE 2's in `poe2`, so playing one game never moves the other's route.
export function progressFor (w: CampaignWidget, game: 'poe1' | 'poe2', fresh: () => CampaignProgress): CampaignProgress {
  if (game === 'poe1') return w
  if (!w.poe2) w.poe2 = fresh()
  return w.poe2
}
