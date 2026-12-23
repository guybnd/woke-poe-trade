import { describe, expect, it } from 'vitest'
import { canBeRows } from '@/web/woke/loot-filter/can-be'
import type { DropUnique } from '@/web/woke/loot-filter/economy'
import type { CStep } from '@/web/woke/loot-filter/currency-settings'

const u = (name: string, chaos: number, extra: Partial<DropUnique> = {}): DropUnique => ({ name, chaos, tier: 4, counted: true, chase: false, out: false, ...extra })
const step = (v: number): CStep => v >= 10 ? 4 : v >= 3 ? 3 : v >= 1 ? 2 : 1

// The Can be list the Alt+F card and the row panel share (Guy's layout A).
describe('Can be list', () => {
  const list = [u('Machina Mitts', 7), u('Thunderfist', 8), u("Malachai's Mark", 39, { counted: false, noDrop: true, boss: true })]

  it('puts the average between the rows at its price, boss-only uniques last', () => {
    const rows = canBeRows(list, 7.5, 1, step)
    expect(rows.map(r => r.avg ? '~avg' : r.name)).toEqual(['Thunderfist', '~avg', 'Machina Mitts', "Malachai's Mark"])
    expect(rows.find(r => r.name === 'Thunderfist')).toMatchObject({ chance: '50%', step: 3 })
    expect(rows.at(-1)).toMatchObject({ boss: true, noDrop: true, step: 4 })
  })

  it('shows prices after the base bias', () => {
    const rows = canBeRows(list, 3.75, 0.5, step)
    expect(rows.find(r => r.name === 'Thunderfist')?.chaos).toBe(4)
    expect(rows.find(r => r.avg)?.chaos).toBe(3.75)
  })

  it('a ticked boss unique sorts among the drops', () => {
    const ticked = [u('Machina Mitts', 7), u('Thunderfist', 8), u("Malachai's Mark", 39, { boss: true, bossIn: true })]
    expect(canBeRows(ticked, 18, 1, step)[0]).toMatchObject({ name: "Malachai's Mark", bossIn: true })
  })

  it('no Average row when one unique makes the average (Briskwrap, PoE 2)', () => {
    const rows = canBeRows([u('Briskwrap', 0.57)], 0.57, 1, step)
    expect(rows.map(r => r.avg ? '~avg' : r.name)).toEqual(['Briskwrap'])
    // A chase unique beside it isn't counted: still one in the average.
    const withChase = canBeRows([u('Headhunter', 9800, { counted: false, chase: true }), u("Wurm's Molt", 2)], 2, 1, step)
    expect(withChase.some(r => r.avg)).toBe(false)
  })

  it('nothing to list when no unique drops at random', () => {
    expect(canBeRows([u('Voidforge', 30, { counted: false, noDrop: true, boss: true })], 30, 1, step)).toEqual([])
  })
})
