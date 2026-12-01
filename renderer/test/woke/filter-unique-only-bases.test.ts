// Bases that only exist as one unique (Guy, 2026-12-01): plain Ring is only
// ever Kalandra's Touch, Ruby Amulet only Star of Wraeclast. They show that
// unique's art, since they have none of their own.
import { beforeAll, describe, expect, it } from 'vitest'
import { ITEM_BY_REF } from '@/assets/data'
import { UNIQUE_ONLY, baseInfo } from '@/web/woke/loot-filter/gear-bases'
import { loadGameData } from '../helpers/game-data'

describe('unique-only bases', () => {
  beforeAll(loadGameData)

  it('take their unique\'s art', () => {
    for (const [base, unique] of Object.entries(UNIQUE_ONLY)) {
      const art = ITEM_BY_REF('UNIQUE', unique)?.[0]?.icon
      expect(art).toBeTruthy()
      const own = ITEM_BY_REF('ITEM', base)?.[0]?.icon
      expect(baseInfo(base).icon).toBe(own && own !== '%NOT_FOUND%' ? own : art)
    }
    expect(baseInfo('Ring').icon).toBe(ITEM_BY_REF('UNIQUE', "Kalandra's Touch")?.[0]?.icon)
  })

  it('name a unique on that base', () => {
    for (const [base, unique] of Object.entries(UNIQUE_ONLY)) expect(ITEM_BY_REF('UNIQUE', unique)?.[0]?.unique?.base).toBe(base)
  })
})
