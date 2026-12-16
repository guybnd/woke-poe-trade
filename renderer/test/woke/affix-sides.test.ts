// Guy's pick (2026-12-16): a rare's mods sit under Prefixes and Suffixes in
// the price check. sideOf reads a row's side from the item mods behind it;
// groupBySide gathers the side rows, prefixes first, each side's open-affix
// row last, and leaves every other row where it was.
import { describe, it, expect } from 'vitest'
import { ModifierType } from '@/parser/modifiers'
import { FilterTag, ItemHasEmptyModifier, type StatFilter } from '@/web/price-check/filters/interfaces'
import { sideOf, groupBySide } from '@/web/price-check/filters/affix-sides'

const mod = (type: ModifierType, generation?: 'prefix' | 'suffix') =>
  ({ modifier: { info: { type, generation } } }) as unknown as StatFilter['sources'][number]

const row = (text: string, sources: Array<StatFilter['sources'][number]>, extra: Partial<StatFilter> = {}) =>
  ({ text, tradeId: [`explicit.${text}`], tag: FilterTag.Explicit, sources, disabled: true, statRef: text, ...extra }) as StatFilter

const empty = (side: ItemHasEmptyModifier) =>
  row(`empty ${side}`, [], { tradeId: ['item.has_empty_modifier'], option: { value: side } })

const LIFE = row('life', [mod(ModifierType.Explicit, 'prefix')])
const RES = row('res', [mod(ModifierType.Explicit, 'suffix')])
const STR = row('str', [mod(ModifierType.Fractured, 'suffix')])
const TOTAL = row('total', [mod(ModifierType.Explicit, 'prefix'), mod(ModifierType.Crafted, 'suffix')])
const IMPLICIT = row('implicit', [mod(ModifierType.Implicit)])
const IMPLICIT_PLUS = row('implicit+suffix', [mod(ModifierType.Implicit), mod(ModifierType.Explicit, 'suffix')])
const ADDED = row('added', [])

describe('sideOf', () => {
  it('reads the side of the prefixes and suffixes behind a row', () => {
    expect(sideOf(LIFE)).toBe('prefix')
    expect(sideOf(STR)).toBe('suffix')
    expect(sideOf(TOTAL)).toBe('both')
  })
  it('an implicit in a total doesn\'t make it "both"; an implicit alone has no side', () => {
    expect(sideOf(IMPLICIT_PLUS)).toBe('suffix')
    expect(sideOf(IMPLICIT)).toBeNull()
    expect(sideOf(ADDED)).toBeNull()
  })
  it('an open-affix row\'s side is its option', () => {
    expect(sideOf(empty(ItemHasEmptyModifier.Prefix))).toBe('prefix')
    expect(sideOf(empty(ItemHasEmptyModifier.Suffix))).toBe('suffix')
  })
})

describe('groupBySide', () => {
  const r = (filter: StatFilter) => ({ filter })
  it('prefixes, then suffixes, then both, where the first side row was; the rest keep their place', () => {
    const rows = [IMPLICIT, RES, LIFE, ADDED, TOTAL, STR].map(r)
    expect(groupBySide(rows, true).map(x => x.filter.text)).toEqual(['implicit', 'life', 'res', 'str', 'total', 'added'])
  })
  it('each side\'s open-affix row goes last in its side', () => {
    const rows = [empty(ItemHasEmptyModifier.Suffix), RES, empty(ItemHasEmptyModifier.Prefix), LIFE].map(r)
    expect(groupBySide(rows, true).map(x => x.filter.text)).toEqual(['life', 'empty 1', 'res', 'empty 2'])
  })
  it('off (not a rare with sides): unchanged', () => {
    const rows = [RES, LIFE].map(r)
    expect(groupBySide(rows, false).map(x => x.filter.text)).toEqual(['res', 'life'])
  })
})
