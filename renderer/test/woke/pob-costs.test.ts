// Stage costs on small real-shaped builds.
import { beforeAll, describe, expect, it } from 'vitest'
import { stageCosts } from '@/web/woke/pob-builds/build-costs'
import type { PobDetails, PobItem } from '@/web/woke/pob-builds/widget'
import { loadGameData } from '../helpers/game-data'

beforeAll(loadGameData)

const unique = (name: string, base: string) => ({ rarity: 'UNIQUE', name, base, sockets: '', implicits: [], mods: [] }) as PobItem
const rare = (base: string, mods: string[] = []) => ({ rarity: 'RARE', name: 'New Item', base, sockets: '', implicits: [], mods }) as PobItem

describe('stageCosts', () => {
  const d = {
    itemSets: [
      { title: 'Heading', isActive: false, slots: [], divider: true },
      { title: 'Start', isActive: false, slots: [{ slot: 'Helmet', item: rare('Hubris Circlet') }] },
      {
        title: 'End',
        isActive: true,
        slots: [
          { slot: 'Belt', item: unique("Kaom's Binding", 'Heavy Belt') },
          { slot: 'Boots', item: unique('Seven-League Step', 'Rawhide Boots') },
          { slot: 'Gloves', item: rare('Sorcerer Gloves') },
          { slot: 'Weapon 1 Swap', item: unique('Seven-League Step', 'Rawhide Boots') }
        ]
      }
    ]
  } as unknown as PobDetails

  it('adds priced uniques, counts rares, and leaves headings and swap out', () => {
    const costs = stageCosts(d, item => item.name === 'Seven-League Step' ? { chaos: 1000 } : null)
    expect(costs.map(c => c.title)).toEqual(['Start', 'End'])
    expect(costs[0]).toMatchObject({ chaos: 0, uniques: [] })
    expect(costs[0].rares).toHaveLength(1)
    expect(costs[1].chaos).toBe(1000)
    expect(costs[1].uniques.map(r => r.item.name)).toEqual(['Seven-League Step'])
    expect(costs[1].unpriced.map(r => r.item.name)).toEqual(["Kaom's Binding"])
    expect(costs[1].rares).toHaveLength(1)
    expect(costs[1].atLeast).toBe(true)
  })

  it('starts a range at its lowest, and adds jewels from the same-named tree', () => {
    const withTree = {
      itemSets: [{ title: 'End', isActive: true, slots: [{ slot: 'Belt', item: unique('Mageblood', 'Heavy Belt') }] }],
      trees: [{ title: 'End', isActive: true, url: '', nodes: [1, 2, 3], jewels: [unique('Watcher\'s Eye', 'Prismatic Jewel'), rare('Cobalt Jewel')] }]
    } as unknown as PobDetails
    const [cost] = stageCosts(withTree, item => item.name === 'Mageblood' ? { chaos: 13000, high: 90000 } : { chaos: 500 })
    expect(cost.chaos).toBe(13500)
    expect(cost.atLeast).toBe(true)
    expect(cost.uniques.map(r => r.slot)).toEqual(['Belt', 'Tree'])
    expect(cost.rares).toEqual([])
  })
})
