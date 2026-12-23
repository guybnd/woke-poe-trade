// Tooltip lines' item chips (Guy's pick 2026-12-16): sockets, socketed runes and a
// granted skill are chips beside the header, not rows. PoE 2 has them; a PoE 1 rare
// has none, so its list is unchanged.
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
import { createPresets } from '@/web/price-check/filters/create-presets'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { isChipRow, itemChip } from '@/web/price-check/filters/item-chips'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

function chips (text: string) {
  const out = createPresets(parseItem(text), OPTS)
  return out.presets.find(p => p.id === out.active)!.stats.filter(isChipRow).map(itemChip)
}

describe('PoE 1: no chips on a rare', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
  })
  it('a rare body armour keeps every row a row', () => {
    expect(chips(fixture('items/rare-body-armour-es.txt'))).toEqual([])
  })
})

describe('PoE 2: sockets, runes and skills are chips', () => {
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

  it('rare armour: "3 sockets" (one past the base, so on) and its rune line, off', () => {
    const got = chips(fixture('poe2/ArmourHighValueRareItem.txt'))
    expect(got.map(c => c.text)).toEqual(['3 sockets', '54% inc Armour, Evasion, ES'])
    expect(got[1].full).toBe('54% increased Armour, Evasion and Energy Shield')
    expect(got[1].kind).toBe('Rune')
    expect(got[1].num).toBe('54%')
    expect(got.map(c => c.filter.disabled)).toEqual([false, true])
  })

  it('Screamcatcher: each granted skill is a chip with its level and gem tooltip', () => {
    const got = chips(fixture('poe2/UniqueScreamcatcher.txt')).filter(c => c.kind === 'Skill')
    expect(got.length).toBe(2)
    expect(got[0].text).toMatch(/^Lv \d+ /)
    expect(got.every(c => c.itemTip)).toBe(true)
    expect(got.every(c => /^\d+$/.test(c.num))).toBe(true)
  })
})
