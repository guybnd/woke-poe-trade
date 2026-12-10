// 1.0's Acts 5 and 6 before Exile-UI's guide has them: the interludes go and
// each act is a list of its zones, from the game's area table.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { withZoneActs } from '@/web/woke/poe2/campaign/zone-list'
import { POE2_CAMPAIGN, usePoe2Route } from '@/web/woke/poe2/campaign'
import { DEFAULT_ROUTE_OPTIONS, advanceOnEnter, stepInLateActs } from '@/web/woke/campaign/route-parse'
import type { Poe2Area } from '@/assets/data/poe2/areas'

const read = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2', f), 'utf8'))
const guide = read('campaign-route.json')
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
})
