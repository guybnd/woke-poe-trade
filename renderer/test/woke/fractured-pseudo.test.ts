// Guy's pick (2026-12-16): a fractured res that is the item's only res makes
// no total by default; right-click "Change to pseudo" turns its row into the
// pseudo total it makes alone, ticked as the row was. Not offered when the
// total is already listed. Checked on a PoE 1 and a PoE 2 item.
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
import { fracturedPseudo } from '@/web/woke/price-insight/fractured-pseudo'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }
const TOTAL = /^\+?#% total Elemental Resistance$/

function open (text: string) {
  const item = parseItem(text)
  const out = createPresets(item, OPTS)
  const preset = out.presets.find(p => p.id === out.active)!
  const lead = preset.stats.find((f): f is StatFilter => !f.group && f.fracLead === true)!
  return { item, preset, lead }
}

const P1_BODY = 'items/rare-body-fractured-fire-res.txt'
// Its cold res swapped for Strength: the fractured fire res is the only res.
const p1Lone = () => fixture(P1_BODY).replace(
  '{ Suffix Modifier "of the Ice" (Tier: 3) — Elemental, Cold, Resistance }\n+41(36-41)% to Cold Resistance',
  '{ Suffix Modifier "of the Gorilla" (Tier: 1) — Attribute }\n+50(46-50) to Strength')

describe('PoE 1: Change to pseudo', () => {
  beforeAll(loadGameData)

  it('a lone fractured fire res becomes 47% total elemental res, ticked, searched as the pseudo', () => {
    const { item, preset, lead } = open(p1Lone())
    expect(preset.stats.some(f => !f.group && TOTAL.test(f.statRef))).toBe(false)
    const total = fracturedPseudo(lead, preset.stats, item, 10)!
    expect(total.statRef).toMatch(TOTAL)
    expect(total.roll?.value).toBe(47)
    expect(total.disabled).toBe(false)
    expect(total.hidden).toBeFalsy()
    // In the list in the row's place, it searches the pseudo id, not the fractured one.
    const at = preset.stats.indexOf(lead)
    preset.stats.splice(at, 1, total)
    const ids = createTradeRequest(preset.filters, preset.stats).query.stats.flatMap(g => g.filters).filter(f => !f.disabled).map(f => f.id)
    expect(ids).toContain('pseudo.pseudo_total_elemental_resistance')
    expect(ids.some(id => id.startsWith('fractured.'))).toBe(false)
  })

  it('not offered when the total is already there (fire + cold res: 88%)', () => {
    const { item, preset, lead } = open(fixture(P1_BODY))
    expect(fracturedPseudo(lead, preset.stats, item, 10)).toBeUndefined()
  })

  it('not offered on a mod that is not fractured', () => {
    const { item, preset } = open(p1Lone())
    const life = preset.stats.find((f): f is StatFilter => !f.group && f.tag === 'explicit' && !f.fracLead)!
    expect(fracturedPseudo(life, preset.stats, item, 10)).toBeUndefined()
  })
})

describe('PoE 2: Change to pseudo', () => {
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

  it('a lone fractured +38% fire res becomes 38% total elemental res', () => {
    const lone = fixture('poe2/FracturedFireResBody.txt')
      .replace(/\{ Suffix Modifier "of the Ice"[^\n]*\r?\n[^\n]*\r?\n\r?\n/, '')
      .replace(/\{ Suffix Modifier "of the Squall"[^\n]*\r?\n[^\n]*\r?\n\r?\n/, '')
    const { item, preset, lead } = open(lone)
    const total = fracturedPseudo(lead, preset.stats, item, 10)!
    expect(total.statRef).toMatch(TOTAL)
    expect(total.roll?.value).toBe(38)
    expect(total.disabled).toBe(false)
  })

  it('not offered when the total is already there (81%)', () => {
    const { item, preset, lead } = open(fixture('poe2/FracturedFireResBody.txt'))
    expect(fracturedPseudo(lead, preset.stats, item, 10)).toBeUndefined()
  })
})
