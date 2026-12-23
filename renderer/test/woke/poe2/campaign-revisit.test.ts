import fs from 'node:fs'
import path from 'node:path'
import { describe, it, expect, beforeAll } from 'vitest'
import { advanceOnEnter, DEFAULT_ROUTE_OPTIONS, nextTownTrip, stepAfterTrip, stepInLateActs, stepNear } from '@/web/woke/campaign/route-parse'
import type { Route, RouteData, TownTrip } from '@/web/woke/campaign/route-parse'
import { bundledRoute, routeData } from '@/web/woke/campaign/route-data'
import { actFromAreaId } from '@/web/woke/campaign/log-parse'
import { POE2_CAMPAIGN, poe2ActOf, poe2AreaId, usePoe2Route } from '@/web/woke/poe2/campaign'

// The Campaign card's area rules, as WidgetCampaign.vue's apply() runs them:
// the step after each area line of a Client.txt.
function walk (route: Route, data: RouteData, onRoute: (id: string) => boolean, from: number, start: string, areas: string[]) {
  let step = from
  let at = start
  let trip: TownTrip | undefined
  const seen: number[] = []
  for (const to of areas) {
    const moved = { prev: step, step: at === to ? step : advanceOnEnter(route, step, to, data), from: at, to }
    step = stepAfterTrip(moved, trip)
    trip = nextTownTrip(moved, trip, data, onRoute)
    at = to
    seen.push(step)
  }
  return { step, seen }
}

const text = (route: Route, i: number) => route.steps[i].parts.map(p => p.text).join('')

describe('PoE 2: trips back are not progress (Guy\'s 1.0 log, 2026-12-12)', () => {
  let route: Route
  const data = POE2_CAMPAIGN.data
  const onRoute = (id: string) => poe2ActOf(id) != null
  beforeAll(() => {
    usePoe2Route(JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/campaign-route.json'), 'utf8')))
    route = POE2_CAMPAIGN.route(DEFAULT_ROUTE_OPTIONS)
  })
  const at = (s: string) => route.steps.findIndex(st => text(route, st.index) === s)

  // Guy's Act 1, area lines in order from his Client.txt (StevieWondertrap,
  // level 1-15), Conquerors league areas included.
  const LOG = ['G1_1', 'G1_town', 'G1_2', 'G1_4', 'G1_4', 'G1_5', 'G1_5', 'G1_5', 'G1_town', 'Conquerors_ForestCamp', 'G1_town',
    'G1_4', 'G1_6', 'G1_town', 'G1_6', 'G1_7', 'G1_8', 'G1_7', 'G1_town', 'G1_7', 'G1_9', 'G1_7', 'G1_7', 'G1_11', 'G1_12',
    'G1_11', 'G1_11', 'G1_13_1', 'G1_11', 'G1_town', 'G1_12', 'G1_town', 'Conquerors_Village_Offense', 'G1_town', 'G1_13_1',
    'G1_13_2', 'G1_14', 'G1_15', 'G1_town', 'Conquerors_Village_Defence', 'G1_town', 'Conquerors_Prison', 'G1_town', 'G1_15'].map(poe2AreaId)

  it('a portal home from Ogham Manor and back in returns to the Manor\'s step', () => {
    const { step, seen } = walk(route, data, onRoute, 0, 'G1_1', LOG)
    // In town after the first floor the route moved on (it can't tell)...
    expect(text(route, seen[LOG.length - 6])).toBe('Hooded One: follow the...')
    // ...and back in the Manor it is the Manor's again.
    expect(text(route, step)).toBe('Floor 1: kill Candlemass')
  })

  it('dying in the Grelwood doesn\'t jump to its later visit', () => {
    const { seen } = walk(route, data, onRoute, 0, 'G1_1', LOG.slice(0, 5))
    expect(text(route, seen[4])).toBe('Follow 2: glow-roots for waypoint')
  })

  it('dying in Journey\'s End doesn\'t count Hartlin as killed', () => {
    const from = at('Activate waypoint → kill Hartlin')
    expect(from).toBeGreaterThan(0)
    const { step } = walk(route, data, onRoute, from, 'G4_2_2', ['G4_2_2'])
    expect(step).toBe(from)
  })

  it('a trip back to Freythorn doesn\'t skip Ogham Village', () => {
    const from = at('Road points to home: get lute')
    const { step } = walk(route, data, onRoute, from, 'G1_13_1', ['G1_11', 'G1_town', 'G1_12', 'G1_town', 'G1_13_1', 'G1_13_2'].map(poe2AreaId))
    expect(text(route, step)).toBe('Waypoint to Clearfell Encampment')
  })

  it('still follows the route\'s own trips back', () => {
    // Clearfell after the Red Vale's obelisks, then the waypoint back to the Grelwood.
    const from = at('Clear 3 obelisks for runes')
    const { seen } = walk(route, data, onRoute, from, 'G1_5', ['G1_town', 'G1_4'].map(poe2AreaId))
    expect(text(route, seen[0])).toBe('Renly: runed spikes')
    expect(text(route, seen[1])).toBe('Break the 3 runic seals')
  })
})

describe('PoE 2: Act 5 as the guide sends you through it', () => {
  it.each([true, false])('side trips for a waypoint skip nothing (league start: %s)', (leagueStart) => {
    usePoe2Route(JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/campaign-route.json'), 'utf8')))
    const route = POE2_CAMPAIGN.route({ ...DEFAULT_ROUTE_OPTIONS, leagueStart })
    const from = route.steps.findIndex(s => text(route, s.index) === 'Reach plaza with statues')
    const { step, seen } = walk(route, POE2_CAMPAIGN.data, id => poe2ActOf(id) != null, from, 'G5_5',
      ['G5_6', 'G5_5', 'G5_7', 'G5_8_1', 'G5_8_2', 'G5_8_1', 'G5_6', 'G5_town', 'G5_9', 'G5_10', 'G5_11', 'G5_8_2'])
    const next = seen.map(i => text(route, i))
    expect(next.slice(0, 4)).toEqual(['Reach Eternal Pantheon', 'Reach Eternal Pantheon', 'Find gate (far corner)', 'Find 2 side-areas (edge)'])
    expect(next[6]).toBe('Zone is a spiral, reach end')
    expect(text(route, step)).toBe('Find plagued core (edge)')
  })

  it('a place saved on another edition is the nearest step of its zone', () => {
    const route = POE2_CAMPAIGN.route(DEFAULT_ROUTE_OPTIONS)
    const i = route.steps.findIndex(s => s.areaBefore === 'G2_6')
    expect(i).toBeGreaterThan(20)
    expect(route.steps[stepNear(route, i - 7, 'G2_6')].areaBefore).toBe('G2_6')
    expect(stepNear(route, i, 'G2_6')).toBe(i)
    expect(stepNear(route, i, 'MapBluff')).toBe(i)
    // Asala's Dream is only named in a note: the start of Act 6.
    expect(stepInLateActs(route, route.actStarts.get(6)! + 4, 'G6_2', 6)).toBe(route.actStarts.get(6))
  })
})

describe('PoE 1: the same rules', () => {
  it('dying in the Lower Prison doesn\'t skip the town hand-ins', () => {
    const route1 = bundledRoute(DEFAULT_ROUTE_OPTIONS)
    const from = route1.steps.findIndex(st => text(route1, st.index) === 'Waypoint to Lioneye\'s Watch')
    const { step } = walk(route1, routeData, id => actFromAreaId(id) != null, from, '1_1_7_1', ['1_1_7_1'])
    expect(step).toBe(from)
  })

  const route = bundledRoute(DEFAULT_ROUTE_OPTIONS)
  const onRoute = (id: string) => actFromAreaId(id) != null
  const at = (s: string) => route.steps.findIndex(st => text(route, st.index) === s)

  it('a portal home from the Upper Prison and back in returns to its step', () => {
    const from = at('Find Chemist\'s Strongbox')
    const { seen } = walk(route, routeData, onRoute, from, '1_1_7_2', ['1_1_town', '1_1_7_2'])
    expect(seen[0]).toBeGreaterThan(from)
    expect(seen[1]).toBe(from)
  })

  it('a hideout between keeps the trip', () => {
    const from = at('Find Chemist\'s Strongbox')
    const { step } = walk(route, routeData, onRoute, from, '1_1_7_2', ['1_1_town', 'HideoutFelled', '1_1_town', '1_1_7_2'])
    expect(step).toBe(from)
  })

  it('done with the zone, the next one still moves on', () => {
    const from = at('Find Chemist\'s Strongbox')
    const { step } = walk(route, routeData, onRoute, from, '1_1_7_2', ['1_1_town', '1_1_8'])
    expect(text(route, step - 1)).toBe('Waypoint to Prisoner\'s Gate')
  })

  it('dying on the Coast doesn\'t jump to its later visit', () => {
    const from = at('Get waypoint')
    expect(advanceOnEnter(route, from, '1_1_2', routeData)).toBe(from)
  })

  it('the route\'s own waypoint back to the Coast still counts', () => {
    const from = at('Waypoint to The Coast')
    expect(text(route, advanceOnEnter(route, from, '1_1_2', routeData))).toBe('➞ The Tidal Island')
  })
})
