// Bug report (2026-12-06): a Twilight Regalia with a fractured +47% to Fire
// Resistance and 41% from its other res mods showed "+41% total Elemental
// Resistance": the fractured mod was left out of the number. The total now
// counts it (88%), like the trade site's pseudo total, and the fractured mod
// still leads on its own row. Checked on a PoE 1 and a PoE 2 item.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { loadGameData, fixture, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { pickStatColumns } from '@/web/woke/price-insight/stat-columns'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }
// PoE 2's stat refs have no leading +.
const TOTAL = '#% total Elemental Resistance'
const isTotal = (f: StatFilter) => f.statRef.replace(/^\+/, '') === TOTAL

function check (text: string) {
  const item = parseItem(text)
  const presets = createPresets(item, OPTS)
  const preset = presets.presets.find(p => p.id === presets.active)!
  const stats = preset.stats.filter((f): f is StatFilter => !f.group)
  return { preset, stats }
}

function sentMin (preset: ReturnType<typeof check>['preset'], id: string) {
  const body = createTradeRequest(preset.filters, preset.stats)
  return body.query.stats.flatMap(g => g.filters).find(f => f.id === id)?.value?.min
}

describe('PoE 1: fractured res counts in the total res', () => {
  beforeAll(loadGameData)

  it('reads 88% total elemental res, the fractured +47% in it', () => {
    const { stats } = check(fixture('items/rare-body-fractured-fire-res.txt'))
    const total = stats.find(isTotal)!
    expect(total.roll?.value).toBe(88)
    expect(total.sources.some(s => s.modifier.info.type === 'fractured')).toBe(true)
    // The fractured mod still leads on its own row, ticked, searching fractured.
    const frac = stats.find(f => f.fracLead)!
    expect(frac.statRef).toBe('+#% to Fire Resistance')
    expect(frac.disabled).toBe(false)
    expect(frac.tradeId[0]).toMatch(/^fractured\./)
    // The other res mods' totals leave nothing to double up.
    expect(stats.filter(f => f.statRef === '+#% total to Fire Resistance' && !f.hidden)).toHaveLength(0)
  })

  it('searches the total as it reads, and the results column agrees', () => {
    const { preset, stats } = check(fixture('items/rare-body-fractured-fire-res.txt'))
    const total = stats.find(isTotal)!
    total.disabled = false
    // The minimum sits under 88 and above what the other mods alone make.
    expect(total.roll!.min).toBeGreaterThan(41)
    expect(total.roll!.min).toBeLessThan(88)
    expect(sentMin(preset, 'pseudo.pseudo_total_elemental_resistance')).toBe(total.roll!.min)
    const col = pickStatColumns(preset.stats).find(c => c.source.kind === 'total')!
    expect(col.yours).toBe(88)
  })
})

describe('PoE 2: fractured res counts in the total res', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    useGameReader(null)
  })

  it('reads 81% total elemental res, the fractured +38% in it', () => {
    const { preset, stats } = check(fixture('poe2/FracturedFireResBody.txt'))
    const total = stats.find(isTotal)!
    expect(total.roll?.value).toBe(81)
    const frac = stats.find(f => f.fracLead)!
    expect(frac.statRef).toBe('#% to Fire Resistance')
    expect(frac.tradeId[0]).toMatch(/^fractured\./)
    total.disabled = false
    expect(sentMin(preset, 'pseudo.pseudo_total_elemental_resistance')).toBe(total.roll!.min)
  })
})
