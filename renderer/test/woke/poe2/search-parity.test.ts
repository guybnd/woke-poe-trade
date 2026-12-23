// Ctrl+Space and item tooltip parity fixes for PoE 2 (parity audit, 2026-12-12):
// traps as gear (CS-7), 1.0's gear words in mod tiers, the league's day (CS-9),
// where a unique comes from in its tooltip (CS-10), and 1.0's act zones in the
// campaign table (CS-3, CAMP-5).
import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { buildPoe2Index, categoryLabel, kindOf } from '@/web/woke/search/poe2/cards'
import { poe2ModTierLookup } from '@/web/woke/search/poe2/mod-tiers'
import { poe2Answers } from '@/web/woke/search/poe2/answers'
import { POE2_EXAMPLES } from '@/web/woke/search/poe2/examples'
import { poe2UniqueTip } from '@/web/woke/ui/tooltip/poe2/tip'
import { withZoneActs } from '@/web/woke/poe2/campaign/zone-list'
import { POE2_FIRST_LEAGUE, POE2_FIRST_LEAGUE_AT } from '@/web/price-check/trade/poe2-trade'
import { Poe2ModTiers, type Poe2ModTierFile } from '@/assets/data/poe2/mod-tiers'
import type { Poe2Area } from '@/assets/data/poe2/areas'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const DATA = join(__dirname, '../../../public/data/poe2')
const read = (f: string) => JSON.parse(readFileSync(join(DATA, f), 'utf8'))
const items = readFileSync(join(DATA, 'en/items.ndjson'), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l))
const ctx = (now: number, league: LookupContext['league']): LookupContext => ({ price: () => null, items: [], tools: new Set(), divine: null, now, league })

describe('PoE 2 traps are gear (CS-7)', () => {
  it('a trap base is a base with its kind named', () => {
    const traps = items.filter(i => i.craftable?.category === 'TrapTool')
    expect(traps.length).toBeGreaterThan(10)
    expect(traps.every(t => kindOf(t) === 'base')).toBe(true)
    expect(categoryLabel('TrapTool')).toBe('Trap')
    const index = buildPoe2Index(items)
    expect(index.byName.get(traps[0].name)?.kind).toBe('base')
  })
})

describe('PoE 2 mod tiers know 1.0\'s gear words', () => {
  const lookup = poe2ModTierLookup(new Poe2ModTiers(read('mod-tiers.json') as Poe2ModTierFile))
  const none = ctx(0, null)
  it.each([
    ['trap', /Traps/],
    ['cannon', /Cannons|Crossbows/],
    ['tower', /Shields/],
    ['targe', /Shields/],
    ['crest', /Shields/]
  ])('"%s" keeps that gear', (word, kind) => {
    const cards = lookup(`${word} physical damage`, none)
    expect(cards.length).toBeGreaterThan(0)
    expect(cards.every(c => kind.test(c.sub))).toBe(true)
  })
  it('PoE 1\'s words read as before', () => {
    expect(lookup('ring cold res', none).every(c => /Rings/.test(c.sub))).toBe(true)
  })
})

describe('PoE 2 league day (CS-9)', () => {
  const day3 = POE2_FIRST_LEAGUE_AT + 2.5 * 86400e3
  it('"league" says which day of the league it is', () => {
    const card = poe2Answers('league', ctx(day3, { name: POE2_FIRST_LEAGUE, startedAt: POE2_FIRST_LEAGUE_AT }))
      .find(c => c.id === 'poe2:league-day')!
    expect(card.name).toBe(`Day 3 of ${POE2_FIRST_LEAGUE}`)
    expect(card.sections[0].rows![0]).toMatchObject({ label: 'Started', value: expect.stringMatching(/^1[12] December 2026$/) })
  })
  it('an HC league with no start in the list takes its softcore one\'s', () => {
    const card = poe2Answers('league day', ctx(day3, { name: `HC ${POE2_FIRST_LEAGUE}`, startedAt: null }))
    expect(card.find(c => c.id === 'poe2:league-day')?.name).toBe(`Day 3 of HC ${POE2_FIRST_LEAGUE}`)
  })
  it('no card for a league we have no start for, or before it starts', () => {
    expect(poe2Answers('league', ctx(day3, { name: 'Standard', startedAt: null })).some(c => c.id === 'poe2:league-day')).toBe(false)
    expect(poe2Answers('league', ctx(POE2_FIRST_LEAGUE_AT - 1, { name: POE2_FIRST_LEAGUE, startedAt: POE2_FIRST_LEAGUE_AT })).some(c => c.id === 'poe2:league-day')).toBe(false)
  })
  it('the examples show it, not a countdown that has run out', () => {
    expect(POE2_EXAMPLES.map(e => e.query)).toContain('league')
    expect(POE2_EXAMPLES.map(e => e.query)).not.toContain('countdown')
    expect(poe2Answers('league', ctx(day3, { name: POE2_FIRST_LEAGUE, startedAt: POE2_FIRST_LEAGUE_AT })).length).toBeGreaterThan(0)
  })
})

describe('PoE 2 unique tooltip says where it comes from (CS-10)', () => {
  const uniques = read('uniques.json').uniques as Record<string, Parameters<typeof poe2UniqueTip>[1]>
  const texts = (name: string) => poe2UniqueTip(name, uniques[name]).sections.flat().map(l => l.map(p => p.text).join(''))
  it('a removed unique says it is not in the game', () => {
    const name = Object.keys(uniques).find(n => uniques[n].removed)!
    expect(texts(name)).toContain('Not in the game now')
  })
  it('a unique that never drops says so', () => {
    const name = Object.keys(uniques).find(n => uniques[n].noDrop && !uniques[n].removed)!
    expect(texts(name)).toContain("Doesn't drop")
  })
  it('a plain drop has no such line', () => {
    const name = Object.keys(uniques).find(n => !uniques[n].noDrop && !uniques[n].removed && !uniques[n].restricted)!
    expect(texts(name).some(t => /Doesn't drop|Not in the game|Not a random drop/.test(t))).toBe(false)
  })
})

describe('PoE 2 campaign zones from the area table (CS-3, CAMP-5)', () => {
  const guide = read('campaign-route.json')
  const areas = read('areas.json').areas as Record<string, Poe2Area>
  const file = withZoneActs(guide, areas)
  it('has 1.0\'s zones the guide has no steps for, from the file or the table', () => {
    const { G2_8a: gone, ...fewer } = guide.areas
    expect(gone[0]).toBe('Deshar')
    expect(withZoneActs({ ...guide, areas: fewer }, areas).areas.G2_8a?.[0]).toBe('Deshar')
    expect(file.areas.G2_8a?.[0]).toBe('Deshar')
    expect(file.areas.G3_15?.slice(0, 2)).toEqual(['Library of Kamasa', 3])
    expect(file.areas.G4_14?.[0]).toBe('Brinerot Cove')
    // No login scene or other non-act area.
    expect(file.areas.GallowsLoginFilming).toBeUndefined()
  })
  it('drops the interludes\' zones once the game has none', () => {
    expect(Object.keys(file.areas).filter(id => /^P\d_/.test(id))).toEqual([])
    expect(file.route).not.toMatch(/\{\w+\|P\d_/)
  })
  it('keeps the guide\'s own act zones', () => {
    const own = Object.keys(guide.areas).filter(id => /^G[1-4]_/.test(id))
    expect(own.every(id => file.areas[id])).toBe(true)
  })
})
