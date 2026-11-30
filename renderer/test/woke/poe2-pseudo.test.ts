// PoE 2's data has no pseudo stats: an item's own mods stay its rows
// (assets/data pseudoStatByRef). A rare staff lost Spell and Fire Damage.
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
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

describe('PoE 2 pseudo stats', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  it('finds no pseudo stat in PoE 2 data, not a plain stat of the same wording', () => {
    expect(Data.pseudoStatByRef('#% increased Fire Damage')).toBeUndefined()
    expect(Data.pseudoStatByRef('#% increased Spell Damage')).toBeUndefined()
  })

  it('keeps every mod of a rare staff as its own row', () => {
    const item = parseItem(fixture('poe2/RareStaffSanctified.txt'))
    const rows = (initUiModFilters(item, { searchStatRange: 10 }) as StatFilter[]).map(f => f.statRef)
    for (const ref of ['Gain #% of Damage as Extra Fire Damage', '#% increased Spell Damage', '#% increased Fire Damage', '# to Level of all Fire Spell Skills', 'Gain # Mana per enemy killed', '#% increased Cast Speed', 'Gain #% of Elemental Damage as Extra Cold Damage']) {
      expect(rows, ref).toContain(ref)
    }
  })
})
