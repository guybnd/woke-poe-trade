// PoE 2 1.0's new stats: the trade site listed ~220 more after launch (Stone
// of Lazhwar's reworked lines among them), and stats.ndjson is rebuilt from
// the 1.0 game's stat descriptions with --stats-only, so their negated
// wordings ("Lose #% ..." for "Recover #% ...") read too.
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
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

describe('PoE 2 1.0 stats', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  it('reads every mod of a 1.0 Stone of Lazhwar', () => {
    const item = parseItem(fixture('poe2/StoneOfLazhwar.txt'))
    expect(item.info.name).toBe('Stone of Lazhwar')
    expect(item.unknownModifiers.map(u => u.text)).toEqual([])
  })

  it('searches its block line as a gain and its mana line as "Recover" negated', () => {
    const item = parseItem(fixture('poe2/StoneOfLazhwar.txt'))
    const { presets, active } = createPresets(item, OPTS)
    const stats = presets.find(p => p.id === active)!.stats as StatFilter[]
    const row = (id: string) => stats.find(s => s.tradeId?.[0] === id)
    // "+5% to Block chance per 10% of maximum Mana you have": +5, not -5 (the
    // game gives the wording a negated twin for values below 0).
    expect(row('explicit.stat_400688688')?.roll?.value).toBe(5)
    // "Lose 10% of your maximum Mana when you Block" is "Recover #% ..." at
    // -10: the row shows 10, marked negated, and searches the other way round.
    const lose = row('explicit.stat_3041288981')!.roll!
    expect([lose.value, lose.isNegated, lose.tradeInvert]).toEqual([10, true, true])
  })

  // Guy's Prism of Belief: its one line names a skill, and the skills added
  // after 1.0 (Shadow Extraction, Blade Vortex, the traps...) were missing
  // from "# to Level of all # Skills" until the Dec 20 stats rebuild.
  it('reads and searches a Prism of Belief on a post-1.0 skill (Shadow Extraction)', () => {
    const item = parseItem(fixture('poe2/PrismOfBelief.txt'))
    expect(item.info.name).toBe('Prism of Belief')
    expect(item.unknownModifiers.map(u => u.text)).toEqual([])
    const { presets, active } = createPresets(item, OPTS)
    const stats = presets.find(p => p.id === active)!.stats as StatFilter[]
    // The skill is the Prism of Belief picker's (price-check/filters/pickers), its level the picker's min.
    expect(stats.find(s => s.text.includes('Level of all'))).toBeUndefined()
    const picker = presets.find(p => p.id === active)!.filters.picker!
    expect(picker.kind).toBe('prism')
    expect(picker.picks).toHaveLength(1)
    expect(picker.picks[0]).toMatch(/^explicit\.stat_\d+#\d+$/)
    expect(picker.num?.min).toBe(3)
  })

  // Guy's Hinekora's Sight: a line with no number the trade site added after
  // launch. The trade-sync drift test (poe2-trade-sync.test.ts) checks every
  // other trade stat against the saved lists.
  it('reads and searches a 1.0 Hinekora’s Sight, "Inevitable Attack Critical Hits" too', () => {
    const item = parseItem(fixture('poe2/HinekorasSight.txt'))
    expect(item.info.name).toBe("Hinekora's Sight")
    expect(item.unknownModifiers.map(u => u.text)).toEqual([])
    const { presets, active } = createPresets(item, OPTS)
    const stats = presets.find(p => p.id === active)!.stats as StatFilter[]
    expect(stats.map(s => s.tradeId?.[0])).toContain('explicit.stat_3434405819')
  })
})
