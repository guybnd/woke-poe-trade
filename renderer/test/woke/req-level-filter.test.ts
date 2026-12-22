// Guy, 2026-12-22: "how do I filter a rare by level requirement". The price
// check had no way to. A rare now has a "Req ≤" chip, off at first, holding the
// item's level requirement; on, it searches req_filters.lvl.max in both games.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
const cfg = vi.hoisted(() => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } } as Record<string, unknown>))
vi.mock('@/web/Config', () => ({
  AppConfig: () => cfg,
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {},
  saveConfigQuietly: () => {}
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

function check (text: string, poe2: boolean, turnOn: boolean) {
  const item = parseItem(text)
  const out = createPresets(item, OPTS)
  const active = out.presets.find(p => p.id === out.active)!
  if (turnOn && active.filters.requiredLevel) active.filters.requiredLevel.disabled = false
  const req = createTradeRequest(active.filters, active.stats)
  const sent = poe2 ? toPoe2Request(req) : req
  return { item, filter: active.filters.requiredLevel, sent: sent.query.filters as Record<string, { filters: Record<string, unknown> } | undefined> }
}

const POE1_RARE = `Item Class: Boots
Rarity: Rare
Gale Stride
Slink Boots
--------
Evasion Rating: 254
--------
Requirements:
Level: 69
Dex: 120 (unmet)
--------
Item Level: 84
--------
+15% to all Elemental Resistances
`

const POE1_RARE_ONE_LINE = POE1_RARE.replace('Requirements:\nLevel: 69\nDex: 120 (unmet)', 'Requires: Level 69, 120 Dex')

const POE1_UNIQUE = `Item Class: Helmets
Rarity: Unique
Goldrim
Leather Cap
--------
Evasion Rating: 33
--------
Item Level: 70
--------
+30 to Evasion Rating
+40% to all Elemental Resistances
`

const POE1_GEM = `Item Class: Skill Gems
Rarity: Gem
Fireball
--------
Projectile, Spell, AoE, Fire
Level: 20 (Max)
--------
Requirements:
Level: 70
Int: 155
--------
Deals fire damage.
`

describe('Level requirement chip', () => {
  it('PoE 1 rare (Requirements section): chip off at 69; on, sends req lvl max 69', async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    const off = check(POE1_RARE, false, false)
    expect(off.item.requiredLevel).toBe(69)
    expect(off.item.itemLevel).toBe(84)
    expect(off.filter).toEqual({ value: 69, disabled: true })
    expect(off.sent.req_filters).toBeUndefined()
    const on = check(POE1_RARE, false, true)
    expect(on.sent.req_filters).toEqual({ filters: { lvl: { max: 69 } } })
  })

  it('PoE 1 rare copied on one line ("Requires: Level 69, 120 Dex") reads the same', async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    expect(check(POE1_RARE_ONE_LINE, false, false).filter).toEqual({ value: 69, disabled: true })
  })

  // Guy, 2026-12-22: "rare item searches shouldn't default to the base type".
  // A plain rare searches its item class; only fractured, unidentified,
  // over-20%-quality items and the Base item search start on the base.
  it('PoE 1 plain rare searches its item class, not its base type', async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    const out = createPresets(parseItem(POE1_RARE), OPTS)
    const active = out.presets.find(p => p.id === out.active)!
    expect(active.filters.searchRelaxed?.disabled).toBe(false)
    const q = createTradeRequest(active.filters, active.stats).query
    expect(q.type).toBeUndefined()
    expect(q.filters.type_filters?.filters.category?.option).toBe('armour.boots')
  })

  it('PoE 1 unique and gem: no chip, gem level still read', async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    expect(check(POE1_UNIQUE, false, false).filter).toBeUndefined()
    const gem = check(POE1_GEM, false, false)
    expect(gem.item.gemLevel).toBe(20)
    expect(gem.filter).toBeUndefined()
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

    it('PoE 2 rare boots: chip off at 65; on, trade2 gets req_filters lvl max 65', () => {
      const text = `Item Class: Boots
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
{ Prefix Modifier "Hellion's" (Tier: 1) — Speed }
35% increased Movement Speed
`
      const off = check(text, true, false)
      expect(off.item.requiredLevel).toBe(65)
      expect(off.item.itemLevel).toBe(82)
      expect(off.filter).toEqual({ value: 65, disabled: true })
      expect(off.sent.req_filters).toBeUndefined()
      const on = check(text, true, true)
      expect(on.sent.req_filters).toEqual({ filters: { lvl: { max: 65 } } })
      // The rest of the item still reads: its mod row is there.
      expect(createPresets(on.item, OPTS).presets[0].stats.some(s => !s.group && s.text.includes('Movement Speed'))).toBe(true)
    })

    it('PoE 2 plain rare searches its item class, not its base type', () => {
      const text = `Item Class: Boots
Rarity: Rare
Gale Stride
Dragonscale Boots
--------
Evasion Rating: 400
--------
Requires: Level 65, 86 Dex
--------
Item Level: 82
--------
{ Prefix Modifier "Hellion's" (Tier: 1) — Speed }
35% increased Movement Speed
`
      const out = createPresets(parseItem(text), OPTS)
      const active = out.presets.find(p => p.id === out.active)!
      expect(active.filters.searchRelaxed?.disabled).toBe(false)
      const q = toPoe2Request(createTradeRequest(active.filters, active.stats)).query
      expect(q.type).toBeUndefined()
      expect(q.filters.type_filters?.filters.category?.option).toBe('armour.boots')
    })

    it('PoE 2 rare with an unmet requirement ("121 (unmet) Str") reads the level', async () => {
      const fs = await import('node:fs')
      const path = await import('node:path')
      const text = fs.readFileSync(path.resolve(__dirname, '../../../testing/fixtures/poe2/ArmourHighValueRareItem.txt'), 'utf8')
      const { item, filter } = check(text, true, false)
      expect(item.requiredLevel).toBe(65)
      expect(filter).toEqual({ value: 65, disabled: true })
    })
  })
})
