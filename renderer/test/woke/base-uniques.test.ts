// The price check's side list of the uniques a checked gear base can become
// (RelatedItems.vue): which items get it, and each game's real item data.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { ItemCategory, ItemRarity } from '@/parser'
import { uniqueBaseIndex } from '@/web/woke/shared/uniques-on-base'
import { checksBase } from '@/web/woke/price-insight/base-uniques'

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
