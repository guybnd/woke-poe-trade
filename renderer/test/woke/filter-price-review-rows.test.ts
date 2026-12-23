// The Prices tab's one-line rows, round 2 (Guy's picks, 2026-12-15,
// WOKEPOET-1002): step labels that read at full strength, section chips on
// one line, the doubt reason rounded like the change chip.
import { describe, it, expect } from 'vitest'
import { TAG_CONTRAST, contrast, readableTag } from '@/web/woke/loot-filter/step-tag'
import { changeText, chipLine, doubtWhy, topUniqueOf } from '@/web/woke/loot-filter/price-review'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import { currencyFullLook } from '@/web/woke/loot-filter/loot-looks'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { scaled } from '@/web/woke/loot-filter/loot-strictness'
import type { Colour } from '@/web/woke/loot-filter/edits'

const rgb = (s: string): Colour => { const m = /rgb\((\d+), (\d+), (\d+)\)/.exec(s)!; return [+m[1], +m[2], +m[3], 255] }

describe('step labels at full strength (label=A)', () => {
  it('drops the filter\'s see-through alpha', () => {
    const t = readableTag({ text: [255, 200, 120, 90], background: [30, 15, 6, 120], border: [208, 122, 58, 100] })
    expect(t).toEqual({ color: 'rgb(255, 200, 120)', background: 'rgb(30, 15, 6)', borderColor: 'rgb(208, 122, 58)' })
  })

  it('pale text on a pale box takes the border colour (Big)', () => {
    const t = readableTag({ text: [240, 200, 188, 255], background: [246, 240, 230, 255], border: [184, 68, 28, 255] })
    expect(t.color).toBe('rgb(184, 68, 28)')
  })

  // Guy 2026-12-15: salmon text on white still read pale at 3:1.
  it('salmon on white (3.3:1) takes the border, or dark text', () => {
    const salmon: Colour = [226, 104, 80, 255]
    expect(contrast(salmon, [255, 255, 255, 255])).toBeLessThan(TAG_CONTRAST)
    expect(readableTag({ text: salmon, background: [255, 255, 255, 255], border: [184, 68, 28, 255] }).color).toBe('rgb(184, 68, 28)')
    expect(readableTag({ text: salmon, background: [255, 255, 255, 255], border: [255, 255, 255, 255] }).color).toBe('rgb(20, 14, 8)')
  })

  it('with no usable border, black on light and white on dark', () => {
    expect(readableTag({ text: [250, 250, 250, 255], background: [246, 240, 230, 255] }).color).toBe('rgb(20, 14, 8)')
    expect(readableTag({ text: [10, 10, 10, 255], background: [20, 10, 5, 255], border: null }).color).toBe('rgb(255, 255, 255)')
  })

  it('every default step reads, in PoE 1 and PoE 2 sections', () => {
    const c = scaled({ ...defaultCurrency(), on: true }, null)
    for (const cat of ['orbs', 'orbs2', 'uniques', 'cards']) {
      for (const step of [1, 2, 3, 4, 5] as const) {
        const t = readableTag(currencyFullLook(step, cat, c))
        expect(contrast(rgb(t.color), rgb(t.background)), `${cat} step ${step}`).toBeGreaterThanOrEqual(TAG_CONTRAST)
      }
    }
  })
})

describe('section chips on one line (chips=A)', () => {
  const cats = ['Uniques', 'Runes', 'Boss drops', 'Essences', 'Alloys', 'Soul cores', 'Catalysts'].map((id, i) => ({ id, n: 50 - i }))
  it('the 5 biggest, the rest under More', () => {
    const { line, more } = chipLine(cats, null)
    expect(line.map(c => c.id)).toEqual(['Uniques', 'Runes', 'Boss drops', 'Essences', 'Alloys'])
    expect(more.map(c => c.id)).toEqual(['Soul cores', 'Catalysts'])
  })
  it('a section picked from More takes a spot on the line', () => {
    const { line, more } = chipLine(cats, 'Catalysts')
    expect(line.map(c => c.id).at(-1)).toBe('Catalysts')
    expect(more.map(c => c.id)).toEqual(['Soul cores'])
    expect(chipLine(cats, 'Runes').line).toHaveLength(5)
  })
})

describe('the ! reason (reason=B)', () => {
  it('a rise reads as the change chip does', () => {
    const m = { ref: 0.98, live: 101 }
    expect(doubtWhy(m, null, null)).toBe(`${changeText(m)} jump`)
    expect(doubtWhy({ ref: 1.2, live: 1439 }, null, null)).toBe('×1,200 jump')
  })
  it('few listings on the new price come first', () => {
    expect(doubtWhy({ ref: 0.98, live: 101 }, { chaos: 101, list: 3 }, null)).toBe('3 listings')
  })
  it('a big drop is no jump', () => {
    expect(doubtWhy({ ref: 20, live: 1.3 }, null, null)).toBe('price moved')
  })
})

describe('a unique base names its unique (Guy 2026-12-15)', () => {
  const base = (extra: Partial<CurrencyItem>): CurrencyItem => ({ name: 'Crumbling Maul', cls: 'Two Hand Maces', type: 'uniques', tier: null, cat: 'uniqplain', chaos: 23, est: false, full: 1, ...extra })
  it('PoE 2: the unique whose price it carries', () => {
    expect(topUniqueOf(base({ top: 'Quecholli', of: 1 }))).toEqual({ name: 'Quecholli' })
  })
  it('PoE 1: a base priced by its average says so', () => {
    expect(topUniqueOf(base({ name: 'Leather Belt', avg: true, of: 3 }))).toEqual({ name: 'Leather Belt', avg: true, of: 3 })
  })
  it('one unique on an average base: that unique, from its list', () => {
    const uniques = [{ name: 'Headhunter', chaos: 9000, tier: null, counted: false, chase: true, out: true }, { name: 'Wurm\'s Molt', chaos: 2, tier: null, counted: true, chase: false, out: false }]
    expect(topUniqueOf(base({ name: 'Leather Belt', avg: true, of: 1, uniques }))).toEqual({ name: 'Wurm\'s Molt' })
  })
  it('not a unique base: nothing', () => {
    expect(topUniqueOf(base({ type: 'currency' as CurrencyItem['type'], top: 'x' }))).toBeNull()
    expect(topUniqueOf(undefined)).toBeNull()
  })
})
