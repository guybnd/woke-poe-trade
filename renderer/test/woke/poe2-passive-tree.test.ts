// PoE 2's passive tree (data/poe2/passive-tree.json), loaded only in PoE 2 (WOKEPOET-801).
import { describe, it, expect, afterEach } from 'vitest'
import * as Data from '@/assets/data'
import { loadPoe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import { poe2Passives, treeLookup } from '@/web/woke/search/lookups/tree'
import type { LookupContext } from '@/web/woke/search/lookups/types'
import { buildTree, kindOf, plain, readNode } from '../../scripts/build-poe2-tree.mjs'

describe('PoE 2 passive tree', () => {
  afterEach(() => { Data.useGameData('poe1') })

  it('is not loaded in PoE 1', async () => {
    Data.useGameData('poe1')
    await expect(loadPoe2PassiveTree()).rejects.toThrow(/only loaded in PoE 2/)
  })

  it('loads in PoE 2 with every class, start and ascendancy', async () => {
    Data.useGameData('poe2')
    const tree = await loadPoe2PassiveTree()
    expect(tree.version).toMatch(/^\d+\.\d+/)
    expect(tree.nodeCount).toBeGreaterThan(4000)
    expect(await loadPoe2PassiveTree()).toBe(tree)

    for (const name of ['Warrior', 'Sorceress', 'Huntress', 'Mercenary', 'Monk', 'Druid', 'Witch', 'Ranger']) {
      expect(tree.classStart(name)?.kind, name).toBe('start')
    }
    // Shared starts.
    expect(tree.class('warrior')?.start).toBe(tree.class('Marauder')?.start)

    // Every ascendancy start is an ascstart node of that ascendancy.
    for (const c of tree.classes) {
      for (const a of c.ascendancies) {
        const start = a.start ?? tree.ascendancy(a.variantOf!)?.asc.start
        expect(tree.node(start!), a.id).toMatchObject({ kind: 'ascstart', asc: a.variantOf ?? a.id })
      }
    }
    const chayula = tree.ascendancy('Acolyte of Chayula')
    expect(chayula?.cls.name).toBe('Monk')
    expect(chayula?.asc.id).toBe('Monk3')
    const nodes = tree.ascendancyNodes('Monk3')
    expect(nodes[0].kind).toBe('ascstart')
    expect(nodes.length).toBeGreaterThan(10)
    expect(nodes.every(n => n.asc === 'Monk3')).toBe(true)
  })

  it('links both ways, never a class start into an ascendancy, and text has no markup', async () => {
    Data.useGameData('poe2')
    const tree = await loadPoe2PassiveTree()
    const start = tree.classStart('Monk')!
    expect(tree.neighbours(start.id).length).toBeGreaterThan(1)
    for (const id of tree.neighbours(start.id)) {
      expect(tree.neighbours(id)).toContain(start.id)
      expect(tree.node(id)?.asc).toBeUndefined()
    }
    expect(tree.file.links.some(([a, b]) => a === b)).toBe(false)
    const texts = [
      ...tree.file.nodes.flatMap(n => [n.name, ...n.stats, ...(n.flavour ?? [])]),
      ...Object.values(tree.file.overrides).flatMap(o => [o.name, ...o.stats])
    ]
    for (const s of texts) expect(s).not.toMatch(/[[\]<>{}]/)
    expect(tree.node(1739)?.skill).toBe('Hollow Form')
    // Delirium's anoint-only notables aren't sockets.
    expect(tree.file.nodes.filter(n => n.sinister).every(n => n.kind === 'jewel')).toBe(true)
    expect(tree.file.nodes.some(n => n.anointOnly && n.kind === 'notable' && n.recipe?.length === 3)).toBe(true)
    expect(tree.file.nodes.filter(n => n.kind === 'keystone').length).toBeGreaterThan(20)
    // GGG's socket order keeps ids of sockets no longer on the tree: the order is what counts.
    const sockets = tree.jewelSlots.map(id => tree.node(id)).filter(n => n != null)
    expect(sockets.length).toBeGreaterThan(15)
    expect(sockets.every(n => n.kind === 'jewel')).toBe(true)
  })

  it('reads an Abyssal Lich node as its override', async () => {
    Data.useGameData('poe2')
    const tree = await loadPoe2PassiveTree()
    const abyssal = tree.ascendancy('Abyssal Lich')!.asc
    expect(abyssal.variantOf).toBe('Witch3')
    const [id, overrideId] = Object.entries(abyssal.overrides!)[0]
    const lich = tree.nodeIn(Number(id), 'Witch', 'Witch3')!
    const swapped = tree.nodeIn(Number(id), 'Witch', 'Witch3b')!
    expect(lich).toBe(tree.node(Number(id)))
    expect(swapped.name).toBe(tree.file.overrides[overrideId].name)
    expect(swapped.id).toBe(lich.id)
    expect(swapped.kind).toBe(lich.kind)
    // Steward of Kulemak grants its own skill.
    const steward = Object.entries(abyssal.overrides!).find(([, o]) => tree.file.overrides[o].name === 'Steward of Kulemak')!
    expect(tree.nodeIn(Number(steward[0]), 'Witch', 'Witch3b')?.skill).toBe('Abyssal Apparition')
    expect(tree.ascendancyNodes('Witch3b').map(n => n.id)).toEqual(tree.ascendancyNodes('Witch3').map(n => n.id))
  })
})

describe('class overrides', () => {
  afterEach(() => { Data.useGameData('poe1') })
  it('reads nodes Witch shares with Sorceress as hers', async () => {
    Data.useGameData('poe2')
    const tree = await loadPoe2PassiveTree()
    expect(tree.class('Witch')?.start).toBe(tree.class('Sorceress')?.start)
    expect(tree.nodeIn(51184, 'Sorceress')?.name).toBe('Raw Power')
    const witch = tree.nodeIn(51184, 'Witch')!
    expect(witch.name).toBe('Raw Destruction')
    // The node keeps its own frame, whatever GGG flags the override.
    expect(witch.kind).toBe(tree.node(51184)!.kind)
    expect(tree.nodeIn(22691, 'Witch')!.kind).toBe(tree.node(22691)!.kind)
    expect(Object.keys(tree.class('Huntress')?.overrides ?? {}).length).toBeGreaterThan(10)
    // Ascendancies by name too.
    const [id] = Object.entries(tree.ascendancy('Abyssal Lich')!.asc.overrides!)[0]
    expect(tree.nodeIn(Number(id), 'Witch', 'Abyssal Lich')).toEqual(tree.nodeIn(Number(id), 'Witch', 'Witch3b'))
    // Pathfinder's Path of the Warrior opens main tree nodes one way only.
    for (const pathId of [57253, 12795]) {
      for (const n of tree.neighbours(pathId)) expect(tree.node(n)?.asc).toBeDefined()
    }
    expect(Object.keys(tree.class('Druid')?.overrides ?? {}).every(id => tree.node(Number(id)))).toBe(true)
  })
})

describe('build-poe2-tree', () => {
  const node = (skill: number, extra: object = {}) => ({ skill, name: 'X', icon: 'i.png', stats: [], group: 1, orbit: 0, orbitIndex: 0, x: 1.234, y: -5.678, out: [], in: [], ...extra })

  it('drops keyword links from text', () => {
    expect(plain('[Minion|Minions] deal 10% increased Damage')).toBe('Minions deal 10% increased Damage')
    expect(plain('15% increased chance to [Shock]')).toBe('15% increased chance to Shock')
    expect(plain('Grants Skill: <underline>{Hollow Form}')).toBe('Grants Skill: Hollow Form')
  })

  it('reads node kinds and extras', () => {
    expect(kindOf({ classStartIndex: [0, 6] })).toBe('start')
    expect(kindOf({ isAscendancyStart: true, isNotable: true })).toBe('ascstart')
    expect(kindOf({ isKeystone: true })).toBe('keystone')
    expect(kindOf({ isJewelSocket: true, isBlighted: true })).toBe('jewel')
    expect(kindOf({})).toBe('small')
    expect(readNode(node(5, { grantedStrength: 3, isGenericAttribute: true, unlockConstraint: { nodes: [9], ascendancy: 'Druid1' } })))
      .toEqual({ id: 5, kind: 'small', name: 'X', stats: [], icon: 'i.png', x: 1.2, y: -5.7, group: 1, orbit: 0, orbitIndex: 0, anyAttribute: true, attributes: [3, 0, 0], unlock: { nodes: [9], asc: 'Druid1' } })
  })

  it('builds classes, links and variants, and refuses broken data', () => {
    const data = {
      classes: [
        { name: 'Witch', base_str: 7, base_dex: 7, base_int: 15, ascendancies: [{ id: 'Witch3', name: 'Lich', overridePairs: [] }, { id: 'Witch3b', name: 'Abyssal Lich', overridePairs: { 3: 100 } }] },
        { name: 'Shadow', base_str: 7, base_dex: 11, base_int: 11, ascendancies: [] }
      ],
      groups: { 1: { x: 0, y: 0 } },
      nodes: {
        root: { out: ['1'] },
        1: node(1, { classStartIndex: [0, 1] }),
        2: node(2, { isAscendancyStart: true, ascendancyId: 'Witch3' }),
        3: node(3, { ascendancyId: 'Witch3' }),
        4: node(4, { isAscendancyStart: true, ascendancyId: 'Shadow1' })
      },
      edges: [{ from: 'root', to: 1 }, { from: 2, to: 3, orbit: 2, orbitX: 10.04, orbitY: 20 }],
      skillOverrides: { 100: { name: '[Curse|Cursed] Explode', stats: ['[Chaos] stuff'], icon: 'o.png', isNotable: true } },
      jewelSlots: [],
      min_x: 0, min_y: 0, max_x: 1, max_y: 1
    }
    const tree = buildTree(data, { source: 's', version: '0.5.5' })
    expect(tree.classes[0]).toMatchObject({ start: 1, ascendancies: [{ id: 'Witch3', start: 2 }, { id: 'Witch3b', variantOf: 'Witch3', overrides: { 3: 100 } }] })
    // Shadow's ascendancy has nodes but no entry yet.
    expect(tree.classes[1]).toMatchObject({ start: 1, ascendancies: [{ id: 'Shadow1', name: null, start: 4 }] })
    expect(tree.links).toEqual([[2, 3, 10, 20]])
    expect((tree.overrides as Record<string, unknown>)['100']).toEqual({ name: 'Cursed Explode', stats: ['Chaos stuff'], icon: 'o.png', notable: true })
    expect(() => buildTree({ ...data, edges: [{ from: 1, to: 99 }] }, { source: 's', version: 'v' })).toThrow(/missing node/)
    expect(() => buildTree({ ...data, nodes: { ...data.nodes, 1: node(1) } }, { source: 's', version: 'v' })).toThrow(/No start node/)
  })
})

describe('PoE 2 passives in Ctrl+Space', () => {
  afterEach(() => { Data.useGameData('poe1') })
  const ctx = { price: (name: string) => name === 'Liquid Paranoia' ? 2 : null } as unknown as LookupContext

  async function lookup () {
    Data.useGameData('poe2')
    const tree = await loadPoe2PassiveTree()
    const passives = poe2Passives({ nodes: tree.file.nodes, classes: tree.classes, overrides: tree.file.overrides })
    return { passives, find: treeLookup(passives) }
  }

  it('shows a keystone with what it does and a poe2db link', async () => {
    const { find } = await lookup()
    const [card] = find("zealot's oath", ctx)
    expect(card.name).toBe("Zealot's Oath")
    expect(card.sub).toBe('Keystone')
    expect(card.sections[0].text).toEqual(['Excess Life Recovery from Regeneration is applied to Energy Shield', 'Energy Shield does not Recharge'])
    const link = card.actions?.find(a => a.label === 'poe2db')
    expect(link && 'url' in link ? link.url : null).toMatch(/^https:\/\/poe2db\.tw\/us\/Zealots_Oath$/)
  })

  it('anoints a notable with its three Distilled Emotions, priced', async () => {
    const { find } = await lookup()
    const [card] = find('fast acting toxins', ctx)
    expect(card.sub).toBe('Notable')
    const anoint = card.sections.find(s => s.label === 'Anoint')!
    expect(anoint.rows!.map(r => r.label)).toEqual(['Liquid Paranoia', 'Diluted Liquid Greed', 'Concentrated Liquid Isolation', 'Total'])
    expect(anoint.rows![0].chaos).toBe(2)
  })

  it('names the ascendancy, the skill it grants, and Abyssal Lich and choice notables', async () => {
    const { passives, find } = await lookup()
    const [hollow] = find('hollow form technique', ctx)
    expect(hollow.sub).toBe('Martial Artist notable')
    expect(hollow.sections[0].text).toContain('Grants Skill: Hollow Form')
    expect(passives.some(p => p.owner === 'Abyssal Lich' && p.name === 'Rupture the Flesh')).toBe(true)
    expect(passives.some(p => p.owner === 'Acolyte of Chayula' && p.name === 'Choice of Power')).toBe(true)
    // Two notables share a name: both listed, with their own card ids.
    const puppet = find('puppet master chance', ctx).filter(c => c.name === 'Puppet Master chance')
    expect(puppet.length).toBe(2)
    expect(new Set(puppet.map(c => c.id)).size).toBe(2)
    // Huntress's Eagle Eye is the tree's own: one card.
    expect(find('eagle eye', ctx).filter(c => c.name === 'Eagle Eye').length).toBe(1)
    expect(find("kaom's blessing", ctx)[0].sub).toBe('Anoint-only notable')
    // Witch's own version of a Sorceress notable.
    expect(find('raw destruction', ctx)[0].sub).toBe('Witch notable')
    // Ascendancies with no name yet stay out.
    expect(passives.every(p => p.kind !== 'Ascendancy notable' || p.owner)).toBe(true)
    // Finds by what it does.
    expect(find('tailwind', ctx).some(c => c.name === 'Gathering Winds' && c.sub.startsWith('Deadeye notable'))).toBe(true)
  })
})
