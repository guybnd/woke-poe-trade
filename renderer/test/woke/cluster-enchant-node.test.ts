// A cluster jewel's enchant ("Added Small Passive Skills grant: 12% increased
// Lightning Damage") reaches the loot filter's EnchantmentPassiveNode as the
// game names the passive type ("Lightning Damage"), so the Alt+F card and
// Preview land on the money enchant row, not the band row.
import { beforeAll, describe, expect, it } from 'vitest'
import { fixture, fixtureFiles, loadGameData, parseItem } from '../helpers/game-data'
import { neverSink } from '../helpers/neversink'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { matchItem } from '@/web/woke/loot-filter/match'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { CURRENCY_TYPE, defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { applyCurrency } from '@/web/woke/loot-filter/currency-weights'
import { clusterNodeOf } from '@/web/woke/loot-filter/cluster-node-text'
import { CLUSTER_NODES } from '@/web/woke/loot-filter/cluster-nodes'
import { CLUSTER_TYPES, type ClusterSize } from '@/web/woke/cluster-type/types'
import { readClusterLines } from '@/web/woke/loot-filter/cluster-prices'

beforeAll(() => loadGameData())

// A real Large Cluster Jewel as the game copies it (Ctrl+C), Lightning enchant.
const LIGHTNING = `Item Class: Jewels
Rarity: Rare
Grim Spark
Large Cluster Jewel
--------
Requirements:
Level: 54
--------
Item Level: 84
--------
Adds 12 Passive Skills (enchant)
2 Added Passive Skills are Jewel Sockets (enchant)
Added Small Passive Skills grant: 12% increased Lightning Damage (enchant)
--------
{ Prefix Modifier "Blowback" (Tier: 1) }
1 Added Passive Skill is Blowback
{ Suffix Modifier "of Flames" (Tier: 1) }
Added Small Passive Skills also grant: +7(6-8) to Strength
--------
Place into an allocated Large Jewel Socket on the Passive Skill Tree. Added passives do not interact with jewel radiuses. Right click to remove from the Socket.
`

const AXE_SWORD = LIGHTNING.replace('Added Small Passive Skills grant: 12% increased Lightning Damage (enchant)',
  'Added Small Passive Skills grant: Axe Attacks deal 12% increased Damage with Hits and Ailments (enchant)\nAdded Small Passive Skills grant: Sword Attacks deal 12% increased Damage with Hits and Ailments (enchant)')

const facts = (text: string) => itemFacts(text, parseItem(text))
const on = () => { const c = defaultCurrency(); c.on = true; return c }

describe('cluster jewel enchant → EnchantmentPassiveNode', () => {
  it('names each passive type as the game does', () => {
    expect(facts(LIGHTNING).enchantPassiveNodes).toEqual(['Lightning Damage'])
    expect(facts(fixture('items/rare-cluster-large.txt')).enchantPassiveNodes).toEqual(['Fire Damage'])
    // Two lines, one type.
    expect(facts(AXE_SWORD).enchantPassiveNodes).toEqual(['Axe and Sword Damage'])
    // "Added Small Passive Skills have 25% increased Effect" raises the number: still the type.
    expect(clusterNodeOf('15% increased Lightning Damage', 'Large')).toBe('Lightning Damage')
    expect(clusterNodeOf('+19% to Fire Resistance', 'Small')).toBe('Fire Resistance')
    expect(clusterNodeOf('Not a cluster line')).toBeUndefined()
  })

  it('agrees with the passive tree export for every type (two sources)', () => {
    for (const size of Object.keys(CLUSTER_TYPES) as ClusterSize[]) {
      for (const t of CLUSTER_TYPES[size]) {
        for (const e of t.enchants) {
          expect(clusterNodeOf(e.replace('Added Small Passive Skills grant: ', ''), size), `${size} ${t.name}`).toBe(t.name.replace(/ \(Legacy\)$/, ''))
        }
      }
    }
    // Every type the game lists has a line, and size + name is unique.
    expect(CLUSTER_NODES.length).toBeGreaterThanOrEqual(55)
    expect(new Set(CLUSTER_NODES.map(n => `${n.size}|${n.node}`)).size).toBe(CLUSTER_NODES.length)
  })

  it('poe.ninja lines get the game\'s name, not the tree\'s "(Legacy)" one', () => {
    const got = readClusterLines([{ name: '3% increased effect of Non-Curse Auras from your Skills', baseType: 'Medium Cluster Jewel', variant: '4 passives', levelRequired: 84, chaosValue: 10, listingCount: 9 } as never])
    expect(got.map(g => g.node)).toEqual(['Aura Effect'])
  })

  it('a 12-passive ilvl 84 Lightning Large lands on the Lightning row, and the exported filter says the same', () => {
    const L = (passives: number, ilvl: number, node: string, chaos: number) => ({ size: 'Large' as const, passives, ilvl, node, chaos, listings: 20 })
    const lines = [L(12, 84, 'Lightning Damage', 171), L(12, 84, 'Wand Damage', 5), L(12, 84, 'Fire Damage', 6)]
    const doc = parseFilter(neverSink('2-SEMI-STRICT'))
    applyCurrency(doc, on(), () => null, null, null, null, lines)
    const hit = matchItem(doc, facts(LIGHTNING)).final?.block
    expect(hit?.type).toBe(CURRENCY_TYPE)
    expect(hit?.conditions.find(c => c.key === 'EnchantmentPassiveNode')?.values).toEqual(['Lightning Damage'])
    // Another type on the same band: the band row.
    const other = matchItem(doc, facts(LIGHTNING.replace('12% increased Lightning Damage (enchant)', 'Wand Attacks deal 12% increased Damage with Hits and Ailments (enchant)'))).final?.block
    expect(other?.comment).toMatch(/jewclus/)
    expect(other?.conditions.some(c => c.key === 'EnchantmentPassiveNode')).toBe(false)
    // The file the game reads names the type by the game's own name.
    const text = serializeFilter(doc)
    const names = new Set(CLUSTER_NODES.map(n => n.node))
    const used = [...text.matchAll(/^\s*EnchantmentPassiveNode == (.*)$/gm)].flatMap(m => [...m[1].matchAll(/"([^"]+)"/g)].map(x => x[1]))
    expect(used).toContain('Lightning Damage')
    for (const n of used) expect(names.has(n), n).toBe(true)
  })

  it('PoE 2 items (no cluster jewels) get no passive nodes, enchants and all', () => {
    for (const f of fixtureFiles('poe2', '.txt')) {
      expect(itemFacts(fixture(`poe2/${f}`), null).enchantPassiveNodes, f).toEqual([])
    }
  })
})
