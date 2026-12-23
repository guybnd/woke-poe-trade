// Gem folds split by level and quality, corrupted first (Guy 2026-11-28: "these sections very dense").
import { afterAll, beforeAll, describe, it, expect } from 'vitest'
import type { CStep, ItemEdit } from '@/web/woke/loot-filter/currency-settings'
import { gemBaseName } from '@/web/woke/loot-filter/gem-bases'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { rowsCase, setupRows, teardownRows } from '../helpers/loot-rows'
import { subgroupOf } from '@/web/woke/loot-filter/loot-sections'
it('bands', () => {
  expect(['Arc 1', 'Arc 1/20', 'Arc 20', 'Arc 20/20', 'Arc 20/20c', 'Arc 21c', 'Arc 21/20c', 'Arc 21/23c', 'Arc 20/23c'].map(n => subgroupOf(n, 'gemskill')))
    .toEqual(['1/0+', '1/20', '20/0', '20/20', 'Corrupted · 20/20', 'Corrupted · 21/20', 'Corrupted · 21/20', 'Corrupted · 21/23', 'Corrupted · 20/23'])
  expect(['Vaal Grace 20/20c', 'Vaal Grace 21/20c'].map(n => subgroupOf(n, 'gemvaal'))).toEqual(['20/20', '21/20'])
  expect(subgroupOf('Enlighten Support 4/20c', 'gemexc')).toBe(null)
})

describe.each(['poe1', 'poe2'] as const)('a gem band set by hand, %s', base => {
  beforeAll(() => setupRows(base))
  afterAll(() => teardownRows(base))

  const baseOf = (i: CurrencyItem) => base === 'poe1' ? gemBaseName(i.bt ?? i.name) : undefined
  // A gem exactly on its row's band.
  const drop = (i: CurrencyItem): ItemFacts => {
    const n = (k: string, or: number) => Number(i.conds?.find(c => c.key === k)?.values[0] ?? or)
    return {
      name: i.name,
      itemClass: i.cls.split('|')[0],
      baseType: i.bt ?? i.name,
      rarity: 'Gem',
      gemLevel: n('GemLevel', 1),
      quality: n('Quality', 0),
      corrupted: i.conds?.some(c => c.key === 'Corrupted') ?? false,
      transfigured: baseOf(i) != null,
      filterBase: baseOf(i),
      areaLevel: 80,
      influences: [],
      explicitModNames: []
    } as unknown as ItemFacts
  }
  const stepIn = (doc: FilterDoc, i: CurrencyItem) => { const m = matchItem(doc, drop(i)); return m.visibility === 'Hide' ? 0 : Number(m.final?.block.tier?.slice(1)) }

  it('shows at its step whatever the wider bands of its gem say, and 0 hides it', () => {
    const was = rowsCase(base).out
    const gems = new Map<string, CurrencyItem[]>()
    for (const i of was.currencyItems.filter(x => x.cat.startsWith('gem') && (base === 'poe2' || !x.name.includes('(')))) gems.set(i.bt ?? i.name, [...gems.get(i.bt ?? i.name) ?? [], i])
    // The game knows a transfigured gem only by its base: one with others on
    // that base can't have a step of its own.
    const versions = new Map<string, number>()
    for (const [i] of gems.values()) if (baseOf(i)) versions.set(baseOf(i)!, (versions.get(baseOf(i)!) ?? 0) + 1)
    for (const [k, [i]] of gems) if (versions.get(baseOf(i) ?? '')! > 1 || (baseOf(i) && i.cat !== 'gemtrans')) gems.delete(k)
    // ("Vaal Arc (Arc of Surging)" is a price list's name, no item's.)
    // One band of every gem, each at a step in turn.
    const set = [...gems.values()].map((bands, n) => [bands[n % bands.length], (n % 6) as CStep] as const)
    expect(set.length).toBeGreaterThan(20)
    const now = rowsCase(base, { items: Object.fromEntries(set.map(([i, step]) => [i.name, { step } as ItemEdit])) }).out.doc
    expect(set.filter(([i, step]) => stepIn(now, i) !== step).map(([i, step]) => `${i.name}: ${step}, is ${stepIn(now, i)}`)).toEqual([])
    // The gem's other bands stay as loud, but where the one you set was what made them so.
    const quieter = [...gems.values()].flatMap((bands, n) => bands
      .filter(b => b !== set[n][0] && stepIn(now, b) < stepIn(was.doc, b) && stepIn(was.doc, b) !== stepIn(was.doc, set[n][0]))
      .map(b => `${b.name}: ${stepIn(was.doc, b)} to ${stepIn(now, b)}, ${set[n][0].name} at ${set[n][1]}`))
    expect(quieter).toEqual([])
  })
})
