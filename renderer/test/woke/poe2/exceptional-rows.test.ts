// The Uniques page's Exceptional uniques boxes (WOKEPOET-1026): a multiplier
// set by hand is saved, checked, and the PoE 2 filter uses it.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { poe2Filter, setupPoe2Filter, teardownPoe2Filter, verdict } from '../../helpers/poe2/poe2-filter'
import { defaultCurrency, normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import { EXCEPTIONAL_KINDS, exceptionalKinds } from '@/web/woke/loot-filter/currency-weights'

beforeAll(setupPoe2Filter, 60000)
afterAll(teardownPoe2Filter)

// A real PoE 2 copy (testing/fixtures/poe2/UniqueItem.txt).
const spark = (extra: string[] = []) => [
  'Item Class: Foci', 'Rarity: Unique', 'The Eternal Spark', 'Crystal Focus', '--------',
  ...extra, 'Item Level: 81', '--------', '56(50-70)% increased Energy Shield'
]
const SOCKETS2 = ['Sockets: S S ', '--------']
const stepOf = (v: { visibility: string, tier: string | null }) => v.visibility === 'Hide' ? 0 : Number(/^s(\d)$/.exec(v.tier ?? '')?.[1] ?? 1)

describe('exceptional unique multipliers set by hand', () => {
  it('are saved when in range, dropped otherwise', () => {
    const c = normalizeCurrency({ ...defaultCurrency(), exceptional: { socket: 3, twice: 0, q21: 'x', bogus: 9 } as unknown as { socket: number } })
    expect(c.exceptional).toEqual({ socket: 3 })
    expect(normalizeCurrency({ ...defaultCurrency(), exceptional: { twice: 9999 } }).exceptional).toBeUndefined()
    expect(normalizeCurrency(defaultCurrency()).exceptional).toBeUndefined()
  })

  it('replace the built-in one, and the biggest still goes first', () => {
    expect(exceptionalKinds({}).map(k => k.mult)).toEqual(EXCEPTIONAL_KINDS.map(k => k.mult))
    const kinds = exceptionalKinds({ exceptional: { q21: 100 } })
    expect(kinds[0]).toMatchObject({ id: 'q21', mult: 100 })
    expect(kinds.map(k => k.mult)).toEqual([...kinds.map(k => k.mult)].sort((a, b) => b - a))
  })

  it('the PoE 2 filter uses them: ×1 counts as the plain unique, ×500 as loud as it goes', () => {
    const at = (socket: number) => poe2Filter('6-UBER-PLUS-STRICT', p => { p.currency.exceptional = { socket } })
    const plain = stepOf(verdict(at(1), spark(), 80))
    const low = stepOf(verdict(at(1), spark(SOCKETS2), 80))
    const high = verdict(at(500), spark(SOCKETS2), 80)
    expect(low).toBe(plain)
    expect(stepOf(high)).toBeGreaterThan(plain)
    expect(high.note).toMatch(/extra socket \(×500\)/)
  })
})
