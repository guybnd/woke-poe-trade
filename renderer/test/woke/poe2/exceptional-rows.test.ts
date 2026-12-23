// The Uniques page's Exceptional uniques boxes (WOKEPOET-1026): a multiplier
// set by hand is saved, checked, and the PoE 2 filter uses it.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { poe2Filter, setupPoe2Filter, teardownPoe2Filter, verdict } from '../../helpers/poe2/poe2-filter'
import { defaultCurrency, normalizeCurrency } from '@/web/woke/loot-filter/currency-settings'
import { EXCEPTIONAL_KINDS, exceptionalKinds } from '@/web/woke/loot-filter/exceptional-uniques'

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
    // Ã—1 prices the row at its base's priciest unique, in chaos: at least the plain row.
    expect(low).toBeGreaterThanOrEqual(plain)
    expect(stepOf(high)).toBeGreaterThan(low)
    expect(high.note).toMatch(/extra socket \(×500\)/)
  })

  // Guy's corrupted 3-socket Briskwrap (2026-12-17) hid at 0.75 ex: a
  // corrupted extra socket counts ×12, an uncorrupted one ×25.
  it('a corrupted extra socket counts ×12 and shows through Uber strict', () => {
    const lines = fs.readFileSync(path.join(__dirname, '../../../../testing/fixtures/poe2/UniqueBriskwrapCorrupted3Sockets.txt'), 'utf8').replace(/\r\n/g, '\n').trimEnd().split('\n')
    for (const lv of ['3-STRICT', '5-UBER-STRICT']) {
      const doc = poe2Filter(lv)
      const v = verdict(doc, lines, 80)
      expect(v.visibility, lv).toBe('Show')
      expect(v.note, lv).toMatch(/extra socket, corrupted \(×12\)/)
      const clean = verdict(doc, lines.slice(0, lines.lastIndexOf('--------')), 80)
      expect(clean.note, lv).toMatch(/extra socket \(×25\)/)
    }
    // Two sockets is a body armour's own roll, corrupted or not.
    const two = fs.readFileSync(path.join(__dirname, '../../../../testing/fixtures/poe2/UniqueBriskwrapCorrupted3Sockets.txt'), 'utf8').replace(/\r\n/g, '\n').replace('Sockets: S S S ', 'Sockets: S S ').trimEnd().split('\n')
    expect(verdict(poe2Filter('5-UBER-STRICT'), two, 80).note).not.toMatch(/exceptional/)
  })
})
