// The small rules every price reader shares: which row a name takes
// (shared/price-row.ts) and how the loaded text is searched
// (background/price-blob.ts), on real rows from both games.
import { describe, expect, it } from 'vitest'
import { findRow, findRowByName, findVariants, splitJsonBlob } from '@/web/background/price-blob'
import { cheapestByName, cheapestRow, itemChaos, rowsByName } from '@/web/woke/shared/price-row'
import { FEEDS } from '../helpers/price-feeds'

describe('PoE 1 (Covens)', async () => {
  const db = splitJsonBlob(await FEEDS.poe1())

  it('finds a row by its exact variant, and every variant of a name', () => {
    expect(findRow(db, { ns: 'UNIQUE', name: 'Voidforge', variant: 'Infernal Sword, 6L' })).toMatchObject({ info: { chaos: 2440 }, slug: 'unique-weapons' })
    expect(findRow(db, { ns: 'UNIQUE', name: 'Voidforge', variant: undefined })).toBeNull()
    const rows = findVariants(db, 'UNIQUE', 'Voidforge')
    expect(rows.map(r => r.chaos)).toEqual([3740, 2440, 1910])
    expect(findRowByName(db, 'UNIQUE', 'Voidforge')?.chaos).toBe(3740)
    expect(cheapestRow(rows)?.variant).toBe('Infernal Sword')
    expect(cheapestRow([])).toBeUndefined()
  })

  it('files rows by name, and takes the cheapest of each', () => {
    const rows = [...findVariants(db, 'UNIQUE', 'Combat Focus'), ...findVariants(db, 'UNIQUE', 'Voidforge')]
    expect(rowsByName(rows).get('Combat Focus')).toHaveLength(3)
    expect([...cheapestByName(rows, r => r.name)].map(([n, r]) => [n, r.chaos])).toEqual([['Combat Focus', 40], ['Voidforge', 1910]])
    expect([...cheapestByName(rows, r => r.name === 'Voidforge' ? r.name : null).keys()]).toEqual(['Voidforge'])
  })
})

describe('PoE 2', async () => {
  const db = splitJsonBlob(await FEEDS.poe2())
  const ninja = { findPriceByQuery: (q: Parameters<typeof findRow>[1]) => findRow(db, q)?.info ?? null }

  it('a Chaos Orb is 1, whatever its row says; no row is no price', () => {
    expect(findRowByName(db, 'ITEM', 'Chaos Orb')?.chaos).toBe(0.999798)
    expect(itemChaos(ninja, 'Chaos Orb')).toBe(1)
    expect(itemChaos(ninja, 'Exalted Orb')).toBe(0.0347457)
    expect(itemChaos(ninja, 'Not An Item')).toBeNull()
  })
})
