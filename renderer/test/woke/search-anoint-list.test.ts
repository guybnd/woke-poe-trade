// Amulet anoints across notables with their oil cost (lookups/anoint-list.ts):
// PoE 1 oils on the real tree and recipes, priced from a recorded poe.ninja
// snapshot; PoE 2 Distilled Emotions on its real tree.
import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { passiveList, poe2Passives, withOils } from '@/web/woke/search/lookups/tree'
import { anointRecipes, byCost, poe1AnointLookup, recipeCost } from '@/web/woke/search/lookups/anoint-list'
import { instillLookup, readAnoints } from '@/web/woke/search/poe2/instill'
import { notableOils } from '@/web/price-check/filters/pseudo/anointments'
import type { LookupCard, LookupContext, LookupTableRow } from '@/web/woke/search/lookups/types'

const DATA = join(__dirname, '../../public/data')
const FIXTURES = join(__dirname, '../../../testing/fixtures')

// PoE 1: the tree, the game's recipes, and poe.ninja's oil prices as recorded
// (Covens league snapshot).
const tree = JSON.parse(readFileSync(join(DATA, 'tree/passive-tree.json'), 'utf8'))
const stats = new Map<string, unknown>(readFileSync(join(DATA, 'en/stats.ndjson'), 'utf8')
  .split('\n').filter(Boolean).map(l => { const s = JSON.parse(l); return [s.ref, s] }))
const passives = withOils(
  passiveList((tree.nodes as Array<[number, number, number, string, string, string[]]>).map(n => ({ kind: n[3], name: n[4], stats: n[5] })), tree.clusters.named),
  n => notableOils(n, ref => stats.get(ref))
)
const snapshot = JSON.parse(readFileSync(join(FIXTURES, 'drops/poe1-prices.json'), 'utf8')) as { divine: number, items: Array<[string, string, string, number]> }
const OIL_PRICES = new Map(snapshot.items.filter(i => i[0] === 'Oil').map(i => [i[1], i[3]]))
const ctxWith = (price: (n: string) => number | null, divine = snapshot.divine): LookupContext => ({ price, items: [], tools: new Set(), divine, now: 0, league: null })
const poe1Ctx = ctxWith(n => OIL_PRICES.get(n) ?? null)
const look = poe1AnointLookup(passives)

const tableOf = (card: LookupCard) => card.sections.find(s => s.table)!.table!
const oilCell = (row: LookupTableRow) => row.cells[1] as { items: Array<{ name: string, label: string }> }
const nameOf = (row: LookupTableRow) => (row.cells[0] as { text: string }).text

describe('PoE 1 amulet anoints', () => {
  it('reads every anointable notable once, with its three oils', () => {
    const recipes = anointRecipes(passives)
    expect(recipes.length).toBeGreaterThan(300)
    expect(recipes.find(r => r.name === 'Acuity')?.oils).toEqual(['Clear Oil', 'Violet Oil', 'Black Oil'])
    expect(recipes.every(r => r.oils.length === 3 && r.oils.every(o => o.endsWith(' Oil')))).toBe(true)
  })
  it('adds the three oils up at poe.ninja prices, and gives no total when one is unpriced', () => {
    // Clear 0.0473 + Violet 0.474 + Black 5.57.
    expect(recipeCost(['Clear Oil', 'Violet Oil', 'Black Oil'], poe1Ctx.price)).toBeCloseTo(6.0913, 4)
    // Sione's Ambition: Prismatic 1700 + Azure 0.245 + Black 5.57.
    expect(recipeCost(['Prismatic Oil', 'Azure Oil', 'Black Oil'], poe1Ctx.price)).toBeCloseTo(1705.815, 3)
    expect(recipeCost(['Clear Oil', 'Violet Oil', 'Black Oil'], n => n === 'Black Oil' ? null : 1)).toBeNull()
  })
  it('sorts cheapest first, unpriced last', () => {
    const r = (name: string) => ({ name, stats: [], oils: [] })
    const list = [{ r: r('B'), cost: null }, { r: r('C'), cost: 5 }, { r: r('A'), cost: 0.5 }, { r: r('D'), cost: 5 }]
    expect(list.sort(byCost).map(x => x.r.name)).toEqual(['A', 'C', 'D', 'B'])
  })
  it('"anoint life" lists the notables that do it, cheapest first, each oil its item, the total at the end', () => {
    const [card] = look('anoint maximum life', poe1Ctx)
    expect(card.group).toBe('Amulet anoints')
    expect(card.name).toBe('Anoints: maximum life')
    const t = tableOf(card)
    expect(t.head).toEqual(['Notable', 'Oils', 'Cost'])
    expect(t.rows.length).toBeGreaterThan(3)
    const costs = t.rows.map(r => r.chaos ?? Infinity)
    expect(costs).toEqual([...costs].sort((a, b) => a - b))
    for (const row of t.rows) {
      const oils = oilCell(row).items
      expect(oils).toHaveLength(3)
      // Each oil hovers its item (its own price); the total is their sum.
      expect(row.chaos).toBeCloseTo(oils.reduce((a, o) => a + OIL_PRICES.get(o.name)!, 0), 6)
      expect(oils.every(o => `${o.label} Oil` === o.name)).toBe(true)
    }
    // More than a card holds: the rest are counted, not dropped silently.
    expect(t.rows).toHaveLength(20)
    expect(card.sections.find(s => s.text)!.text![0]).toMatch(/^And \d+ more: add a word to narrow\.$/)
    // By name too, with the recipe's total.
    const [one] = look('anoint constitution', poe1Ctx)
    const row = tableOf(one).rows.find(r => nameOf(r) === 'Constitution')!
    expect(row.chaos).toBeCloseTo(recipeCost(oilCell(row).items.map(o => o.name), poe1Ctx.price)!, 6)
  })
  it('"anoint" alone: the cheapest anoints and every oil by price', () => {
    const [card] = look('anoint', poe1Ctx)
    expect(card.name).toBe('Anoints: cheapest amulet anoints')
    const cheapest = tableOf(card).rows
    expect(cheapest).toHaveLength(20)
    // Three Clear Oils' worth at the least.
    expect(cheapest[0].chaos).toBeGreaterThanOrEqual(3 * 0.0473 - 1e-9)
    const oils = card.sections.find(s => s.label === 'Oils')!.rows!
    // Tainted and Reflective Oil anoint no amulet notable.
    expect(oils).toHaveLength(14)
    expect(oils[0]).toMatchObject({ label: 'Clear Oil', item: { name: 'Clear Oil' } })
    expect(oils.at(-1)!.label).toBe('Prismatic Oil')
  })
  it('says so when poe.ninja has no oil prices, and lists by name', () => {
    const [card] = look('anoint', ctxWith(() => null))
    expect(card.sections[0].text).toContain('poe.ninja has no oil prices for this league yet.')
    const names = tableOf(card).rows.map(nameOf)
    expect(names).toEqual([...names].sort((a, b) => a.localeCompare(b)))
    // ...and says A to Z, with Name the active sort, not Cheapest / Cost.
    expect(card.sections.find(s => s.table)!.label).toBe('A to Z')
    expect(card.sections.find(s => s.sort)!.sort!.options.map(o => [o.label, !!o.active])).toEqual([['Cost', false], ['Name', true]])
    const [life] = look('anoint maximum life', ctxWith(() => null))
    expect(life.sub).toMatch(/· by name$/)
  })
  it('lists Worship the Blightheart, the keystone three Prismatic Oils anoint', () => {
    const blight = anointRecipes(passives).find(r => r.name === 'Worship the Blightheart')!
    expect(blight.oils).toEqual(['Prismatic Oil', 'Prismatic Oil', 'Prismatic Oil'])
    const [card] = look('anoint worship the blightheart', poe1Ctx)
    const row = tableOf(card).rows.find(r => nameOf(r) === 'Worship the Blightheart')!
    expect(row.chaos).toBe(3 * 1700)
  })
  it('orders each recipe lowest tier first, Prismatic Oil after Golden', () => {
    expect(anointRecipes(passives).find(r => r.name === "Sione's Ambition")!.oils).toEqual(['Azure Oil', 'Black Oil', 'Prismatic Oil'])
  })
  it("an oil's name lists the anoints that take it, cheapest first", () => {
    for (const q of ['anoint golden oil', 'anoint golden']) {
      const [card] = look(q, poe1Ctx)
      expect(card.name).toBe('Anoints: golden')
      expect(card.sub).toMatch(/with Golden Oil · cheapest first$/)
      expect(card.sections[0].rows!.map(r => [r.label, r.chaos, r.item?.name])).toEqual([['Golden Oil', 137, 'Golden Oil']])
      const rows = tableOf(card).rows
      expect(rows.length).toBeGreaterThan(5)
      expect(rows.every(r => oilCell(r).items.some(o => o.name === 'Golden Oil'))).toBe(true)
      const costs = rows.map(r => r.chaos ?? Infinity)
      expect(costs).toEqual([...costs].sort((a, b) => a - b))
    }
    // "anoint oil" alone names no oil: the overview.
    expect(look('anoint oil', poe1Ctx)[0].name).toBe('Anoints: cheapest amulet anoints')
  })
  it('a "by" still being typed is no part of the search', () => {
    expect(look('anoint maximum life by', poe1Ctx).map(c => c.name)).toEqual(['Anoints: maximum life'])
    expect(look('anoint maximum life by na', poe1Ctx).map(c => c.name)).toEqual(['Anoints: maximum life'])
    expect(look('anoint by', poe1Ctx)[0].name).toBe('Anoints: cheapest amulet anoints')
  })
  it('Sort: Cost · Name switches the order by query, Cost first', () => {
    const [card] = look('anoint maximum life', poe1Ctx)
    expect(card.sections.at(-1)!.sort!.options).toEqual([
      { label: 'Cost', search: 'anoint maximum life', active: true },
      { label: 'Name', search: 'anoint maximum life by name' }
    ])
    const [named] = look('anoint maximum life by name', poe1Ctx)
    expect(named.name).toBe('Anoints: maximum life')
    expect(named.sub).toMatch(/· by name$/)
    const names = tableOf(named).rows.map(nameOf)
    expect(names).toEqual([...names].sort((a, b) => a.localeCompare(b)))
    expect(names[0]).toBe('Barbarism')
    expect(named.sections.at(-1)!.sort!.options.map(o => [o.label, !!o.active])).toEqual([['Cost', false], ['Name', true]])
    expect(look('anoint maximum life by cost', poe1Ctx)[0].sections.at(-1)!.sort!.options[0].active).toBe(true)
    // The overview too.
    const [all] = look('anoint by name', poe1Ctx)
    expect(all.name).toBe('Anoints: cheapest amulet anoints')
    expect(all.sections.find(s => s.table)!.label).toBe('A to Z')
  })
  it('leaves rings, towers and plain words to other lookups', () => {
    expect(look('anoint ring arc tower', poe1Ctx)).toEqual([])
    expect(look('maximum life', poe1Ctx)).toEqual([])
    expect(look('anoint zzzzqq', poe1Ctx)).toEqual([])
    expect(poe1AnointLookup(null)('anoint life', poe1Ctx)).toEqual([])
  })
})

// PoE 2: the same list on its own tree, with Distilled Emotions. poe.ninja
// prices them on its Delirium page; these are sample prices by grade.
const tree2 = JSON.parse(readFileSync(join(DATA, 'poe2/passive-tree.json'), 'utf8'))
const anoints2 = readAnoints(poe2Passives(tree2))
const EMOTION = (n: string) => n.startsWith('Diluted') ? 0.5 : n.startsWith('Liquid') ? 2 : n.startsWith('Concentrated') ? 12 : 40
const poe2Ctx = ctxWith(n => /Liquid/.test(n) ? EMOTION(n) : null, 300)
const look2 = instillLookup(anoints2)

describe('PoE 2 instilling cost', () => {
  it("an emotion's name lists the anoints that take it", () => {
    for (const q of ['anoint isolation', 'anoint concentrated isolation', 'instill liquid isolation']) {
      const [card] = look2(q, poe2Ctx)
      expect(card.sections[0].rows!.map(r => [r.label, r.chaos, r.item?.name])).toEqual([['Concentrated Liquid Isolation', 12, 'Concentrated Liquid Isolation']])
      expect(card.sub).toMatch(/with Concentrated Liquid Isolation · cheapest first$/)
      const rows = tableOf(card).rows
      expect(rows.length).toBeGreaterThan(5)
      expect(rows.every(r => oilCell(r).items.some(o => o.name === 'Concentrated Liquid Isolation'))).toBe(true)
    }
  })
  it('adds up three emotions, the breakdown per emotion with its item', () => {
    const [card] = look2('anoint maximum life', poe2Ctx)
    expect(card.group).toBe('Instilling')
    const t = tableOf(card)
    expect(t.head).toEqual(['Notable', 'Distilled Emotions', 'Cost'])
    const costs = t.rows.map(r => r.chaos ?? Infinity)
    expect(costs).toEqual([...costs].sort((a, b) => a - b))
    for (const row of t.rows) {
      const parts = oilCell(row).items
      expect(parts).toHaveLength(3)
      expect(parts.every(p => /Liquid \w+$/.test(p.name))).toBe(true)
      expect(row.chaos).toBe(parts.reduce((a, p) => a + EMOTION(p.name), 0))
    }
    // By name too.
    const named = tableOf(look2('anoint maximum life by name', poe2Ctx)[0]).rows.map(nameOf)
    expect(named).toEqual([...named].sort((a, b) => a.localeCompare(b)))
    // "Concentrated Liquid Isolation" shows as "Isolation (Concentrated)".
    expect(t.rows.flatMap(r => oilCell(r).items).every(p => !p.label.includes('Liquid'))).toBe(true)
  })
  it("Kaom's Blessing costs its three emotions", () => {
    const k = anoints2.find(a => a.name === "Kaom's Blessing")!
    expect(recipeCost(k.emotions, poe2Ctx.price)).toBe(k.emotions.map(EMOTION).reduce((a, b) => a + b, 0))
  })
})
