import fs from 'node:fs'
import path from 'node:path'
import { describe, it, expect, beforeAll } from 'vitest'
import { advanceOnEnter, DEFAULT_ROUTE_OPTIONS } from '@/web/woke/campaign/route-parse'
import { POE2_CAMPAIGN, poe2ActOf, poe2AsleepAfter, poe2LevelPill, usePoe2Route } from '@/web/woke/poe2/campaign'
import { buildRoute, classify, convertLine, detoursAsSteps, joinNotes, titleCase } from '../../scripts/build-poe2-route.mjs'

// The route file the app fetches in PoE 2.
beforeAll(() => {
  usePoe2Route(JSON.parse(fs.readFileSync(path.join(__dirname, '../../public/data/poe2/campaign-route.json'), 'utf8')))
})

const data = POE2_CAMPAIGN.data
const text = (step: { parts: Array<{ text: string }> }) => step.parts.map(p => p.text).join('')

// Every zone change the route makes, in order: what a player's Client.txt
// would log walking it.
function walkAll (leagueStart: boolean) {
  const route = POE2_CAMPAIGN.route({ ...DEFAULT_ROUTE_OPTIONS, leagueStart })
  let step = 0
  for (const s of route.steps) {
    if (s.areaAfter !== s.areaBefore) step = advanceOnEnter(route, step, s.areaAfter, data)
  }
  return { route, step }
}

describe('PoE 2 campaign route', () => {
  it('reads Exile-UI\'s guide into steps with PoE 2 area ids', () => {
    const route = POE2_CAMPAIGN.route(DEFAULT_ROUTE_OPTIONS)
    expect(route.steps.length).toBeGreaterThan(200)
    expect(text(route.steps[0])).toBe('Kill The Bloated Miller')
    expect(route.steps[0].areaBefore).toBe('G1_1')
    expect(route.steps[1].areaAfter).toBe('G1_town')
    expect([...route.actStarts.keys()]).toEqual([1, 2, 3, 4, 5, 6])
  })

  it('follows zone changes from the first step to the end', () => {
    for (const leagueStart of [true, false]) {
      const { route, step } = walkAll(leagueStart)
      // Up to the step after the last zone change (the endgame town's steps follow).
      const lastMove = route.steps.findLastIndex(s => s.areaAfter !== s.areaBefore)
      expect(step).toBe(lastMove + 1)
    }
  })

  it('moves on when Client.txt names the next zone', () => {
    const route = POE2_CAMPAIGN.route(DEFAULT_ROUTE_OPTIONS)
    // "Generating level 1 area "G1_town"" after the Miller.
    expect(advanceOnEnter(route, 0, 'G1_town', data)).toBe(2)
    expect(text(route.steps[2])).toContain('Renly')
  })

  it('leaves the league-start extras out of a twink run', () => {
    const fresh = POE2_CAMPAIGN.route({ ...DEFAULT_ROUTE_OPTIONS, leagueStart: true })
    const twink = POE2_CAMPAIGN.route({ ...DEFAULT_ROUTE_OPTIONS, leagueStart: false })
    expect(twink.steps.length).toBeLessThan(fresh.steps.length)
    expect(twink.steps.some(s => text(s).includes('workshop'))).toBe(false)
  })

  it('knows acts, interludes and towns by area id, in any case', () => {
    expect(poe2ActOf('G2_4_1')).toBe(2)
    expect(poe2ActOf('P1_Town')).toBe(21)
    expect(poe2ActOf('p3_2')).toBe(23)
    expect(poe2ActOf('MapHideoutFelled_Claimable')).toBe(null)
    expect(POE2_CAMPAIGN.areaId?.('g1_town')).toBe('G1_town')
    expect(POE2_CAMPAIGN.isTown('G5_town')).toBe(true)
    expect(POE2_CAMPAIGN.actLabel(22)).toBe('Interlude 2')
    expect(POE2_CAMPAIGN.actShort(22)).toBe('I2')
  })

  it('sleeps in maps and wakes in a campaign zone', () => {
    expect(poe2AsleepAfter(false, 'MapBluff')).toBe(true)
    expect(poe2AsleepAfter(true, 'G1_town')).toBe(true)
    expect(poe2AsleepAfter(true, 'G1_2')).toBe(false)
  })

  it('shows the gap to the area level and the suggested levels', () => {
    // The Red Vale: suggested 2-4.
    const under = poe2LevelPill(1, 3, 'G1_5', false)
    expect(under.band).toBe('edge')
    expect(under.label).toBe('−2 · 2–4')
    // The square chip says the range (pick C4); the gap stays in the label and hover.
    expect(under.chip).toBe('2–4')
    expect(poe2LevelPill(4, 3, 'G1_5', false).band).toBe('safe')
    // No suggestion for a town: the gap only.
    expect(poe2LevelPill(5, 15, 'G1_town', false).label).toBe('−10')
    expect(poe2LevelPill(5, 15, 'G1_town', false).chip).toBe('−10')
  })
})

describe('Exile-UI guide lines', () => {
  const idOf = new Map([['g1_town', 'G1_town'], ['g1_4', 'G1_4'], ['g1_3', 'G1_3']])

  it('turns a step into route fragments', () => {
    expect(convertLine('kill (img:checkpoint) beira || enter areaidg1_4 ;; the grelwood', idOf, { moves: true }))
      .toBe('Kill {kill|Beira} → enter {enter|G1_4}')
    expect(convertLine('(img:portal) to areaidg1_town ;; clearfell encampment', idOf, { moves: true }))
      .toBe('{portal|set} to {enter|G1_town}')
    expect(convertLine('(img:waypoint) to areaidg1_4 ;; the grelwood', idOf, { moves: true })).toBe('{waypoint|G1_4}')
    expect(convertLine('(img:quest_2) renly: (img:skill) || enter areaidg1_4', idOf, { moves: true }))
      .toBe('{generic|Renly}: {quest_text|Uncut Skill Gem} → enter {enter|G1_4}')
  })

  it('only names areas in notes', () => {
    expect(convertLine('(img:skill2) arena:devourer in areaidg1_3 ;; mud burrow', idOf, { moves: false }))
      .toBe('{quest_text|Uncut Skill Gem} {arena|Devourer} in {area|G1_3}')
  })

  it('sorts lines into steps, notes and league-start extras', () => {
    expect(classify('leaguestart: optional: check vendors')).toEqual({ kind: 'optional', cond: 'LEAGUE_START', text: 'check vendors' })
    expect(classify('twinkrun: enter areaidg1_11')).toEqual({ kind: 'step', cond: '!LEAGUE_START', text: 'enter areaidg1_11' })
    expect(classify('(hint)__ follow the river')).toEqual({ kind: 'hint', cond: null, text: 'follow the river' })
    expect(classify('(hint)_ - (quest:optionals) setting turns them on/off')).toBe(null)
  })

  it('leaves out lines about the guide itself and its icons', () => {
    for (const l of ['<guide_is_ready_for_1.0_>', '(hint)_ - semi-optimized route for a5+6', 'how to: rough world-map guidance',
      '(color:ff8000)info: (quest:optional) loot (img:trans) (img:exa)', '(hint)__ has to be turned on in the settings']) {
      expect(classify(l), l).toBe(null)
    }
    expect(classify('kill the_bloated_miller')).toEqual({ kind: 'step', cond: null, text: 'kill the_bloated_miller' })
  })

  it('tells an NPC from what they hold, and an arena from its icon', () => {
    const say = (l: string) => convertLine(l, idOf, { moves: true })
    expect(say("(img:quest_2) the beast's loot || (img:quest_2) doryani")).toBe("{generic|The Beast}'s loot → {generic|Doryani}")
    expect(say('(img:quest_2) ship: areaidg1_4 ;; ngakanu')).toBe('Ship: {enter|G1_4}')
    expect(say('(img:quest_2) elwynian: (quest:vial_(+max_hp))')).toBe('{generic|Elwynian}: {quest_text|vial (+max hp)}')
    expect(say('find (img:arena) arena below: (img:quest_2) essie')).toBe('Find arena below: {generic|Essie}')
    expect(say('kill jamanra || use (img:arena) stairs')).toBe('Kill {kill|Jamanra} → use arena stairs')
    expect(say('areaidg1_4 ;; ziggurat refuge')).toBe('Enter {enter|G1_4}')
  })

  it('puts a note broken over two lines back together', () => {
    const hint = (text: string) => ({ kind: 'hint', cond: null, text })
    expect(joinNotes([hint('skip (img:arena) areaidg1_4 if ;; den of pleasure'), hint('you find it along the way')]))
      .toEqual([hint('skip (img:arena) areaidg1_4 if you find it along the way')])
    const apart = [hint('follow the statues'), hint('enter side-area 2')]
    expect(joinNotes(apart)).toEqual(apart)
  })

  it('makes a trip for a waypoint a step after the notes around it', () => {
    const trip = classify('(hint)_ - (img:in-out2) areaidg1_3 for (img:waypoint) ;; mud burrow')!
    expect(trip.kind).toBe('detour')
    const note = { kind: 'hint', cond: null, text: 'follow the statues' }
    const next = { kind: 'step', cond: null, text: 'reach areaidg1_4' }
    expect(detoursAsSteps([trip, note, next])).toEqual([note, { ...trip, kind: 'step' }, next])
    expect(convertLine(trip.text, idOf, { moves: true })).toBe('Enter {enter|G1_3} for {waypoint_get}')
  })

  it('gives a note for both modes to both, above a step of one mode', () => {
    const route = buildRoute([[['optional: check the camp', 'leaguestart: find the map', 'enter areaidg1_4']]], idOf, 'G1_3')
    expect(route.split('\n').filter(l => l.includes('camp'))).toHaveLength(2)
    expect(route).toContain('#ifndef LEAGUE_START\n#sub Optional: Check the camp\n#endif')
  })

  it('title-cases boss names', () => {
    expect(titleCase('queen_of_filth')).toBe('Queen of Filth')
  })
})

describe('Ctrl+Space campaign zones', () => {
  it('finds a zone with its act, levels and route steps', async () => {
    const { zoneCards } = await import('@/web/woke/poe2/campaign/zones')
    const [card] = zoneCards('grelwood')
    expect(card.name).toBe('The Grelwood')
    expect(card.sub).toContain('Act 1')
    expect(card.sections[0].rows?.some(r => r.label === 'Suggested character level')).toBe(true)
    expect(card.sections[1].text?.join(' ')).toContain('Red Vale')
    expect(zoneCards('gr')).toEqual([])
  })

  it('loads as a PoE 2 Ctrl+Space provider', async () => {
    const { provider } = await import('@/web/woke/search/poe2/campaign')
    expect(provider.id).toBe('campaign')
    expect(provider.lookup()('kingsmarch', {} as never)[0].name).toBe('Kingsmarch')
  })
})
