// Prices found by name: the same rows as reading through the whole text finds.
import { describe, expect, test } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { findRow, findRowByName, findVariants, splitJsonBlob } from '@/web/background/price-blob'
import type { NinjaDenseInfo } from '@/web/background/price-blob'

type Row = Omit<NinjaDenseInfo, 'graph'> & { graph: number[] }
const text = (types: Record<string, Row[]>) => JSON.stringify({ itemOverviews: Object.entries(types).map(([type, lines]) => ({ type, lines })) })
const row = (name: string, chaos: number, variant?: string): Row => ({ name, ...(variant != null ? { variant } : {}), chaos, graph: [0] })

describe('prices by name', () => {
  test("a league's rows are each found, in the text's order", () => {
    const saved = JSON.parse(fs.readFileSync(path.resolve(import.meta.dirname, '../../../testing/fixtures/drops/poe1-prices.json'), 'utf8')) as { items: Array<[string, string, string | null, number]> }
    const types: Record<string, Row[]> = {}
    for (const [type, name, variant, chaos] of saved.items) (types[type] ??= []).push(row(name, chaos, variant ?? undefined))
    const db = splitJsonBlob(text(types))
    for (const ns of new Set(db.map(b => b.ns))) {
      const rows = db.filter(b => b.ns === ns).flatMap(b => types[/"type":"(\w+)"/.exec(b.lines)![1]].map(info => ({ info, slug: b.url })))
      expect(rows.length).toBeGreaterThan(5)
      const names = Map.groupBy(rows, r => r.info.name)
      for (const [name, all] of names) {
        expect(findVariants(db, ns, name)).toEqual(all.filter(r => r.info.variant != null).map(r => r.info))
        expect(findRow(db, { ns, name, variant: undefined })).toEqual(all.find(r => r.info.variant == null) ?? null)
        const one = all.at(-1)!
        expect(findRow(db, { ns, name, variant: one.info.variant })).toEqual(all.find(r => r.info.variant === one.info.variant))
        expect(findRowByName(db, ns, name)?.name).toBe(name)
      }
    }
  })
  test('quotes, letters beyond ASCII and names inside names', () => {
    const db = splitJsonBlob(text({ UniqueWeapon: [row('The "Best" Axe', 1), row('Mjölner', 2), row('Mjölner', 3, 'Fire'), row('Axe', 4), row('\\', 5)] }))
    for (const [name, chaos] of [['The "Best" Axe', 1], ['Mjölner', 2], ['Axe', 4], ['\\', 5]] as const) expect(findRowByName(db, 'UNIQUE', name)?.chaos).toBe(chaos)
    expect(findVariants(db, 'UNIQUE', 'Mjölner').map(r => r.chaos)).toEqual([3])
    for (const name of ['', 'The ', 'The "Best"', 'Best', 'Mjolner', 'axe']) expect(findRowByName(db, 'UNIQUE', name)).toBeNull()
    expect(findRowByName(db, 'ITEM', 'Axe')).toBeNull()
    expect(findRowByName([], 'ITEM', 'Axe')).toBeNull()
  })
})
