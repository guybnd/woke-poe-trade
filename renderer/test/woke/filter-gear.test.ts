// The saved base ranks settings (gear.ts): only what the game and the filter
// can take is read back.
import { describe, it, expect } from 'vitest'
import { normalizeGear } from '@/web/woke/loot-filter/gear'

describe('base ranks settings', () => {
  it('keeps only a mark in a saved config', () => {
    const g = normalizeGear({ look: { rarityText: true, magic: {}, rare: {}, quality: { fontSize: 40, border: null } } })
    expect(g.look.quality).toEqual({ border: null })
    expect(normalizeGear({}).look.quality).toEqual({})
  })

  it('drops base names a share code could break the filter with', () => {
    const g = normalizeGear({ moves: { 'Vaal Regalia"\nShow\n\tBaseType "Mirror of Kalandra': 'r1', 'Vaal Regalia': 'r1' }, build: { auto: true, extra: ['a"b', 'Hubris Circlet'], removed: ['x\ny'] } } as never)
    expect(Object.keys(g.moves)).toEqual(['Vaal Regalia'])
    expect(g.build.extra).toEqual(['Hubris Circlet'])
    expect(g.build.removed).toEqual([])
  })
})
