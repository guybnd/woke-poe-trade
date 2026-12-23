// The PoE 2 loot filter knows every drop, and lists only things that drop.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { poe2Composed, setupPoe2Filter, teardownPoe2Filter, verdict } from '../../helpers/poe2/poe2-filter'

beforeAll(setupPoe2Filter, 60000)
afterAll(teardownPoe2Filter)

describe('PoE 2 loot filter lists', () => {
  it('Vaal Siphoner is not an unknown item', () => {
    const v = verdict(poe2Composed().doc, ['Item Class: Incubators', 'Rarity: Currency', 'Vaal Siphoner'], 80)
    expect(`${v.type}/${v.tier}`).not.toBe('woke->rest/unknown')
  }, 60000)
  it('no Loot row for a [DNT] placeholder', () => {
    const names = poe2Composed().currencyItems.map(i => i.name)
    expect(names.filter(n => n.startsWith('[DNT]'))).toEqual([])
    expect(names).toContain('Vaal Siphoner')
  }, 60000)
})
