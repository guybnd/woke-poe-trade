import { afterEach, describe, it, expect } from 'vitest'
import { alwaysCount, alwaysLists, byPage, mineIn, resetAlways, setItemStep, setSectionMode } from '@/web/woke/loot-filter/always-on'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { sectionMode } from '@/web/woke/loot-filter/loot-sections'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'
import { lootGame } from '@/web/woke/loot-filter/loot-game'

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

describe('Always on: by page (tidy-up C)', () => {
  it('names a one-row floor by its row, groups by page, folds own steps, filters yours and by name', () => {
    const c = defaultCurrency()
    c.items = { 'Divine Orb': { step: 5 } }
    c.offBy = { all: [1], orbs: [1, 2] }
    const items = [item('Divine Orb', 'orbs'), item('Fractured cluster jewel', 'jewclus', { floor: 3, type: 'jewels', bt: 'Large Cluster Jewel' })]
    const l = alwaysLists(c, items)
    const floor = l.shown.find(g => g.id === 'floors')!.rows[0]
    expect(floor.name).toBe('Fractured cluster jewel')
    expect(floor.item).toBe('Fractured cluster jewel')
    expect(floor.art).toBe('Large Cluster Jewel')
    const v = byPage(l.shown)
    expect(v.pages.map(p => p.kind)).toEqual(expect.arrayContaining(['currency', 'uniques', 'jewels']))
    expect(v.pages.flatMap(p => p.rows).some(r => r.reason === 'steps')).toBe(false)
    expect(v.steps.map(r => r.key)).toEqual(['off:orbs'])
    expect(byPage(l.shown, { only: true }).pages.flatMap(p => p.rows).map(r => r.key)).toEqual(['step:Divine Orb'])
    expect(byPage(l.shown, { q: 'divine' }).pages.flatMap(p => p.rows).map(r => r.key)).toEqual(['step:Divine Orb'])
    expect(mineIn(l.shown)).toBe(2)
  })
  it('cluster jewels start By price (Guy 2026-11-30), jewels and abyss jewels Always', () => {
    const c = defaultCurrency()
    expect(sectionMode(c, 'jewclus')).toBe('auto')
    expect(sectionMode(c, 'jewplain')).toBe('always')
    expect(sectionMode(c, 'jewabyss')).toBe('always')
  })
})

describe('Always on: inline changes (2C)', () => {
  it('sets a section mode and drops it when back to the default; sets and clears an item step', () => {
    const c = defaultCurrency()
    setSectionMode(c, 'uniqboss', 'auto')
    expect(c.catMode.uniqboss).toBe('auto')
    setSectionMode(c, 'uniqboss', 'always')
    expect(c.catMode.uniqboss).toBeUndefined()
    c.items = { 'Divine Orb': { step: 5, price: 100 } }
    setItemStep(c, 'Divine Orb', 2)
    expect(c.items['Divine Orb']).toEqual({ step: 2, price: 100 })
    setItemStep(c, 'Divine Orb', null)
    expect(c.items['Divine Orb']).toEqual({ price: 100 })
    setItemStep(c, 'Portal Scroll', 0)
    expect(c.items['Portal Scroll']).toEqual({ step: 0 })
  })
})

describe('Always on: a section named once', () => {
  const rowsOf = (l: ReturnType<typeof alwaysLists>, cat: string) => l.shown.flatMap(g => g.rows).filter(r => r.cat === cat)
  afterEach(() => { lootGame.value = 'poe1' })

  it('PoE 2: Lineage supports are one row, with their floor on it', () => {
    lootGame.value = 'poe2'
    const items = ["Uul-Netol's Embrace", "Seraph's Heart"].map(n => item(n, 'gemlineage2', { floor: 3, type: 'gems' }))
    const rows = rowsOf(alwaysLists(defaultCurrency(), items), 'gemlineage2')
    expect(rows.map(r => [r.key, r.step])).toEqual([['sec:gemlineage2', 3]])
    expect(rows[0].why).toBe('Always by default · 2 items · at least Decent')
  })

  it('PoE 1: a section you set Always takes its floor in; a floor on some rows is only told', () => {
    lootGame.value = 'poe1'
    const c = defaultCurrency()
    c.catMode = { uniqlinks: 'always' }
    const items = [item('Any unique, 6-link', 'uniqlinks', { floor: 4 }), item('Tabula Rasa', 'uniqlinks', { floor: 4 }), item('Any unique, 5-link', 'uniqlinks')]
    const rows = rowsOf(alwaysLists(c, items), 'uniqlinks')
    expect(rows.map(r => [r.key, r.step])).toEqual([['sec:uniqlinks', null]])
    expect(rows[0].why).toBe('You set this section Always · 3 items · 2 rows at least Big')
    // Not Always: the floor keeps its own row.
    expect(rowsOf(alwaysLists(defaultCurrency(), items), 'uniqlinks').map(r => r.key)).toEqual(['floor:uniqlinks'])
  })
})
