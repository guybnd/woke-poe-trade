// The price check's "Can be" line (BaseUniques.vue): which uniques a checked
// gear base can become, in order, from each game's real item data.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { ItemCategory, ItemRarity } from '@/parser'
import { uniqueBaseIndex } from '@/web/woke/shared/uniques-on-base'
import { baseUniqueChips, checksBase, SHOWN } from '@/web/woke/price-insight/base-uniques'

const DATA = path.join(__dirname, '../../public/data')
function index (file: string) {
  const lines = fs.readFileSync(path.join(DATA, file), 'utf8').trim().split('\n')
    .filter(l => l.includes('"unique":{"base"'))
    .map(l => JSON.parse(l) as { refName: string, namespace: string, unique?: { base: string } })
    .filter(u => u.namespace === 'UNIQUE')
  return uniqueBaseIndex(lines)
}

describe('base uniques, PoE 2', () => {
  const poe2 = index('poe2/en/items.ndjson')
  it('a Fierce Greathelm can be Blood Price, shown even with no price', () => {
    const names = poe2.byBase.get('Fierce Greathelm') ?? []
    expect(names).toContain('Blood Price')
    const chips = baseUniqueChips(names, () => null)
    expect(chips[0]).toEqual({ refName: 'Blood Price', name: 'Blood Price', chaos: null })
  })
})

describe('base uniques, PoE 1', () => {
  const poe1 = index('en/items.ndjson')
  const names = poe1.byBase.get('Leather Belt') ?? []
  const prices: Record<string, number> = { 'Headhunter': 7000, 'Immortal Flesh': 180, 'Replica Headhunter': 900, 'Gluttony': 15 }
  const chips = baseUniqueChips(names, n => prices[n] ?? null)
  it('priciest first, Heist replicas after the rest, unpriced by name', () => {
    expect(names.length).toBeGreaterThan(SHOWN)
    expect(chips.slice(0, SHOWN).map(c => c.refName)).toEqual(['Headhunter', 'Immortal Flesh'])
    expect(chips[2].refName).toBe('Gluttony')
    expect(chips.at(-1)!.refName).toBe('Replica Headhunter')
    const unpriced = chips.filter(c => c.chaos == null && !c.refName.startsWith('Replica ')).map(c => c.name)
    expect(unpriced).toEqual([...unpriced].sort((a, b) => a.localeCompare(b)))
  })
})

describe('base uniques, rolled and estimated', () => {
  it('a rolled unique (no one price) sorts after priced ones, before unpriced', () => {
    const poe1 = index('en/items.ndjson')
    const names = poe1.byBase.get('Prismatic Jewel') ?? []
    expect(names).toContain("Watcher's Eye")
    const chips = baseUniqueChips(names, n => n === "Watcher's Eye" ? { chaos: null, varies: true } : n === 'Sublime Vision' ? { chaos: 30, est: true } : null)
    expect(chips[0]).toMatchObject({ refName: 'Sublime Vision', chaos: 30, est: true })
    expect(chips[1]).toMatchObject({ refName: "Watcher's Eye", varies: true })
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
