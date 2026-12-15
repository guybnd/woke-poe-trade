// PoE 2: a unique's granted skill level and item level (Guy 2026-12-15, Screamcatcher):
// skill rows read "(Max Level 18)", ticked when the level stands out; an item level
// chip on skill-granting uniques; folding sections; the listing tooltip and columns.
import { describe, it, expect, beforeAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS, parseSkillLine } from '@/web/price-check/filters/poe2/rows'
import { foldOf, autoOpen } from '@/web/price-check/filters/folds'
import { listingTipItem, type ListingItem } from '@/web/woke/price-insight/listing-tip'
import { pickStatColumns, listingStatValue } from '@/web/woke/price-insight/stat-columns'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

function rowsOf (text: string) {
  const item = parseItem(text)
  const out = createPresets(item, OPTS)
  const preset = out.presets.find(p => p.id === out.active)!
  return { item, preset, stats: preset.stats as StatFilter[] }
}
const SCREAM = () => fixture('poe2/UniqueScreamcatcher.txt')
const row = (stats: StatFilter[], tradeId: string) => stats.find(s => s.tradeId?.[0] === tradeId)

// Screamcatcher as the trade site lists it.
const LISTED: ListingItem = {
  name: 'Screamcatcher',
  typeLine: 'Roaring Staff',
  frameType: 3,
  ilvl: 82,
  sockets: [{ group: 0, sColour: '', type: 'rune' }, { group: 1, sColour: '', type: 'rune' }],
  grantedSkills: [
    { name: 'Grants Skill', values: [['Level 18 [Unleash|Unleash]', 0]] },
    { name: 'Grants Skill', values: [['Level 18 Eternal Screams (Max Level 18)', 0]] }
  ],
  explicitMods: ['94% more Spell Damage', '+30 to Intelligence']
}

describe('PoE 2: granted skill level and item level', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    usePoe2PriceRows(POE2_PRICE_ROWS)
  })

  it('reads a skill line with its cap', () => {
    expect(parseSkillLine('Level 17 Eternal Screams (Max Level 18)')).toEqual({ name: 'Eternal Screams', level: 17, max: 18 })
    expect(parseSkillLine('Level 17 Unleash')).toEqual({ name: 'Unleash', level: 17, max: undefined })
    expect(parseSkillLine('Spear Throw')).toBeNull()
  })

  it('Screamcatcher gets a row for both skills, Eternal Screams included, unticked below the cap', () => {
    const { stats } = rowsOf(SCREAM())
    expect(row(stats, 'skill.unleash')).toMatchObject({ text: 'Grants Skill: Unleash', disabled: true, fold: 'skill', roll: { value: 17, min: 17 } })
    expect(row(stats, 'skill.eternal_screams')).toMatchObject({ text: 'Grants Skill: Eternal Screams', disabled: true, fold: 'skill', roll: { value: 17 } })
  })

  it('a skill at its cap or at level 19+ is ticked and searched', () => {
    const capped = rowsOf(SCREAM().replace('Level 17 Eternal Screams', 'Level 18 Eternal Screams'))
    expect(row(capped.stats, 'skill.eternal_screams')!.disabled).toBe(false)
    expect(row(capped.stats, 'skill.unleash')!.disabled).toBe(true)
    const high = rowsOf(SCREAM().replace('Level 17 Unleash', 'Level 19 Unleash'))
    expect(row(high.stats, 'skill.unleash')!.disabled).toBe(false)
    const req = toPoe2Request(createTradeRequest(high.preset.filters, high.stats)) as any
    const ids = req.query.stats.flatMap((g: any) => g.filters).filter((f: any) => !f.disabled)
    expect(ids).toContainEqual(expect.objectContaining({ id: 'skill.unleash', value: expect.objectContaining({ min: 19 }) }))
  })

  it('a unique that grants a levelled skill gets an item level chip, off; ticked it searches type_filters.ilvl', () => {
    const { preset, stats } = rowsOf(SCREAM())
    expect(preset.filters.itemLevel).toEqual({ value: 81, disabled: true })
    preset.filters.itemLevel!.disabled = false
    const req = toPoe2Request(createTradeRequest(preset.filters, stats)) as any
    expect(req.query.filters.type_filters.filters.ilvl).toMatchObject({ min: 81 })
  })

  it('a unique with no granted skill gets no item level chip', () => {
    const { preset } = rowsOf(fixture('poe2/UniqueKeystone.txt'))
    expect(preset.filters.itemLevel).toBeUndefined()
  })

  it('two sockets on a staff stay unticked; a third (corrupted) is ticked', () => {
    expect(row(rowsOf(SCREAM()).stats, 'item.rune_sockets')).toMatchObject({ disabled: true, fold: 'item' })
    const three = rowsOf(SCREAM().replace('Sockets: S S ', 'Sockets: S S S '))
    expect(row(three.stats, 'item.rune_sockets')).toMatchObject({ disabled: false, roll: { value: 3, min: 3 } })
  })

  it('sorts rows into folding sections and opens the ones with a ticked row', () => {
    const { stats } = rowsOf(SCREAM())
    const rune = stats.find(s => s.origin === 'rune')!
    expect(foldOf(rune)).toBe('rune')
    expect(foldOf(row(stats, 'skill.unleash')!)).toBe('skill')
    expect(foldOf(row(stats, 'item.rune_sockets')!)).toBe('item')
    // Nothing in item, skill or rune is ticked on a plain Screamcatcher: they stay folded.
    expect([...autoOpen(stats)].filter(k => k !== 'mods')).toEqual([])
    const capped = rowsOf(SCREAM().replace('Level 17 Eternal Screams', 'Level 18 Eternal Screams'))
    expect(autoOpen(capped.stats).has('skill')).toBe(true)
  })

  it("the listing's tooltip lists its granted skills", () => {
    const tip = listingTipItem(LISTED)!
    expect(tip.grantedSkills).toEqual(['Level 18 Unleash', 'Level 18 Eternal Screams (Max Level 18)'])
    expect(tip.itemLevel).toBe(82)
    expect(listingTipItem({ ...LISTED, grantedSkills: undefined })!.grantedSkills).toBeUndefined()
  })

  it('a ticked skill row and sockets row get results columns read from the listing', () => {
    const { stats } = rowsOf(SCREAM())
    const on = stats.map(s => ['skill.eternal_screams', 'item.rune_sockets'].includes(s.tradeId[0]) ? { ...s, disabled: false } : s)
    const cols = pickStatColumns(on)
    const skill = cols.find(c => c.label === 'Skill')!
    const sockets = cols.find(c => c.label === 'Sockets')!
    expect(skill.yours).toBe(17)
    expect(listingStatValue(LISTED, skill, undefined)).toBe(18)
    expect(listingStatValue(LISTED, sockets, undefined)).toBe(2)
  })
})
