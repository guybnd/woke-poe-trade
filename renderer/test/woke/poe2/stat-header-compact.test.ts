// Guy's compact price check pick (Dec 12): a PoE 2 weapon with one damage type shows its
// DPS once, not again as a "phys" line under it; the header still owns the type's filter.
import { describe, it, expect, beforeAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { buildStatHeader, headerFilters } from '@/web/woke/price-insight/stat-header'
/* eslint-enable import-x/first */

describe('PoE 2 stat header, one damage type', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  it('a phys-only Great Flail: big DPS, no repeat phys line, phys filter still the header\'s', () => {
    const item = parseItem(fixture('poe2/RareFlail.txt'))
    const stats = initUiModFilters(item, { searchStatRange: 10 })
    const m = buildStatHeader(item, stats)!
    expect(m.kind).toBe('weapon')
    expect(m.bigs[0].key).toBe('dps')
    expect(m.legend).toEqual([])
    const phys = stats.find((f): f is StatFilter => !f.group && f.tradeId[0] === 'item.physical_dps')
    if (phys) expect(headerFilters(m).has(phys)).toBe(true)
    // Its attack speed mod rolls APS, so the chip's bar gets a low and a high (pick B).
    const aps = m.chips.find(c => c.key === 'aps')!
    expect(aps.min).toBeDefined()
    expect(aps.max).toBeDefined()
  })

  it('a crossbow with only lightning beside its phys: the ele bar is lightning yellow', () => {
    const item = parseItem(fixture('poe2/ItemAllTheModifierTypes.txt'))
    const m = buildStatHeader(item, initUiModFilters(item, { searchStatRange: 10 }))!
    expect(m.legend!.map(c => [c.key, c.color])).toEqual([['phys', '#c9c4ba'], ['ele', '#e8c94c']])
  })

  it('Morior Invictus: armour, evasion and ES read AR / EV / ES (Guy, 18 Dec); the hover keeps the full name', () => {
    const item = parseItem(fixture('poe2/MoriorInvictus.txt'))
    const stats = initUiModFilters(item, { searchStatRange: 10 })
    const m = buildStatHeader(item, stats)!
    expect(m.bigs.map(c => c.key)).toEqual(['armour', 'evasion', 'es'])
    expect(m.bigs.map(c => c.label)).toEqual(['AR', 'EV', 'ES'])
    // A rolled mod, so each box carries its low and high too, as in Guy's screenshot.
    expect(m.bigs.every(c => c.max)).toBe(true)
    expect(m.bigs.map(c => c.name)).toEqual(['Armour', 'Evasion Rating', 'Energy Shield'])
  })
})
