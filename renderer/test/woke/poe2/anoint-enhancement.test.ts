// PoE 2's advanced copy (Ctrl+Alt+C) heads each anointment with "{ Enhancement }"
// instead of marking the line " (enchant)". The reader took that header for an
// explicit mod, so the anointments got no filter in the price check. A real
// PoE 2 1.0 copy with two of them; PoE 1's anointment checked unchanged.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { ModifierType } from '@/parser/modifiers'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }
const ALLOCATES = 'enchant.stat_2954116742'

function anointRows (text: string) {
  const item = parseItem(text)
  const { presets, active } = createPresets(item, OPTS)
  const preset = presets.find(p => p.id === active)!
  const stats = preset.stats.filter((f): f is StatFilter => !f.group)
  return { item, preset, rows: stats.filter(f => f.tradeId[0] === ALLOCATES) }
}

describe('PoE 2: an anointment under an "{ Enhancement }" header', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(async () => {
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('reads as an enchantment, not an explicit', () => {
    const item = parseItem(fixture('poe2/AnointedAmuletAdvanced.txt'))
    const anoints = item.newMods.filter(m => m.stats.some(s => s.stat.ref === 'Allocates #'))
    expect(anoints.map(m => m.info.type)).toEqual([ModifierType.Enchant, ModifierType.Enchant])
  })

  it('gets a filter for each notable, searched by trade2\'s enchant id', () => {
    const { preset, rows } = anointRows(fixture('poe2/AnointedAmuletAdvanced.txt'))
    expect(rows.map(r => r.text)).toEqual(['Allocates Touch of the Grave', 'Allocates Shattering Claws'])
    expect(rows.map(r => r.option?.value)).toEqual([7782, 30395])
    for (const r of rows) r.disabled = false
    const req = toPoe2Request(createTradeRequest(preset.filters, preset.stats))
    const sent = req.query.stats.flatMap(g => g.filters).filter(f => f.id.startsWith(ALLOCATES))
    expect(sent).toHaveLength(2)
  })

  it('reads the same as the plain copy\'s " (enchant)" line', () => {
    const plain = fixture('poe2/AnointedAmuletAdvanced.txt')
      .replace('{ Enhancement }\nAllocates Touch of the Grave\n{ Enhancement }\nAllocates Shattering Claws',
        'Allocates Touch of the Grave (enchant)\nAllocates Shattering Claws (enchant)')
    expect(plain).not.toContain('Enhancement')
    expect(anointRows(plain).rows.map(r => r.text)).toEqual(['Allocates Touch of the Grave', 'Allocates Shattering Claws'])
  })
})

describe('PoE 1: an anointment still searches as one', () => {
  it('"Allocates ... (enchant)" gets its enchant filter', () => {
    const text = [
      'Item Class: Amulets', 'Rarity: Normal', 'Amber Amulet', '--------',
      'Item Level: 84', '--------',
      'Allocates Window of Opportunity (enchant)', '--------',
      '{ Implicit Modifier — Attribute }', '+21(20-30) to Strength'
    ].join('\n')
    const { item, rows } = anointRows(text)
    expect(item.newMods.find(m => m.stats.some(s => s.stat.ref === 'Allocates Window of Opportunity'))?.info.type).toBe(ModifierType.Enchant)
    expect(rows).toHaveLength(0) // PoE 1 searches each notable by its own id
    const { preset } = anointRows(text)
    const enchant = preset.stats.filter((f): f is StatFilter => !f.group && f.tag === 'enchant')
    expect(enchant.map(f => f.text)).toEqual(['Allocates Window of Opportunity'])
  })
})
