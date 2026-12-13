// The price check's side list of the uniques a checked gear base can become
// (RelatedItems.vue): which items get it, and each game's real item data.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { ItemCategory, ItemRarity } from '@/parser'
import { uniqueBaseIndex } from '@/web/woke/shared/uniques-on-base'
import { baseUniquesCap, checksBase, foldRows, sortByPrice } from '@/web/woke/price-insight/base-uniques'

const DATA = path.join(__dirname, '../../public/data')
function index (file: string) {
  const lines = fs.readFileSync(path.join(DATA, file), 'utf8').trim().split('\n')
    .filter(l => l.includes('"unique":{"base"'))
    .map(l => JSON.parse(l) as { refName: string, namespace: string, unique?: { base: string } })
    .filter(u => u.namespace === 'UNIQUE')
  return uniqueBaseIndex(lines)
}

describe('base uniques in the real item data', () => {
  it('PoE 2: a Fierce Greathelm can be Blood Price', () => {
    expect(index('poe2/en/items.ndjson').byBase.get('Fierce Greathelm')).toContain('Blood Price')
  })
  it('PoE 1: a Heavy Belt can be Mageblood', () => {
    expect(index('en/items.ndjson').byBase.get('Heavy Belt')).toContain('Mageblood')
  })
})

describe('checksBase', () => {
  type Checked = Parameters<typeof checksBase>[0]
  const base = { info: { namespace: 'ITEM' } } as unknown as Checked
  it('normal, magic and rare gear; not uniques, maps or other kinds', () => {
    expect(checksBase({ ...base, rarity: ItemRarity.Normal, category: ItemCategory.Helmet })).toBe(true)
    expect(checksBase({ ...base, rarity: ItemRarity.Magic, category: ItemCategory.Belt })).toBe(true)
    expect(checksBase({ ...base, rarity: ItemRarity.Rare, category: ItemCategory.Belt })).toBe(true)
    expect(checksBase({ ...base, rarity: ItemRarity.Unique, category: ItemCategory.Belt })).toBe(false)
    expect(checksBase({ ...base, rarity: ItemRarity.Normal, category: ItemCategory.Map })).toBe(false)
    expect(checksBase({ info: { namespace: 'GEM' }, rarity: ItemRarity.Normal } as unknown as Checked)).toBe(false)
  })
})

// A magic or rare jewel lists its 5 priciest base uniques, the rest behind
// "N more" (RelatedItems.vue shownRows); gear keeps the whole list.
describe('jewel base uniques fold', () => {
  type Checked = Parameters<typeof baseUniquesCap>[0]
  // The side list's rows as RelatedItems builds them: replicas left out, a
  // price or none. Every third one unpriced, the rest priced by position.
  function rows (file: string, base: string) {
    const names = (index(file).byBase.get(base) ?? []).filter(n => !n.startsWith('Replica '))
    return names.map((name, i) => ({ name, chaos: i % 3 === 2 ? undefined : (i * 7) % 50 + 1 }))
  }
  const fold = (file: string, base: string, item: Checked) => {
    const sorted = sortByPrice(rows(file, base), r => r.chaos)
    return { sorted, ...foldRows(sorted, baseUniquesCap(item)) }
  }

  it('PoE 1: a rare Cobalt Jewel shows 5 of its uniques, priciest first, the rest folded', () => {
    // 28 in the index; the side list leaves out its 2 replicas.
    expect(index('en/items.ndjson').byBase.get('Cobalt Jewel')).toHaveLength(28)
    const { sorted, shown, more } = fold('en/items.ndjson', 'Cobalt Jewel', { rarity: ItemRarity.Rare, category: ItemCategory.Jewel })
    expect(sorted).toHaveLength(26)
    expect(shown).toHaveLength(5)
    expect(more).toBe(21)
    const top = Math.max(...sorted.map(r => r.chaos ?? -1))
    expect(shown[0].chaos).toBe(top)
    expect(shown.every(r => r.chaos != null)).toBe(true)
    // Unpriced after every priced one.
    const firstNone = sorted.findIndex(r => r.chaos == null)
    expect(sorted.slice(firstNone).every(r => r.chaos == null)).toBe(true)
  })
  it('PoE 1: magic jewels, abyss and cluster jewels fold too; a normal jewel does not', () => {
    expect(baseUniquesCap({ rarity: ItemRarity.Magic, category: ItemCategory.Jewel })).toBe(5)
    expect(baseUniquesCap({ rarity: ItemRarity.Rare, category: ItemCategory.AbyssJewel })).toBe(5)
    expect(baseUniquesCap({ rarity: ItemRarity.Magic, category: ItemCategory.ClusterJewel })).toBe(5)
    expect(baseUniquesCap({ rarity: ItemRarity.Normal, category: ItemCategory.Jewel })).toBeUndefined()
  })
  it('PoE 2: a rare Sapphire (2 uniques) shows them all', () => {
    const { sorted, shown, more } = fold('poe2/en/items.ndjson', 'Sapphire', { rarity: ItemRarity.Rare, category: ItemCategory.Jewel })
    expect(sorted.map(r => r.name).sort()).toEqual(['Grand Spectrum', 'Voices'])
    expect(shown).toHaveLength(2)
    expect(more).toBe(0)
  })
  it('a gear base keeps its whole list (PoE 1 Heavy Belt, PoE 2 Fierce Greathelm)', () => {
    for (const [file, base, category] of [['en/items.ndjson', 'Heavy Belt', ItemCategory.Belt], ['poe2/en/items.ndjson', 'Fierce Greathelm', ItemCategory.Helmet]] as const) {
      const { sorted, shown, more } = fold(file, base, { rarity: ItemRarity.Rare, category })
      expect(shown).toHaveLength(sorted.length)
      expect(more).toBe(0)
    }
    const belt = rows('en/items.ndjson', 'Heavy Belt')
    expect(belt.length).toBeGreaterThan(6)
  })
  it('one row over the cap shows it rather than "1 more"', () => {
    expect(foldRows([1, 2, 3, 4, 5, 6], 5)).toEqual({ shown: [1, 2, 3, 4, 5, 6], more: 0 })
    expect(foldRows([1, 2, 3, 4, 5, 6, 7], 5)).toEqual({ shown: [1, 2, 3, 4, 5], more: 2 })
  })
})
