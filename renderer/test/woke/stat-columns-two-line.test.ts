// A results column for a stat worded over two lines. The item side reads the
// longest run of lines first (PR 1521), so the listing side has to as well, or
// it reads the first line as a plainer stat and the column shows "–".
import { afterAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { parseClipboard } from '@/parser'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import { ItemCategory } from '@/parser'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import type { ListingItem } from '@/web/woke/price-insight/listing-tip'
import { listingExplicitStats, listingStatValue, pickStatColumns } from '@/web/woke/price-insight/stat-columns'

vi.mock('@/web/Config', () => ({ AppConfig: () => ({ leagueId: 'Mercenaries', woke: { poe2: { leagueId: 'Conquerors of Wraeclast' } } }) }))
afterAll(() => { useGameReader(null); Data.useGameData('poe1') })

describe('a two-line stat in a listing column', () => {
  it('PoE 1: reads the implicit "Gain Maximum Life instead ... at #% of the value"', async () => {
    Data.useGameData('poe1')
    await Data.init('en')
    const ref = 'Gain Maximum Life instead of Maximum Energy Shield from Equipped Armour Items\nat #% of the value'
    const [column] = pickStatColumns([{
      tradeId: ['implicit.stat_581055101'],
      statRef: ref,
      text: ref.replace('#', '50'),
      tag: 'implicit',
      sources: [],
      disabled: false,
      roll: { value: 50, min: 50, max: undefined, default: { min: 50, max: 50 }, dp: false, isNegated: false, better: 1 }
    } as unknown as StatFilter])
    expect(column).toBeDefined()
    const listing: ListingItem = { implicitMods: [ref.replace('#', '50')] }
    expect(listingStatValue(listing, column, ItemCategory.BodyArmour)).toBe(50)
  })

  it('PoE 2: Andvarius\'s rarity column reads its listings, and harvest-style reads see the same stat', async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    const item = parseClipboard(`Item Class: Rings
Rarity: Unique
Andvarius
Gold Ring
--------
Item Level: 80
--------
{ Unique Modifier }
60(50-70)% increased Rarity of Items found
Your other Modifiers to Rarity of Items found do not apply
{ Unique Modifier }
-25(-30--20)% to all Elemental Resistances`)._unsafeUnwrap()
    const stats = initUiModFilters(item, { searchStatRange: 10 } as Parameters<typeof initUiModFilters>[1])
    const rarity = stats.find((s): s is StatFilter => !s.group && s.statRef.includes('Your other Modifiers'))!
    expect(rarity).toBeDefined()
    const [column] = pickStatColumns([{ ...rarity, disabled: false }])
    expect(column).toBeDefined()
    // The trade site sends a mod worded over two lines as one entry.
    const listing: ListingItem = {
      explicitMods: ['66% increased Rarity of Items found\nYour other Modifiers to Rarity of Items found do not apply', '-22% to all Elemental Resistances']
    }
    expect(listingStatValue(listing, column, item.category)).toBe(66)
    expect(listingExplicitStats(listing, item.category).map(s => s.ref)).toContain(rarity.statRef)
  })
})
