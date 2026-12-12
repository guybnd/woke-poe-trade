// One minimap shape per class (Guy 2026-11-28: "square map icons should be
// reserved for maps, cards need a different one"): a shape on the minimap
// tells the class at a glance.
import { describe, it, expect } from 'vitest'
import { ALL_CATEGORIES, CAT_LOOK, CLASS_ICON, LEAGUE_CURRENCY2, catColour, currencyLook, kindOf } from '@/web/woke/loot-filter/currency-weights'
import { SPECIAL_LOOK } from '@/web/woke/loot-filter/special-gear'
import { FLASK_LOOK } from '@/web/woke/loot-filter/flask-classes'
import { CARD_LOOK } from '@/web/woke/loot-filter/card-classes'
import { FRAGMENT_LOOK } from '@/web/woke/loot-filter/fragment-classes'
import { UNIQUE_LOOK } from '@/web/woke/loot-filter/unique-classes'
import { GEM_LOOK } from '@/web/woke/loot-filter/gem-classes'
import { MAP_LOOK } from '@/web/woke/loot-filter/map-classes'
import { JEWEL_LOOK } from '@/web/woke/loot-filter/jewel-classes'
import { LEAGUE_LOOK } from '@/web/woke/loot-filter/league-classes'
import { TOP_ACCENTS } from '@/web/woke/loot-filter/top-step'
import { stepActions } from '@/web/woke/loot-filter/weights'
import { SAFETY_LOOK } from '@/web/woke/loot-filter/safety'

// WCAG contrast of two colours.
const lin = (v: number) => { const x = v / 255; return x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4 }
const lumOf = (c: readonly number[]) => 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])
const ratio = (a: readonly number[], b: readonly number[]) => { const [x, y] = [lumOf(a), lumOf(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05) }

describe('minimap shapes', () => {
  it('gives each class one shape, and no two classes the same one', () => {
    const byKind = new Map<string, Set<string>>()
    for (const t of [CAT_LOOK, CARD_LOOK, FRAGMENT_LOOK, UNIQUE_LOOK, GEM_LOOK, MAP_LOOK, JEWEL_LOOK, LEAGUE_LOOK]) {
      for (const [cat, l] of Object.entries(t)) byKind.set(kindOf(cat), new Set([...(byKind.get(kindOf(cat)) ?? []), l.shape]))
    }
    for (const [cls, a] of Object.entries(TOP_ACCENTS)) byKind.set(cls, new Set([...(byKind.get(cls) ?? []), a.shape]))
    const gear = new Set([3, 4].flatMap(s => stepActions(s as 3 | 4).filter(a => a.key === 'MinimapIcon').map(a => a.args[2])))
    byKind.set('gear', gear)
    byKind.set('safety', new Set([SAFETY_LOOK.icon!.shape]))
    for (const [cls, shapes] of byKind) expect([cls, [...shapes]]).toEqual([cls, [...shapes].slice(0, 1)])
    const shapes = [...byKind.values()].map(s => [...s][0])
    expect(new Set(shapes).size).toBe(shapes.length)
    expect([...byKind.get('maps')!]).toEqual(['Square'])
  })

  // Guy 2026-12-12: PoE 2's new sections (Orbs, Runes, Soul cores...) had no
  // look and all fell back to Other's grey. Every section names its own.
  it('gives every section, in both games and every new one, a look of its own', () => {
    const own = { ...CAT_LOOK, ...CARD_LOOK, ...FRAGMENT_LOOK, ...UNIQUE_LOOK, ...GEM_LOOK, ...MAP_LOOK, ...JEWEL_LOOK, ...LEAGUE_LOOK, ...SPECIAL_LOOK, ...FLASK_LOOK }
    // Plain maps: the map card's white (mapCard), no section colour.
    const exempt = new Set(['mapnormal'])
    expect(ALL_CATEGORIES.filter(c => !own[c.id] && !exempt.has(c.id)).map(c => c.id)).toEqual([])
  })

  // Guy 2026-12-12: "why do sanctum relics not have a special color". On
  // Classic every league section looked the same (steel ground, grey icon).
  it('league sections keep their own colour on Classic: icon and a tinted ground', () => {
    const c = { steps: {}, cats: {}, chaseLook: undefined, mapLook: undefined } as unknown as Parameters<typeof currencyLook>[2]
    expect(catColour('relics2', c).color).toBe('Cyan')
    expect(catColour('relics2', c).shape).toBe(CLASS_ICON.league!.shape)
    expect(catColour('lgexped', c).color).toBe('Orange')
    const grounds = (cat: string) => [1, 2, 3, 4].map(s => currencyLook(s as 1, cat, c).background)
    expect(grounds('relics2')).not.toEqual(grounds('lgexped'))
    // Still dark enough for the item's rarity text on Small.
    expect(Math.max(...grounds('relics2')[0]!.slice(0, 3))).toBeLessThan(80)
    // Other classes keep their class icon colour.
    expect(catColour('essences2', c).color).toBe(CLASS_ICON.currency!.color)
  })

  // Guy 2026-12-12, on a Crimson Copper that looked like any orb: "league
  // currency should have special color".
  it('PoE 2 league currency (Forgemarks, Verisium, Breach...) has its own colour on Classic, not the orbs look', () => {
    const c = { steps: {}, cats: {}, chaseLook: undefined, mapLook: undefined } as unknown as Parameters<typeof currencyLook>[2]
    const look = (cat: string) => [1, 2, 3, 4].map(s => { const l = currencyLook(s as 1, cat, c); return [l.background, l.text, l.border] })
    for (const cat of LEAGUE_CURRENCY2) {
      expect([cat, kindOf(cat)]).toEqual([cat, 'currency'])
      expect([cat, catColour(cat, c).color]).not.toEqual([cat, CLASS_ICON.currency!.color])
      expect(look(cat)).not.toEqual(look('orbs2'))
      // Readable text (4.5:1) and a visible edge (3:1) on its ground at every step.
      look(cat).forEach(([bg, tx, bd], i) => {
        expect([cat, i + 1, ratio(tx!, bg!) >= 4.5]).toEqual([cat, i + 1, true])
        expect([cat, i + 1, ratio(bd!, bg!) >= 3]).toEqual([cat, i + 1, true])
      })
      // A dark colour of your own as Small's text: the ground stays darker than it.
      const own = currencyLook(1, cat, { ...c, cats: { [cat]: { text: [60, 0, 0, 255] } } } as typeof c)
      expect(lumOf(own.background!)).toBeLessThan(lumOf(own.text!))
    }
    // Core crafting currency keeps the currency ladder.
    for (const cat of ['orbs2', 'essences2', 'omens2', 'runes2', 'cores2']) expect(catColour(cat, c).color).toBe(CLASS_ICON.currency!.color)
  })
})
