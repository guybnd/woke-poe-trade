import { describe, it, expect } from 'vitest'
import { alwaysCount, alwaysLists, resetAlways } from '@/web/woke/loot-filter/always-on'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-weights'
import type { CurrencyItem } from '@/web/woke/loot-filter/currency-weights'

const item = (name: string, cat: string, more: Partial<CurrencyItem> = {}) => ({ name, cat, chaos: 1, full: 20, est: false, type: 'currency', cls: 'Stackable Currency', ...more }) as CurrencyItem

describe('Always on page', () => {
  it('lists default Always sections, floors and rows you set; hidden ones on their own tab', () => {
    const c = defaultCurrency()
    c.catMode = { tattoos: 'off', essences: 'always' }
    c.items = { 'Divine Orb': { step: 5 }, 'Orb of Fusing': { min: 2 }, 'Scroll of Wisdom': { supply: 10 }, 'Portal Scroll': { step: 0 } }
    const items = [item('Divine Orb', 'orbs'), item('Orb of Fusing', 'orbs'), item('Any unique, 6-link', 'uniqlinks', { floor: 4, type: 'uniques' })]
    const l = alwaysLists(c, items)
    const shown = Object.fromEntries(l.shown.map(g => [g.id, g.rows.map(r => r.name)]))
    expect(shown.sections).toEqual(expect.arrayContaining(['Essences']))
    expect(l.shown.find(g => g.id === 'sections')!.rows.find(r => r.cat === 'essences')!.mine).toBe(true)
    // Boss drops and chase uniques are Always by default: listed, not yours to reset.
    expect(l.shown.find(g => g.id === 'sections')!.rows.some(r => r.cat === 'uniqboss' && !r.mine)).toBe(true)
    expect(l.shown.find(g => g.id === 'floors')!.rows.map(r => r.cat)).toEqual(['uniqlinks'])
    expect(shown.own).toEqual(['Divine Orb', 'Orb of Fusing', 'Scroll of Wisdom'])
    const hidden = Object.fromEntries(l.hidden.map(g => [g.id, g.rows.map(r => r.name)]))
    expect(hidden.sections).toEqual(['Tattoos'])
    expect(hidden.own).toEqual(['Portal Scroll'])
    expect(alwaysCount(l.hidden)).toBe(2)
  })
  it('Reset takes one thing back and drops an empty edit', () => {
    const c = defaultCurrency()
    c.catMode = { tattoos: 'off' }
    c.items = { 'Divine Orb': { step: 5, price: 100 }, 'Portal Scroll': { step: 0 } }
    const l = alwaysLists(c, [])
    for (const g of [...l.shown, ...l.hidden]) for (const r of g.rows) if (r.mine) resetAlways(c, r)
    expect(c.catMode.tattoos).toBeUndefined()
    expect(c.items).toEqual({ 'Divine Orb': { price: 100 } })
  })
})

describe('Always on: own steps and rulers', () => {
  it('lists pages and sections with their own steps or ruler, and Reset drops them', () => {
    const c = defaultCurrency()
    c.offBy = { all: [1], currency: [1], orbs: [1, 2], nosuch: [1] }
    c.rulers = { essences: [1, 2, 4, 8, 100] }
    const l = alwaysLists(c, [])
    const rows = l.shown.find(g => g.id === 'ownsteps')!.rows
    expect(rows.map(r => r.key).sort()).toEqual(['off:currency', 'off:orbs', 'ruler:essences'])
    for (const r of rows) resetAlways(c, r)
    expect(c.offBy).toEqual({ all: [1], nosuch: [1] })
    expect(c.rulers).toEqual({})
  })
})
