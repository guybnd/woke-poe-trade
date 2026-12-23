// 1.0's Acts 5 and 6 before Exile-UI's guide has them: the interludes go and
// each act is a list of its zones, from the game's area table.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { withZoneActs } from '@/web/woke/poe2/campaign/zone-list'
import { POE2_CAMPAIGN, usePoe2Route } from '@/web/woke/poe2/campaign'
import { DEFAULT_ROUTE_OPTIONS, advanceOnEnter, enterListedZone, skipTicked, stepInLateActs, upcoming } from '@/web/woke/campaign/route-parse'
import { parseLogLine } from '@/web/woke/campaign/log-parse'
import type { Poe2Area } from '@/assets/data/poe2/areas'

const read = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2', f), 'utf8'))
// Acts 1-4 as the guide has them, then how it went on before 1.0: into the
// interludes, with no Acts 5 and 6.
const now = read('campaign-route.json')
const guide = {
  ...now,
  areas: { ...now.areas, P1_Town: ['The Refuge', 21, 60, true, true, null, []], P1_1: ['Scorched Farmlands', 21, 60, false, true, 'P1_Town', []], P2_Town: ['The Khari Bazaar', 22, 60, true, true, null, []], P2_3: ['Qimah', 22, 62, false, true, 'P2_Town', []] },
  route: now.route.slice(0, now.route.indexOf('Enter {enter|G5_1}')) + [
    '{generic|Doryani}',
    '#sub Interludes: any order',
    '#ifdef LEAGUE_START',
    '{portal|set} to {enter|P2_Town}',
    '#endif',
    '#section Act 22',
    'Reach {enter|P2_3}',
    '{waypoint|P1_Town}',
    '{generic|Hooded One}: ogham',
    '#section Act 21',
    'Enter {enter|P1_1}',
    ''
  ].join('\n')
}
// The shipped tables, without any Act 5 or 6 the data has gained since.
const early: Record<string, Poe2Area> = Object.fromEntries(Object.entries(read('areas.json').areas as Record<string, Poe2Area>).filter(([, a]) => (a.act ?? 0) < 5))
const zone = (name: string, act: number, level: number, kind: 'act' | 'town' = 'act'): Poe2Area => ({ name, act, level, kind })
const launch: Record<string, Poe2Area> = {
  ...early,
  G5_town: zone('Fifth Town', 5, 60, 'town'),
  G5_10: zone('Tenth Field', 5, 57),
  G5_2: zone('Second Field', 5, 55),
  G5_2b: zone('Second Field', 5, 55),
  G6_1: zone('Sixth Gate', 6, 60)
}
const old = { ...guide, areas: Object.fromEntries(Object.entries(guide.areas as Record<string, [string, number]>).filter(([, row]) => ![5, 6].includes(row[1]))) }

describe('PoE 2 acts with no guide yet', () => {
  it('leaves the guide alone until the game has Act 5', () => {
    expect(withZoneActs(old, early)).toBe(old)
  })

  it.each([true, false])('drops the interludes and lists the new acts in order (league start: %s)', (leagueStart) => {
    const f = withZoneActs(old, launch)
    expect(f.route).not.toMatch(/\{\w+\|P\d_|interlude|ogham/i)
    usePoe2Route(f)
    const route = POE2_CAMPAIGN.route({ ...DEFAULT_ROUTE_OPTIONS, leagueStart })
    expect([...route.actStarts.keys()]).toEqual([1, 2, 3, 4, 5, 6])
    const listed = route.steps.filter(s => s.act >= 5)
    expect(listed.map(s => s.parts.map(p => p.text).join(''))).toEqual(['Enter Second Field', 'Enter Tenth Field', 'Enter Sixth Gate'])
    expect(listed[0].subs[0].map(p => p.text).join('')).toBe('Area level 55')
    // Client.txt moves it on, from Act 4's last step.
    expect(advanceOnEnter(route, listed[0].index, 'G5_2', POE2_CAMPAIGN.data)).toBe(listed[1].index)
    expect(POE2_CAMPAIGN.areaName('G5_town')).toBe('Fifth Town')
    // Acts 1-4 read as before.
    expect(route.steps.filter(s => s.act < 4)).toEqual((usePoe2Route(old), POE2_CAMPAIGN.route({ ...DEFAULT_ROUTE_OPTIONS, leagueStart })).steps.filter(s => s.act < 4))
  })

  it('finds places saved past Act 4 again', () => {
    usePoe2Route(old)
    expect(POE2_CAMPAIGN.lateActs?.()).toBe('')
    usePoe2Route(withZoneActs(old, launch))
    expect(POE2_CAMPAIGN.lateActs?.()).toBe('list')
    const route = POE2_CAMPAIGN.route(DEFAULT_ROUTE_OPTIONS)
    const act5 = route.actStarts.get(5)!
    expect(stepInLateActs(route, 50, 'G2_1')).toBe(50)
    // In the second interlude as the app updated.
    expect(stepInLateActs(route, act5 + 12, 'P2_3')).toBe(act5)
    expect(stepInLateActs(route, act5 + 40, 'G6_1')).toBe(route.steps.length)
  })

  it('lists an act whose areas the guide has, but no steps yet', () => {
    const f = withZoneActs({ ...old, areas: { ...old.areas, G5_2: ['Second Field', 5, 55, false, true, null, []] } }, launch)
    expect(f.route).toContain('#section Act 5\nEnter {enter|G5_2}')
  })

  it('keeps a guide\'s own Act 5 and lists only what it lacks', () => {
    const newer = { ...old, route: old.route + '#section Act 5\nKill {kill|Someone}\n' }
    const f = withZoneActs(newer, launch)
    expect(f.route.startsWith(newer.route)).toBe(true)
    expect(f.route.slice(newer.route.length)).toBe('#section Act 6\nEnter {enter|G6_1}\n#sub Area level 60\n')
  })

  // The pick page's example: Tavakai's Dream entered before Asala's Dream
  // (both level 61) used to tick Asala's off unplayed. Lines in the format
  // PoE 2's Client.txt writes (2026-12-08 copy); 1.0's Act 6 ids from the
  // shipped area table.
  it('ticks only the zone entered on the plain list, nothing in between', () => {
    const all = read('areas.json').areas as Record<string, Poe2Area>
    usePoe2Route(withZoneActs(old, all))
    expect(POE2_CAMPAIGN.listedActs?.()).toEqual([5, 6])
    const route = POE2_CAMPAIGN.route(DEFAULT_ROUTE_OPTIONS)
    const data = POE2_CAMPAIGN.data
    const enter = (line: string) => {
      const ev = parseLogLine(line)
      if (ev?.kind !== 'area') throw new Error(line)
      return ev.areaId
    }
    const stepOf = (id: string) => route.steps.findIndex(s => s.areaAfter === id)
    const act6 = route.actStarts.get(6)!
    expect(route.steps.slice(act6, act6 + 4).map(s => s.areaAfter)).toEqual(['G6_1', 'G6_2', 'G6_3', 'G6_4'])
    let step = act6 + 1 // Corrupted Expanse done: Asala's Dream is next
    let done: number[] = []
    const go = (line: string) => {
      const r = enterListedZone(route, step, enter(line), data, POE2_CAMPAIGN.listedActs!(), done)
      if (!r) throw new Error(`not listed: ${line}`)
      step = r.step
      done = r.done
    }
    go('2026/12/12 09:14:02 31276390 3ef23348 [DEBUG Client 32156] Generating level 61 area "G6_4" with seed 2042305363')
    expect(step).toBe(stepOf('G6_2'))
    expect(done).toEqual([stepOf('G6_4')])
    // On master the guide jumped here: past Asala's and Doryani's Dreams.
    expect(advanceOnEnter(route, act6 + 1, 'G6_4', data)).toBe(stepOf('G6_4') + 1)
    // The card leaves the ticked zone out of what's next.
    expect(upcoming(route, step, 3, done).map(s => s.areaAfter)).toEqual(['G6_2', 'G6_3', 'G6_5'])
    go('2026/12/12 09:31:40 32837703 3ef23348 [DEBUG Client 32156] Generating level 61 area "G6_2" with seed 313563772')
    expect(step).toBe(stepOf('G6_3'))
    go('2026/12/12 09:48:11 33911020 3ef23348 [DEBUG Client 32156] Generating level 61 area "G6_3" with seed 1306292732')
    // Doryani's Dream was the gap: the route moves past Tavakai's too.
    expect(step).toBe(stepOf('G6_5'))
    expect(done).toEqual([])
    // The town and a zone already behind change nothing here.
    expect(enterListedZone(route, step, 'G6_town', data, [5, 6], done)).toBeNull()
    expect(enterListedZone(route, step, 'G6_2', data, [5, 6], done)).toEqual({ step, done: [] })
    // Acts the guide has keep its own rules.
    expect(enterListedZone(route, 10, 'G1_3', data, [5, 6], [])).toBeNull()
    // From Act 4's end, entering Act 5's second zone first: Act 5 starts, its
    // first zone stays to do.
    const act5 = route.actStarts.get(5)!
    const second = route.steps[act5 + 1].areaAfter
    expect(enterListedZone(route, act5 - 1, second, data, [5, 6], [])).toEqual({ step: act5, done: [act5 + 1] })
    // PoE 1 and a guided PoE 2 have no listed acts.
    expect(enterListedZone(route, act5, second, data, [], [])).toBeNull()
  })

  // Review repro: Den of Pleasure (G5_4) left undone used to hold the route in
  // Act 5 while all of Act 6 was played.
  it('a zone left undone in Act 5 doesn’t hold up Act 6', () => {
    usePoe2Route(withZoneActs(old, read('areas.json').areas as Record<string, Poe2Area>))
    const route = POE2_CAMPAIGN.route(DEFAULT_ROUTE_OPTIONS)
    const data = POE2_CAMPAIGN.data
    const acts = POE2_CAMPAIGN.listedActs!()
    const a5 = route.actStarts.get(5)!
    const a6 = route.actStarts.get(6)!
    let step = a5
    let done: number[] = []
    const go = (id: string) => {
      const r = enterListedZone(route, step, id, data, acts, done)!
      step = r.step
      done = r.done
    }
    for (const s of route.steps.slice(a5, a6)) if (s.areaAfter !== 'G5_4') go(s.areaAfter)
    expect(route.steps[step].areaAfter).toBe('G5_4')
    go('G6_1')
    expect(step).toBe(a6 + 1)
    for (const id of ['G6_2', 'G6_3', 'G6_4', 'G6_5', 'G6_6_1']) go(id)
    expect(route.steps[step].areaAfter).toBe('G6_6_2')
    expect(done).toEqual([])
  })

  it('a step moved on by hand skips zones ticked ahead', () => {
    expect(skipTicked(5, [5, 6, 9])).toEqual({ step: 7, done: [9] })
    expect(skipTicked(5, [])).toEqual({ step: 5, done: [] })
  })
})
