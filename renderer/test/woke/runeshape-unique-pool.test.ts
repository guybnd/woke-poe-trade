// Expedition Solver (PoE 2): a slot reward ("Unique Belt") is priced at the
// dearest unique of that kind that can drop from it, against the shipped
// poe2wiki unique list and PoE 2's own base categories.
import { describe, it, expect } from 'vitest'
import fs from 'fs'
import path from 'path'
import { isUniquePool, uniquePoolPrice } from '@/web/woke/runeshape/unique-pool'
import type { Poe2UniqueFile } from '@/assets/data/poe2/wiki'

const data = path.join(__dirname, '../../public/data/poe2')
const uniques = (JSON.parse(fs.readFileSync(path.join(data, 'uniques.json'), 'utf8')) as Poe2UniqueFile).uniques
const categories = new Map<string, string>()
for (const line of fs.readFileSync(path.join(data, 'en/items.ndjson'), 'utf8').split('\n')) {
  if (!line.includes('"craftable"')) continue
  const r = JSON.parse(line) as { name: string, namespace: string, craftable?: { category: string } }
  if (r.namespace === 'ITEM' && r.craftable) categories.set(r.name, r.craftable.category)
}
const categoryOf = (base: string) => categories.get(base)

describe('uniquePoolPrice', () => {
  it('prices Unique Belt at Mageblood when it is the dearest belt', () => {
    const prices: Record<string, number> = { Mageblood: 90000, Headhunter: 30000, "Cat O' Nine Tails": 40 }
    const r = uniquePoolPrice('Unique Belt', uniques, categoryOf, name => prices[name] ?? null)
    expect(r?.top.name).toBe('Mageblood')
    expect(r?.top.chaos).toBe(90000)
    expect(r?.priced).toBe(3)
  })

  it('leaves out boss drops and uniques that never drop', () => {
    // Darkness Enthroned drops from the Vessel of Kulemak only, Molten Tenet never drops.
    const prices: Record<string, number> = { 'Darkness Enthroned': 500000, 'Molten Tenet': 400000, "Zerphi's Genesis": 300000, Headhunter: 30000 }
    const r = uniquePoolPrice('Unique Belt', uniques, categoryOf, name => prices[name] ?? null)
    expect(r?.top.name).toBe('Headhunter')
    expect(r?.priced).toBe(1)
  })

  it('keeps to the reward\'s own kind', () => {
    const r = uniquePoolPrice('Unique Ring', uniques, categoryOf, name => name === 'Mageblood' ? 90000 : name === 'Original Sin' ? 100 : null)
    expect(r?.top.name).toBe('Original Sin')
  })

  it('covers both sword kinds under Unique Sword', () => {
    const swords = Object.entries(uniques).filter(([, u]) => !u.restricted && !u.noDrop && !u.removed && /Sword$/.test(categoryOf(u.base) ?? ''))
    const kinds = new Set(swords.map(([, u]) => categoryOf(u.base)))
    expect(kinds).toEqual(new Set(['One Hand Sword', 'Two Hand Sword']))
    const r = uniquePoolPrice('Unique Sword', uniques, categoryOf, () => 5)
    expect(r?.priced).toBe(swords.length)
  })

  it('every slot reward in the Combinations table has a pool with droppable uniques', () => {
    const table = JSON.parse(fs.readFileSync(path.join(__dirname, '../../public/data/runeshape-combinations.json'), 'utf8')) as { combinations: Array<[string, number, number, string[]]> }
    const slots = [...new Set(table.combinations.map(c => c[0]).filter(n => /^Unique /.test(n)))]
    expect(slots.length).toBeGreaterThan(20)
    for (const name of slots) {
      expect(isUniquePool(name), name).toBe(true)
      expect(uniquePoolPrice(name, uniques, categoryOf, () => 1)?.priced ?? 0, name).toBeGreaterThan(0)
    }
  })

  it('has no price for the tier rewards or with nothing priced', () => {
    expect(uniquePoolPrice('Rare Unique Item', uniques, categoryOf, () => 1)).toBeNull()
    expect(uniquePoolPrice('Very Rare Unique item', uniques, categoryOf, () => 1)).toBeNull()
    expect(uniquePoolPrice('Unique Belt', uniques, categoryOf, () => null)).toBeNull()
  })
})
