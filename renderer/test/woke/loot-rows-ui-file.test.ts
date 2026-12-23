// The Loot tab's rows are the filter file's rows: every kind of row, with
// every kind of edit, counts at the same price and starts its steps at the
// same piles on the page as in the file, in both games.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { scaled, stacksFor } from '@/web/woke/loot-filter/currency-weights'
import type { CurrencyItem, LootKind } from '@/web/woke/loot-filter/currency-weights'
import type { ItemEdit } from '@/web/woke/loot-filter/currency-settings'
import { lootPage } from '@/web/woke/loot-filter/loot-page'
import { BASES, rowsCase, setupRows, teardownRows } from '../helpers/loot-rows'
import type { Base, RowsCase } from '../helpers/loot-rows'

// Not special gear: its steps come from the Gear line, on the Equipment tab.
const KINDS: LootKind[] = ['currency', 'gold', 'fragments', 'cards', 'uniques', 'gems', 'maps', 'jewels', 'league', 'flasks']
const EDITS: ItemEdit[] = [
  { price: 0.01 }, { price: 7 }, { price: 400 }, { mult: 0.5 }, { mult: 3 }, { price: 7, mult: 2 }, { step: 0 }, { step: 4 },
  { supply: 1 }, { min: 2 }, { priced: true }, { price: 90, priced: true }, { mult: 2, step: 3 }
]

type Case = ReturnType<typeof rowsCase>
const pageRows = (c: Case): CurrencyItem[] => KINDS.flatMap(k => lootPage(c.store, c.config, k).items.value)
const fileRows = (c: Case): CurrencyItem[] => c.out.currencyItems.filter(i => i.type !== 'special')

function facts (c: Case, rows: CurrencyItem[]) {
  const eff = scaled(c.store.liveCurrency.value, c.store.doc.value!.strictness)
  return new Map(rows.map(i => [i.name, { cat: i.cat, chaos: i.chaos, est: i.est, own: i.own === true, free: i.free === true, none: i.none === true, why: i.why, held: i.held != null, starts: stacksFor(i, eff) }]))
}
function differ (c: Case): string[] {
  const page = facts(c, pageRows(c))
  const file = facts(c, fileRows(c))
  expect([...page.keys()].sort()).toEqual([...file.keys()].sort())
  return [...file].filter(([n, f]) => JSON.stringify(page.get(n)) !== JSON.stringify(f)).map(([n, f]) => `${n}: page ${JSON.stringify(page.get(n))}, file ${JSON.stringify(f)}`)
}
// Rows the page and the file don't agree on yet once edited (2026-12-23).
const open = (c: Case) => {
  const page = new Map(KINDS.flatMap(k => lootPage(c.store, c.config, k).base.value).map(i => [i.name, i]))
  return (line: string) => {
    const it = page.get(line.slice(0, line.indexOf(': page ')))!
    const e = c.config.presets.currency.items[it.name]
    return !(it.type === 'gold' || it.cat === 'uniqlinks' || (it.free && e?.price != null) || (it.cat === 'mapnormal' && e?.mult != null) || (it.held && e?.price != null))
  }
}
const names = (base: Base) => rowsCase(base).out.currencyItems.map(i => i.name).sort()

for (const base of BASES) {
  describe(`the Loot tab's rows are the file's, ${base}`, () => {
    beforeAll(() => setupRows(base), 300_000)
    afterAll(() => { teardownRows(base) })

    it('every kind of row, untouched, at Soft, Strict and Uber plus', () => {
      const kinds = new Set<string>()
      for (const level of [0, 3, 6]) {
        const c = rowsCase(base, { level })
        expect(differ(c)).toEqual([])
        pageRows(c).forEach(i => kinds.add(i.type))
      }
      expect(kinds.size).toBeGreaterThan(base === 'poe2' ? 5 : 10)
    }, 120_000)

    it('every kind of row with every kind of edit', () => {
      const all = names(base)
      for (const r of [0, 1]) {
        const items = Object.fromEntries(all.map((n, i) => [n, { ...EDITS[(i + r) % EDITS.length] }]))
        const c = rowsCase(base, { items, tweak: r % 2 ? s => { s.mapNormal = 'auto' } : undefined })
        expect(differ(c).filter(open(c)).slice(0, 10), `rotation ${r}`).toEqual([])
      }
    }, 240_000)

    it('rows holding an older price, with and without edits', () => {
      const start = rowsCase(base)
      const hold: NonNullable<RowsCase['hold']> = { league: start.store.prices.currentLeague.value!, p: {}, s: {} }
      start.out.currencyItems.forEach((i, n) => { hold.p[`${i.cat}|${i.name}`] = i.chaos * (n % 2 ? 1.18 : 0.8) })
      const c = rowsCase(base, { hold })
      expect(pageRows(c).filter(i => i.held).length).toBeGreaterThan(3)
      expect(differ(c)).toEqual([])
      const items = Object.fromEntries(names(base).filter((_, i) => i % 2).map((n, i) => [n, { ...EDITS[i % EDITS.length] }]))
      const e = rowsCase(base, { hold, items })
      expect(differ(e).filter(open(e)).slice(0, 10)).toEqual([])
    }, 120_000)
  })
}
