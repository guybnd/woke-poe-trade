// PoE 2's campaign for the Campaign tool (WOKEPOET-729): Exile-UI's PoE 2 act
// tracker guide (MIT, see LICENSE-exile-ui.txt), rewritten into the route
// syntax PoE 1's route uses by scripts/build-poe2-route.mjs, so the same
// parser and step rules run it. Client.txt's area lines ("G1_4") move it on.
//
// Its own chunk: loaded only in PoE 2 (campaign/campaign-game.ts). The route
// itself is data (public/data/poe2/campaign-route.json), fetched on first use,
// so it isn't JS at all.
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { shallowRef } from 'vue'
import { loadPoe2Areas } from '@/assets/data/poe2/areas'
import { withZoneActs } from './zone-list'
import { DEFAULT_ROUTE_OPTIONS, parseRoute } from '../../campaign/route-parse'
import type { AreaRow, Route, RouteData, RouteOptions } from '../../campaign/route-parse'
import type { CampaignGame, LevelPill } from '../../campaign/campaign-game'

export interface Poe2RouteFile {
  source: string
  commit: string
  start: [string, string]
  areas: Record<string, AreaRow>
  // Exile-UI's suggested character levels per zone: [lowest, highest].
  recommend: Record<string, [number, number]>
  route: string
  // Acts past 4 are a plain zone list (zone-list.ts), not the guide's steps.
  listed?: boolean
  // Which acts the list is (zone-list.ts).
  listedActs?: number[]
}

const EMPTY: Poe2RouteFile = { source: '', commit: '', start: ['G1_1', 'G1_town'], areas: {}, recommend: {}, route: '' }
let file = EMPTY
export const poe2RouteData: RouteData = { areas: {}, quests: {}, killWaypoints: {}, start: EMPTY.start }
let byLower = new Map<string, string>()
// Set once the file is in: Ctrl+Space's zone cards follow it.
export const poe2RouteLoaded = shallowRef(false)
// Raised with each route put in use, so one already shown follows new data.
const routeRev = shallowRef(0)

// Puts the route file in use (loadPoe2Campaign, tests).
export function usePoe2Route (f: Poe2RouteFile) {
  file = f
  poe2RouteData.areas = f.areas
  poe2RouteData.start = f.start
  // Client.txt writes ids as the game files do ("G1_town", "P1_Town"); match
  // any case, so a log that differs still finds its area.
  byLower = new Map(Object.keys(f.areas).map(id => [id.toLowerCase(), id]))
  cache.clear()
  POE2_CAMPAIGN.firstArea = f.start[0]
  poe2RouteLoaded.value = true
  routeRev.value++
}

let loading: Promise<CampaignGame> | null = null
onSharedDataChange(() => {
  loading = null
  if (poe2RouteLoaded.value) loadPoe2Campaign().catch(() => {})
})
// The route file, fetched once (again after a failed fetch).
export function loadPoe2Campaign (): Promise<CampaignGame> {
  if (!loading) {
    const mine: Promise<CampaignGame> = loading = fetch(dataFileUrl('poe2/campaign-route.json'))
      .then(r => {
        if (!r.ok) throw new Error(`campaign-route.json: HTTP ${r.status}`)
        return r.json() as Promise<Poe2RouteFile>
      })
      // Without the area table: the guide as it is.
      .then(async f => await loadPoe2Areas().then(a => withZoneActs(f, a.file.areas)).catch(() => f))
      // Newer data since: that read is the one to use.
      .then(f => { if (loading === mine || !poe2RouteLoaded.value) usePoe2Route(f); return POE2_CAMPAIGN })
      .catch(e => { if (loading === mine) loading = null; throw e })
  }
  return loading
}
export function poe2AreaId (logId: string): string {
  return byLower.get(logId.toLowerCase()) ?? logId
}

export function poe2ActOf (areaId: string): number | null {
  const row = file.areas[poe2AreaId(areaId)]
  if (row && row[1] > 0) return row[1]
  // A campaign id the route doesn't list (a side area, a new zone).
  let m = /^G(\d)_/i.exec(areaId)
  if (m) return Number(m[1])
  m = /^P(\d)_/i.exec(areaId)
  return m ? 20 + Number(m[1]) : null
}

// Exile-UI's suggested character levels for a zone.
export function poe2Recommend (areaId: string): [number, number] | null {
  return file.recommend[poe2AreaId(areaId)] ?? null
}

const isPoe2Town = (areaId: string) => /_town$/i.test(areaId)

// Acts are 1-6, Early Access interludes 21-23 (20 + the interlude).
export function poe2ActLabel (act: number | null): string {
  if (act == null) return ''
  return act > 20 ? `Interlude ${act - 20}` : `Act ${act}`
}

// Maps (waystones and the rest) mean past the campaign; a campaign zone
// that isn't a town means levelling (a new character, or an alt).
export function poe2AsleepAfter (asleep: boolean, areaId: string): boolean {
  if (/^Map/i.test(areaId)) return true
  if (poe2ActOf(areaId) != null && !isPoe2Town(areaId)) return false
  return asleep
}

// PoE 2's XP penalty isn't published, so no XP percentage: how far your
// level is from the area's, and Exile-UI's suggested levels for the zone.
// Amber below them: under-levelled for the zone.
export function poe2LevelPill (charLevel: number, areaLevel: number, areaId: string, nextZone: boolean): LevelPill {
  const diff = charLevel - areaLevel
  const sign = diff > 0 ? '+' : diff < 0 ? '−' : '±'
  const gap = `${sign}${Math.abs(diff)}`
  const rec = file.recommend[poe2AreaId(areaId)]
  const name = file.areas[poe2AreaId(areaId)]?.[0]
  const where = nextZone ? `the next zone${name ? `, ${name},` : ''}` : (name ?? 'this area')
  const title = `Area level ${areaLevel}: you are ${diff > 0 ? `${diff} over` : diff < 0 ? `${-diff} under` : 'level with'} ${where}.` +
    (rec ? ` Suggested character level there: ${rec[0]}–${rec[1]} (Exile-UI's guide).` : '')
  if (!rec) return { band: 'safe', diff, label: gap, chip: gap, title }
  return { band: charLevel < rec[0] ? 'edge' : 'safe', diff, label: `${gap} · ${rec[0]}–${rec[1]}`, chip: `${rec[0]}–${rec[1]}`, title }
}

const cache = new Map<string, Route>()
function poe2Route (opts: RouteOptions): Route {
  // With the revision, so what shows the route is worked out again when it changes.
  const key = `${opts.leagueStart}|${routeRev.value}`
  let route = cache.get(key)
  if (!route) {
    route = parseRoute([file.route], poe2RouteData, opts)
    cache.set(key, route)
  }
  return route
}

export const POE2_CAMPAIGN: CampaignGame = {
  id: 'poe2',
  route: poe2Route,
  data: poe2RouteData,
  areaName: id => file.areas[poe2AreaId(id)]?.[0] ?? id,
  actOf: poe2ActOf,
  isTown: isPoe2Town,
  firstArea: EMPTY.start[0],
  actLabel: poe2ActLabel,
  actShort: act => (act > 20 ? `I${act - 20}` : `A${act}`),
  asleepAfter: poe2AsleepAfter,
  levelPill: poe2LevelPill,
  areaId: poe2AreaId,
  lateActs: () => {
    const { actStarts } = poe2Route({ ...DEFAULT_ROUTE_OPTIONS, leagueStart: true })
    return actStarts.has(5) ? (file.listed ? 'list' : 'guide') : ''
  },
  edition: () => file.commit,
  listedActs: () => file.listedActs ?? [],
  source: { name: 'Exile-UI', url: 'https://github.com/Lailloken/Exile-UI' },
  options: ['leagueStart']
}
