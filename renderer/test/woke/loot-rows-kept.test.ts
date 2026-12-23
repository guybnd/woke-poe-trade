// Lookups in a row (Ctrl+Space, the filter chip) share one row list until
// something it's made from changes (loot-rows.ts `keep`). Both games.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { lootRows } from '@/web/woke/loot-filter/loot-rows'
import { BASES, rowsCase, setupRows, teardownRows } from '../helpers/loot-rows'

vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: {} }))

describe.each(BASES)('rows kept between lookups, %s', base => {
  beforeAll(() => setupRows(base), 300_000)
  afterAll(() => { teardownRows(base) })

  it('are the same list, equal to a fresh one, until the filter or the prices change', () => {
    const { store } = rowsCase(base)
    const first = lootRows(store, { keep: true })
    expect(first.length).toBeGreaterThan(100)
    expect(first).toEqual(lootRows(store))
    expect(lootRows(store, { keep: true })[0]).toBe(first[0])

    const lookup = store.prices.lootLookup as { value: unknown }
    const real = lookup.value as (...args: unknown[]) => unknown
    lookup.value = (...args: unknown[]) => real(...args)
    const priced = lootRows(store, { keep: true })
    expect(priced[0]).not.toBe(first[0])
    expect(priced).toEqual(first)

    const doc = store.doc as { value: object }
    doc.value = { ...doc.value }
    expect(lootRows(store, { keep: true })[0]).not.toBe(priced[0])
  })

  it('a list without gems is never handed to a lookup that needs them', () => {
    const { store } = rowsCase(base)
    lootRows(store, { gems: false, keep: true })
    expect(lootRows(store, { keep: true })).toEqual(lootRows(store))
  })
})
