// The PoE 1 Character tab's Resists and attributes.
import fs from 'fs'
import path from 'path'
import { beforeAll, expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { characterStatus, characterTreeNodes } from '@/web/woke/pob-builds/character'
import { useCharacterDefences } from '@/web/woke/pob-builds/char-defences-view'
import { buildClusters } from '@/web/woke/pob-builds/cluster-graph'
import { readNodes } from '@/web/woke/pob-builds/passive-tree'
import type { PobItem } from '@/web/woke/pob-builds/widget'
import { wornItem } from '../../../main/src/woke/personal/worn-items'
import { loadGameData } from '../helpers/game-data'
const file = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/tree/passive-tree.json'), 'utf8'))
const tips = (f: string) => JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/tips', f), 'utf8'))
vi.mock('@/web/woke/ui/tooltip/item-tip', () => ({ loadTipBases: async () => tips('bases.json'), loadTipGems: async () => tips('gems.json') }))
vi.mock('@/web/woke/personal', () => ({ personalSignedIn: ref(true) }))
vi.mock('@/web/background/IPC', () => ({ Host: {}, MainProcess: { onEvent: () => ({ off () {} }) } }))

const item = (over: Partial<PobItem>): PobItem => ({ rarity: 'RARE', name: 'Doom Spark', base: '', sockets: '', implicits: [], mods: [], ...over })
const read = (over: any) => {
  characterStatus.value = {
    error: null,
    pending: false,
    auto: false,
    nextAutoAt: 0,
    snapshot: {
      version: 3,
      account: '',
      readAt: 1,
      character: { name: 'A', league: '', class: 'Templar', level: 95 },
      gear: [],
      gems: [],
      tree: { nodes: [], clusterNodes: [], masteries: {}, jewels: [] },
      ...over
    }
  }
}
const view = async (details: any = null) => {
  const v = useCharacterDefences(ref(details), ref(95), ref(10), ref(undefined))
  characterTreeNodes(); void v.value
  await new Promise(resolve => setTimeout(resolve, 20))
  return v.value!
}
const holding = (base: string, slot = 'Weapon 1') => ({ className: 'Templar', skills: [], skillSets: [], trees: [], itemSets: [{ title: 'D', isActive: true, slots: [{ slot, item: item({ base }) }] }] })
beforeAll(async () => {
  await loadGameData()
  vi.stubGlobal('fetch', async () => ({ ok: true, json: async () => file }))
  read({})
})

it('points spent on a cluster jewel\'s passives count', async () => {
  const slot = (file.jewelSlots as number[]).findIndex(id => file.clusters.sockets[id]?.size === 2)
  const node = file.jewelSlots[slot]
  const jewel = item({
    base: 'Large Cluster Jewel',
    implicits: ['Adds 8 Passive Skills', '2 Added Passive Skills are Jewel Sockets', 'Added Small Passive Skills grant: 12% increased Fire Damage'],
    mods: ['1 Added Passive Skill is Prodigious Defence', '1 Added Passive Skill is Advance Guard', 'Added Small Passive Skills also grant: +5% to Chaos Resistance']
  })
  const grown = buildClusters(file.clusters, readNodes(file.nodes), id => id === node ? jewel : undefined, 0).nodes
  const small = grown.filter(n => n.kind === 'small')
  expect(small).toHaveLength(4)
  read({ readAt: 2, tree: { nodes: [node], clusterNodes: grown.map(n => n.id), masteries: {}, jewels: [{ x: slot, item: jewel }] } })
  expect((await view()).now.res.Chaos).toBe(-60 + 4 * 5)
})
it('a cluster whose enchant runs over two lines counts too', async () => {
  const slot = (file.jewelSlots as number[]).findIndex(id => file.clusters.sockets[id]?.size === 2)
  const node = file.jewelSlots[slot]
  const enchant = file.clusters.jewels['Large Cluster Jewel'].skills.affliction_axe_and_sword_damage.enchant as string[]
  expect(enchant).toHaveLength(2)
  // As the site sends it: one entry with a line break.
  const jewel = wornItem({ frameType: 2, name: 'Doom Spark', typeLine: 'Large Cluster Jewel', baseType: 'Large Cluster Jewel', enchantMods: ['Adds 8 Passive Skills', enchant.join('\n')], explicitMods: ['Added Small Passive Skills also grant: +5% to Chaos Resistance'] }) as PobItem
  const split = { ...jewel, implicits: jewel.implicits.flatMap(l => l.split('\n')) }
  const grown = buildClusters(file.clusters, readNodes(file.nodes), id => id === node ? split : undefined, 0).nodes
  expect(grown).toHaveLength(8)
  read({ readAt: 5, tree: { nodes: [node], clusterNodes: grown.map(n => n.id), masteries: {}, jewels: [{ x: slot, item: jewel }] } })
  expect((await view()).now.res.Chaos).toBe(-60 + 8 * 5)
})
it('a build with a staff doesn\'t keep your shield', async () => {
  read({
    readAt: 3,
    gear: [
      { slot: 'Weapon 1', item: item({ base: 'Imbued Wand' }) },
      { slot: 'Weapon 2', item: item({ base: 'Titanium Spirit Shield', mods: ['+40% to Fire Resistance'] }) }
    ]
  })
  const v = await view(holding('Maelström Staff'))
  expect(v.now.res.Fire).toBe(-20)
  expect(v.withBuild!.res.Fire).toBe(-60)
})
it('a build with only a shield doesn\'t keep your staff', async () => {
  read({ readAt: 6, gear: [{ slot: 'Weapon 1', item: item({ base: 'Maelström Staff', mods: ['+40% to Fire Resistance'] }) }] })
  expect((await view(holding('Titanium Spirit Shield', 'Weapon 2'))).withBuild!.res.Fire).toBe(-60)
  read({ readAt: 7, gear: [{ slot: 'Weapon 1', item: item({ base: 'Imbued Wand', mods: ['+40% to Fire Resistance'] }) }] })
  expect((await view(holding('Titanium Spirit Shield', 'Weapon 2'))).withBuild!.res.Fire).toBe(-20)
})
it('it keeps the shield beside a one-handed weapon, and a quiver beside a bow', async () => {
  const worn = (base: string) => read({ readAt: 4, gear: [{ slot: 'Weapon 2', item: item({ base, mods: ['+40% to Fire Resistance'] }) }] })
  worn('Titanium Spirit Shield')
  expect((await view(holding('Imbued Wand'))).withBuild!.res.Fire).toBe(-20)
  worn('Broadhead Arrow Quiver')
  expect((await view(holding('Spine Bow'))).withBuild!.res.Fire).toBe(-20)
})
