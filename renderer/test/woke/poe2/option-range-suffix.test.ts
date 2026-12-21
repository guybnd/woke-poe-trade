// Guy's report (21 Dec): a Controlled Metamorphosis didn't show its size. The
// advanced copy writes the ring size with the list's range after it, "Only
// affects Passives in Medium-Large Ring(Very Small-Massive)", and nothing in
// the stat data matched that, so the line was an unknown mod and the price
// check had no size row. stat-translations.ts reads the line without the range
// when the stat is a choice (option) stat.
import { describe, it, expect, beforeAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { ModifierType } from '@/parser/modifiers'
import { tryParseTranslation } from '@/parser/stat-translations'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }

describe('PoE 2 choice stat with its list range after it', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  it('reads every line of a Controlled Metamorphosis', () => {
    const item = parseItem(fixture('poe2/ControlledMetamorphosisAdvanced.txt'))
    expect(item.info.name).toBe('Controlled Metamorphosis')
    expect(item.unknownModifiers.map(u => u.text)).toEqual([])
  })

  it('searches its ring size, ticked', () => {
    const item = parseItem(fixture('poe2/ControlledMetamorphosisAdvanced.txt'))
    const { presets, active } = createPresets(item, OPTS)
    const stats = presets.find(p => p.id === active)!.stats as StatFilter[]
    // The ring size is the ring picker's (price-check/filters/pickers): its own size, on.
    expect(stats.find(s => s.tradeId?.[0] === 'explicit.stat_3642528642')).toBeUndefined()
    const picker = presets.find(p => p.id === active)!.filters.picker!
    expect(picker).toMatchObject({ kind: 'ring', picks: ['explicit.stat_3642528642#5'], disabled: false })
  })

  it('reads every size the same way', () => {
    for (const [size, value] of [['Very Small', 1], ['Small', 2], ['Medium', 4], ['Very Large', 7], ['Massive', 8]] as const) {
      const p = tryParseTranslation({ string: `Only affects Passives in ${size} Ring(Very Small-Massive)`, unscalable: false }, ModifierType.Explicit, undefined)
      expect(p?.translation.value, size).toBe(value)
    }
  })

  it('keeps a range only for a choice stat: a number stat with a word range after it stays unknown', () => {
    expect(tryParseTranslation({ string: '+10 to Strength(Foo-Bar)', unscalable: false }, ModifierType.Explicit, undefined)).toBeUndefined()
  })
})
