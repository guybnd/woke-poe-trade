// The Taming (PoE 2) after another price check kept that item's name, mods,
// item level and quality (Guy, 2026-12-19). Its Wind Skills lines are a stat
// whose every wording in the data is a fixed-value one ("value": 0), so a
// rolled 31% matched none and building the mod rows threw. The rows must build
// in both games.
import { afterAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { parseClipboard } from '@/parser'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', leagueId: 'Standard', woke: { poe2: { leagueId: 'Standard' } } }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const TAMING = `Item Class: Rings
Rarity: Unique
The Taming
Prismatic Ring
--------
Requires: Level 42
--------
Item Level: 74
--------
{ Implicit Modifier — Elemental, Fire, Cold, Lightning, Resistance }
+7(7-10)% to all Elemental Resistances
--------
{ Unique Modifier — Elemental, Fire, Cold, Lightning, Resistance }
+17(10-20)% to all Elemental Resistances
{ Unique Modifier — Elemental, Fire, Cold, Lightning }
19(10-20)% increased Damage for each type of Elemental Ailment on Enemy
{ Unique Modifier — Elemental }
Wind Skills which can be boosted by Elemental Ground Surfaces have:
31(25-50)% chance to count as being boosted by Ignited Ground,
46(25-50)% chance to count as being boosted by Shocked Ground,
45(25-50)% chance to count as being boosted by Chilled Ground
--------
"Moon after moon did Berek make fools
Of the great and Untamed Three
Until malice for a Brother
Slew the hatred of the Other
And Berek did hunt
Alone and free."
- Berek and the Untamed
`

const ids = (filters: ReturnType<typeof initUiModFilters>) =>
  filters.filter((f): f is StatFilter => !f.group).flatMap(f => f.tradeId)

describe('The Taming: its mod rows build', () => {
  afterAll(() => { useGameReader(null); Data.useGameData('poe1') })

  it('PoE 2: the Wind Skills stat gets a row with its rolled value', async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    const item = parseClipboard(TAMING)._unsafeUnwrap()
    const filters = initUiModFilters(item, { searchStatRange: 10 })
    expect(ids(filters)).toContain('explicit.stat_1555892157')
    const wind = filters.find((f): f is StatFilter => !f.group && f.tradeId.includes('explicit.stat_1555892157'))!
    // The trade id is the Ignited chance, and 31 is the Ignited roll: its wording.
    expect(wind.text).toContain('Ignited Ground')
    expect(wind.text).not.toContain('Shocked')
    expect(wind.roll?.value).toBe(31)
  })

  it('PoE 1: the same ring still builds its rows', async () => {
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
    const item = parseClipboard(TAMING)._unsafeUnwrap()
    expect(item.info.refName).toBe('The Taming')
    expect(() => initUiModFilters(item, { searchStatRange: 10 })).not.toThrow()
  })
})
