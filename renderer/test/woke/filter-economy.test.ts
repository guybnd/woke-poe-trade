// Loot filter: what poe.ninja says a base is worth, the safety net that shows
// valuable hidden items, and the syntax check run before every save.
import { describe, it, expect } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { ECONOMY_GROUPS, priceLookup } from '@/web/woke/loot-filter/economy'
import type { PriceLookup } from '@/web/woke/loot-filter/economy'
import { applyEdits } from '@/web/woke/loot-filter/edits'
import { safetyBases } from '../helpers/safety-bases'
import { auditBases, safetyBlocks, SAFETY_RULE_TYPE } from '@/web/woke/loot-filter/safety'
import { insertBuildBlocks } from '@/web/woke/loot-filter/build-rules'
import { matchItem } from '@/web/woke/loot-filter/match'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import type { PriceItem } from '@/web/woke/market/types'

const block = (vis: string, type: string, tier: string, bases: string[], extra = '') => [
  `${vis} # %H1 $type->${type} $tier->${tier}`,
  '\tClass == "Divination Cards"',
  `\tBaseType == ${bases.map(b => `"${b}"`).join(' ')}`,
  extra ? `\t${extra}` : null,
  '\tSetFontSize 40',
  ''
].filter(x => x != null).join('\n')

const FILTER = [
  '# NeverSink test filter',
  block('Show', 'divination', 't1', ['The Apothecary', 'House of Mirrors']),
  block('Show', 'divination', 't2', ['The Fiend', 'Brother\'s Gift', 'Unrequited Love']),
  block('Show', 'divination', 't3', ['The Wolf', 'Lucky Connections', 'The Saint\'s Treasure']),
  block('Show', 'divination', 'tnew', ['New Card']),
  block('Show', 'divination', 't4', ['Rain of Chaos', 'The Gambler', 'Her Mask', 'Lantador\'s Lost Love']),
  block('Hide', 'divination', 't5', ['The Carrion Crow', 'Rain Tempter', 'Hidden Gem']),
  ''
].join('\n')

function card (name: string, chaos: number, gaps = 0): PriceItem {
  return { type: 'DivinationCard', name, variant: '', chaos, gaps }
}

const PRICES: PriceItem[] = [
  card('The Apothecary', 30000), card('House of Mirrors', 60000),
  card('The Fiend', 900), card('Unrequited Love', 600),
  card('Brother\'s Gift', 30), // fell from t2 to t3 money
  card('The Wolf', 40), card('Lucky Connections', 25), card('The Saint\'s Treasure', 50),
  card('Rain of Chaos', 1), card('The Gambler', 2), card('Her Mask', 1.5), card('Lantador\'s Lost Love', 2.5),
  card('The Carrion Crow', 0.1), card('Rain Tempter', 0.2),
  card('Hidden Gem', 2000, 0), // hidden, but worth a lot
  card('New Card', 5000)
]

const noUniques = () => []
const lookup = () => priceLookup(PRICES, noUniques)

describe('price groups', () => {
  // NeverSink lists resonators in its fossil tiers ("Fossils and Resonators").
  it('values resonators in the fossil tiers', () => {
    const doc = parseFilter([
      'Show # $type->currency->fossil $tier->t1',
      '\tClass == "Delve Stackable Socketable Currency"',
      '\tBaseType == "Fractured Fossil"',
      '',
      'Hide # $type->currency->fossil $tier->exhide',
      '\tClass == "Delve Stackable Socketable Currency"',
      '\tBaseType == "Prime Chaotic Resonator"',
      ''
    ].join('\n'))
    const prices = priceLookup([
      { type: 'Fossil', name: 'Fractured Fossil', variant: '', chaos: 200 },
      { type: 'Resonator', name: 'Prime Chaotic Resonator', variant: '', chaos: 150 }
    ], noUniques)
    expect(auditBases(doc, prices, 50).map(v => v.base).sort()).toEqual(['Fractured Fossil', 'Prime Chaotic Resonator'])
  })
})

describe('price by name on any page', () => {
  it("'*' finds a name whatever poe.ninja page it is on", () => {
    const prices = priceLookup([{ type: 'Wombgift', name: 'Ritual Thread', variant: '', chaos: 0.4 }], noUniques)
    expect(prices({ type: 'fragments', label: '', ninja: ['Fragment'] }, 'Ritual Thread')).toBeNull()
    expect(prices({ type: 'any', label: '', ninja: ['*'] }, 'Ritual Thread')?.chaos).toBe(0.4)
  })
})

describe('a unique base\'s price', () => {
  it('is its best unique\'s', () => {
    const uniques: PriceItem[] = [
      { type: 'UniqueArmour', name: 'Junk Robe', variant: '', chaos: 1 },
      { type: 'UniqueArmour', name: 'Great Robe', variant: '', chaos: 400 },
      { type: 'UniqueArmour', name: 'Great Robe', variant: '6L', chaos: 9000 }
    ]
    const on = (base: string) => base === 'Silk Robe' ? ['Junk Robe', 'Great Robe'] : []
    const group = ECONOMY_GROUPS.find(g => g.unique)!
    expect(priceLookup(uniques, on)(group, 'Silk Robe')?.chaos).toBe(400)
  })

  it('leaves replicas out of a base price: they have their own blocks', () => {
    const uniques: PriceItem[] = [
      { type: 'UniqueAccessory', name: 'Junk Belt', variant: '', chaos: 2 },
      { type: 'UniqueAccessory', name: 'Replica Junk Belt', variant: '', chaos: 3000 }
    ]
    const on = (base: string) => base === 'Leather Belt' ? ['Junk Belt', 'Replica Junk Belt'] : []
    const group = ECONOMY_GROUPS.find(g => g.unique)!
    expect(priceLookup(uniques, on)(group, 'Leather Belt')?.chaos).toBe(2)
    expect(priceLookup(uniques, b => b === 'Onyx Amulet' ? ['Replica Junk Belt'] : [])(group, 'Onyx Amulet')).toBeNull()
  })
})

describe('safety net', () => {
  it('shows valuable items the filter hides, and only those', () => {
    const doc = parseFilter(FILTER)
    const look: PriceLookup = lookup()
    const bases = safetyBases(doc, look, 20)
    expect(bases.plain).toEqual(['Hidden Gem'])
    insertBuildBlocks(doc, safetyBlocks(bases))
    const gem = matchItem(doc, { name: 'Hidden Gem', baseType: 'Hidden Gem', itemClass: 'Divination Cards', influences: [] } as any)
    expect(gem.final?.block.type).toBe(SAFETY_RULE_TYPE)
    expect(gem.visibility).toBe('Show')
    const crow = matchItem(doc, { name: 'The Carrion Crow', baseType: 'The Carrion Crow', itemClass: 'Divination Cards', influences: [] } as any)
    expect(crow.visibility).toBe('Hide')
  })

  it('judges a single drop in a map, not a stack or acts-only rule', () => {
    // Strict filters show stacks of a card they hide one at a time.
    const doc = parseFilter([
      block('Show', 'divination->stacked', 't1', ['Hidden Gem'], 'StackSize >= 3'),
      block('Show', 'divination->leveling', 't1', ['Hidden Gem'], 'AreaLevel <= 67'),
      FILTER
    ].join('\n'))
    expect(auditBases(doc, lookup(), 10).find(v => v.base === 'Hidden Gem')?.state).toBe('hidden')
    expect(safetyBases(doc, lookup(), 20).plain).toEqual(['Hidden Gem'])
  })

  it('lists hidden valuable items in the health audit', () => {
    const audit = auditBases(parseFilter(FILTER), lookup(), 10)
    expect(audit.find(v => v.base === 'Hidden Gem')?.state).toBe('hidden')
    expect(audit.find(v => v.base === 'The Fiend')?.state).toBe('ok')
  })
})

describe('syntax check', () => {
  it('passes an edited filter and names a broken rule', () => {
    const doc = parseFilter(FILTER)
    applyEdits(doc, [{ id: 1, kind: 'style', type: 'divination', tier: 't1', patch: { fontSize: 45, sound: { id: '6', volume: 300 } } }])
    expect(validateFilter(doc)).toEqual([])
    applyEdits(doc, [{ id: 2, kind: 'style', type: 'divination', tier: 't2', patch: { fontSize: 99, icon: { size: 1, color: 'Teal', shape: 'Star' } } }])
    const problems = validateFilter(doc).map(p => p.message)
    expect(problems).toEqual(expect.arrayContaining([expect.stringMatching(/font size 99/), expect.stringMatching(/minimap colour "Teal"/)]))
  })

  it('accepts the safety net rules it writes', () => {
    const doc = parseFilter(FILTER)
    insertBuildBlocks(doc, safetyBlocks({ plain: ['Hidden Gem'], unique: ['Silk Robe'] }))
    expect(validateFilter(doc)).toEqual([])
  })
})
