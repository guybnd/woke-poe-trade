// PoE 2's item and stat data loads in place of PoE 1's (WOKEPOET-731).
import { describe, it, expect } from 'vitest'
import * as Data from '@/assets/data'

describe('PoE 2 data', () => {
  it('loads, without stopping on PoE 1 stats it lacks', async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    expect(Data.isPoe2Data()).toBe(true)
    expect(Data.ITEM_BY_REF('ITEM', 'Rider Bow')?.length).toBe(1)
    expect(Data.ITEM_BY_REF('GEM', 'Abiding Hex')?.length).toBe(1)
    expect(Data.ITEM_BY_REF('ITEM', 'Rider Bow')?.[0].name).toBe('Rider Bow')
    expect(Data.STAT_BY_REF_V2('# Charm Slot')).toBeTruthy()
  })
})
