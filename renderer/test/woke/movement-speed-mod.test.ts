// Guy, 2026-12-19: boots searched with "35% increased Movement Speed" listed
// 30% boots. The row searched the trade site's pseudo total, which adds a
// rune, enchant or implicit to the mod. It now searches the mod itself, in
// both games.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { parseItem } from '../helpers/game-data'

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
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }
const MS = 'stat_2250533757'

function sent (text: string, poe2: boolean) {
  const out = createPresets(parseItem(text), OPTS)
  const active = out.presets.find(p => p.id === out.active)!
  const row = active.stats.find(s => s.text.includes('Movement Speed'))!
  const req = createTradeRequest(active.filters, active.stats)
  const stats = (poe2 ? toPoe2Request(req) : req).query.stats.flatMap(g => g.filters)
  return { row, stats }
}

const POE1_BOOTS = `Item Class: Boots
Rarity: Rare
Gale Stride
Slink Boots
--------
Evasion Rating: 254
--------
Requires: Level 69, 120 Dex
--------
Sockets: G-G-G-G
--------
Item Level: 84
--------
{ Prefix Modifier "Cheetah's" (Tier: 2) — Speed }
30(30-34)% increased Movement Speed
{ Prefix Modifier "Rapturous" (Tier: 3) — Life }
+80(80-89) to maximum Life
{ Suffix Modifier "of the Kaleidoscope" (Tier: 1) — Elemental, Fire, Cold, Lightning, Resistance }
+15(15-16)% to all Elemental Resistances
`

const POE2_BOOTS = `Item Class: Boots
Rarity: Rare
Gale Stride
Dragonscale Boots
--------
Quality: +20% (augmented)
Evasion Rating: 572 (augmented)
--------
Requires: Level 65, 86 Dex
--------
Sockets: S
--------
Item Level: 82
--------
18% increased Armour, Evasion and Energy Shield (rune)
--------
{ Prefix Modifier "Phantasm's" (Tier: 1) — Defences, Evasion }
97(92-100)% increased Evasion Rating
{ Prefix Modifier "Rapturous" (Tier: 3) — Life }
+100(100-119) to maximum Life
{ Prefix Modifier "Hellion's" (Tier: 1) — Speed }
35% increased Movement Speed
{ Suffix Modifier "of the Kaleidoscope" (Tier: 1) — Elemental, Fire, Cold, Lightning, Resistance }
+20(18-20)% to all Elemental Resistances
`

describe('Movement Speed searches the mod, not the total', () => {
  it('PoE 1 boots: explicit Movement Speed, no pseudo total', async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    const { row, stats } = sent(POE1_BOOTS, false)
    expect(row.tag).toBe('explicit')
    expect(stats.some(f => f.id === 'pseudo.pseudo_increased_movement_speed')).toBe(false)
    expect(stats.find(f => f.id === `explicit.${MS}`)?.value?.min).toBeGreaterThanOrEqual(27)
  })

  describe('PoE 2', () => {
    beforeAll(async () => {
      Data.useGameData('poe2')
      await Data.init('en')
      useGameReader(POE2_READER)
      usePoe2PriceRows(POE2_PRICE_ROWS)
    })
    afterAll(async () => {
      usePoe2PriceRows(null)
      useGameReader(null)
      Data.useGameData('poe1')
      await Data.init('en')
    })

    it('PoE 2 boots with a 35% roll: explicit Movement Speed min 35, no pseudo total', () => {
      const { row, stats } = sent(POE2_BOOTS, true)
      expect(row.tag).toBe('explicit')
      expect(stats.some(f => f.id === 'pseudo.pseudo_increased_movement_speed')).toBe(false)
      expect(stats.find(f => f.id === `explicit.${MS}`)).toMatchObject({ value: { min: 35 }, disabled: false })
    })
  })
})
