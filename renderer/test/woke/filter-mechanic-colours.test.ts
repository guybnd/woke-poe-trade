// Every mechanic looks like PoE 1's mechanic currency, in both games (Guy's
// picks 2026-12-18): the mechanic's colour on the label's edge, its map icon
// and its beam. Classic palette, fresh profile.
import { describe, it, expect } from 'vitest'
import { CAT_LOOK, CLASS_ICON, CORE_CURRENCY, LEAGUE_CURRENCY2, catColour, currencyLook } from '@/web/woke/loot-filter/loot-looks'
import { categoryOf, kindOf } from '@/web/woke/loot-filter/loot-sections'
import { category2 } from '@/web/woke/loot-filter/own-lists2'
import { LEAGUE_CATEGORIES, LEAGUE_LOOK } from '@/web/woke/loot-filter/league-classes'
import { JEWEL_LOOK } from '@/web/woke/loot-filter/jewel-classes'

const c = { steps: {}, cats: {}, chaseLook: undefined, mapLook: undefined } as unknown as Parameters<typeof currencyLook>[2]
const look = (cat: string) => [1, 2, 3, 4].map(s => currencyLook(s as 1, cat, c))
const rgb = (v: readonly number[] | null | undefined) => v ? [v[0], v[1], v[2]] : v
const lin = (v: number) => { const x = v / 255; return x <= 0.03928 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4 }
const lumOf = (x: readonly number[]) => 0.2126 * lin(x[0]) + 0.7152 * lin(x[1]) + 0.0722 * lin(x[2])
const ratio = (a: readonly number[], b: readonly number[]) => { const [x, y] = [lumOf(a), lumOf(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05) }

describe('mechanic colours, like PoE 1', () => {
  it('real items land in the sections these rules colour (PoE 1 and PoE 2)', () => {
    expect(category2('Currency', 'Preserved Cranium')).toBe('abyss2')
    expect(category2('Currency', 'Diluted Liquid Ire')).toBe('emotions2')
    expect(categoryOf('Deafening Essence of Greed', 'currency->essence')).toBe('essences')
    expect(categoryOf('Fertile Catalyst', 'currency')).toBe('catalysts')
  })

  it('PoE 2 league currency takes the currency boxes, its colour on the edge, like PoE 1 mechanic currency', () => {
    const essence = look('essences')
    for (const cat of LEAGUE_CURRENCY2) {
      expect([cat, kindOf(cat)]).toEqual([cat, 'currency'])
      const l = look(cat)
      // The same boxes and text as a PoE 1 essence on every step.
      expect([cat, l.map(x => x.background), l.map(x => x.text)]).toEqual([cat, essence.map(x => x.background), essence.map(x => x.text)])
      // Its own colour on the edge: full on Small, a darker shade on the light boxes.
      const own = CAT_LOOK[cat].text
      expect([cat, rgb(l[0].border)]).toEqual([cat, own])
      expect([cat, l.slice(1).map(x => rgb(x.border))]).not.toEqual([cat, essence.slice(1).map(x => rgb(x.border))])
      // Map icon and beam in the mechanic's colour, the currency circle.
      expect([cat, catColour(cat, c).color]).toEqual([cat, CAT_LOOK[cat].color])
      expect([cat, l[2].icon?.color, l[2].icon?.shape, l[2].effect?.color]).toEqual([cat, CAT_LOOK[cat].color, 'Circle', CAT_LOOK[cat].color])
    }
  })

  it('PoE 1 mechanic currency shows its mechanic on the map icon and beam; core currency keeps the yellow circle', () => {
    for (const [cat, colour] of [['essences', 'Pink'], ['fossils', 'Brown'], ['catalysts', 'Cyan'], ['delirium', 'White'], ['expedition', 'Orange']] as const) {
      expect([cat, catColour(cat, c).color]).toEqual([cat, colour])
      const decent = currencyLook(3, cat, c)
      expect([cat, decent.icon?.color, decent.icon?.shape, decent.effect?.color]).toEqual([cat, colour, 'Circle', colour])
    }
    for (const cat of CORE_CURRENCY) expect([cat, catColour(cat, c).color]).toEqual([cat, CLASS_ICON.currency!.color])
    // Tink keeps its red icon and beam.
    expect(currencyLook(5, 'essences', c).icon?.color).toBe('Red')
  })

  it('league items in both games: the mechanic colour itself on the edge, gold text on Big', () => {
    expect(LEAGUE_CATEGORIES.some(x => x.id === 'relics2')).toBe(true)
    for (const { id } of LEAGUE_CATEGORIES) {
      const own = LEAGUE_LOOK[id].text
      const l = look(id)
      expect([id, l.map(x => rgb(x.border))]).toEqual([id, [own, own, own, own]])
      // Big: gold text on a deep tint, readable, with a visible edge.
      expect([id, rgb(l[3].text)]).toEqual([id, [255, 214, 90]])
      expect([id, ratio(l[3].text!, l[3].background!) >= 4.5]).toEqual([id, true])
      expect([id, ratio(l[3].border!, l[3].background!) >= 3]).toEqual([id, true])
      // Big's box is not Decent's.
      expect([id, l[3].background]).not.toEqual([id, l[2].background])
    }
  })

  it('Abyss is one green in both games; Liquid emotions are orchid purple', () => {
    expect(CAT_LOOK.abyss2.text).toEqual(JEWEL_LOOK.jewabyss.text)
    expect(CAT_LOOK.abyss2.color).toBe('Green')
    expect(CAT_LOOK.emotions2).toEqual({ text: [215, 120, 255], color: 'Purple', shape: 'Circle' })
  })
})
