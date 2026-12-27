// The passive trees of both games: what's drawn where, what changes between two trees,
// cluster jewels' own small trees, jewels' rings and what a tree adds up to. For made
// builds, read by crates/builds/tests/all/tree.rs.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { loadPoe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import { placeAscendancies } from '@/web/woke/pob-builds/asc-layout'
import { buildClusters } from '@/web/woke/pob-builds/cluster-graph'
import type { ClusterData } from '@/web/woke/pob-builds/cluster-graph'
import { fitBox, nodeAs, nodeAt, readNodes, treeDiff } from '@/web/woke/pob-builds/passive-tree'
import type { TreeArt, TreeNode } from '@/web/woke/pob-builds/passive-tree'
import { changedBy, jewelStats, nodesInRadius, socketedJewels, timelessAsk } from '@/web/woke/pob-builds/tree-jewels'
import { filterTotals, groupTotals, matchingNodes, treeTotals } from '@/web/woke/pob-builds/tree-totals'
import { ascendancyIn, ascendancyScale, nodeRadius, placedNodes, withAttributes } from '@/web/woke/pob-builds/poe2/tree-view'
import { toTreeNodes } from '@/web/woke/pob-builds/poe2/tree-nodes'
import { oldTreeNote } from '@/web/woke/pob-builds/poe2/old-tree'
import { heldIds, weaponSetAdded, weaponSetsIn, weaponSetText } from '@/web/woke/pob-builds/poe2/weapon-sets'
import { parseBuild } from '../../../../main/src/woke/pob-parse'
import { random, readJson } from '../loot/setup'
import type { Random } from '../loot/setup'

const save = (name: string, what: unknown) => fs.writeFileSync(path.join(__dirname, name), gzipSync(JSON.stringify(what)))
const QUERIES = ['li', 'fire', 'x', '  Critical Strike ', 'minion', '+10', 'to maximum life']
const flat = (n: TreeNode) => [n.id, n.x, n.y, n.kind, n.name, n.stats, n.out, n.icon, n.group, n.radius, n.angle, n.asc ?? null, n.placed ?? false]
const totalsOf = (nodes: Map<number, TreeNode>, ids: number[], of: (id: number) => TreeNode | undefined, r: Random) => {
  const all = treeTotals(nodes, ids, of)
  const q = r.pick(QUERIES)
  return { all: groupTotals(all).map(g => [g.name, g.rows.map(t => [t.amount, t.text, t.search, t.ids])]), q, left: groupTotals(filterTotals(all, q)).map(g => g.rows.length), lit: matchingNodes([...nodes.keys()].map(id => of(id)!), q) }
}
// A walk over the tree from a start, so it's points somebody could take.
const walk = (nodes: Map<number, TreeNode>, near: Map<number, number[]>, from: number, n: number, r: Random) => {
  const got = new Set([from])
  const edge = [...near.get(from) ?? []]
  while (got.size < n && edge.length) {
    const [id] = edge.splice(r.int(Math.max(0, edge.length - 6), edge.length - 1), 1)
    if (got.has(id)) continue
    got.add(id)
    edge.push(...(near.get(id) ?? []).filter(x => !got.has(x) && nodes.get(x)?.kind !== 'start'))
  }
  return [...got]
}
const links = (nodes: Map<number, TreeNode>) => {
  const near = new Map<number, number[]>()
  const add = (a: number, b: number) => near.set(a, [...near.get(a) ?? [], b])
  for (const n of nodes.values()) for (const o of n.out) if (nodes.has(o)) { add(n.id, o); add(o, n.id) }
  return near
}

describe('a passive tree', () => {
  it('poe1', () => {
    const file = readJson('public/data/tree/passive-tree.json') as TreeArt & { nodes: any[], clusters: ClusterData, masteryEffects: Record<string, string[]>, jewelSlots: number[] }
    const base = readNodes(file.nodes)
    const near = links(base)
    const r = random(7)
    const c = file.clusters
    const cluster = (size: 'Small' | 'Medium' | 'Large', i: number) => {
      const t = c.jewels[`${size} Cluster Jewel`]
      const skill = r.pick(Object.entries(t.skills))
      const named = r.some(Object.keys(c.named).filter(n => c.sortOrder[n] != null), 0.012).slice(0, r.int(0, 4))
      const sockets = r.int(0, size === 'Small' ? 1 : 3)
      const kind = r.int(0, 9)
      const lines = kind === 0 ? [`Adds ${r.pick(c.keystones)}`]
        : kind === 1 ? ['Adds 4 Passive Skills', `Adds ${r.int(1, 3)} Small Passive Skill${r.chance(0.5) ? 's' : ''} which grant${r.chance(0.5) ? 's' : ''} nothing`, ...named.map(n => `1 Added Passive Skill is ${n}`)]
          : kind === 2 ? ['Adds 3 Jewel Socket Passive Skills', 'Adds 3 Small Passive Skills which grant nothing']
            : [`Adds ${r.int(1, 13)} Passive Skills`, ...(sockets ? [sockets === 1 ? '1 Added Passive Skill is a Jewel Socket' : `${sockets} Added Passive Skills are Jewel Sockets`] : []), ...(r.chance(0.95) ? skill[1].enchant : []), ...named.map(n => `1 Added Passive Skill is ${n}`), ...(r.chance(0.4) ? ['Added Small Passive Skills also grant: +7 to Strength', 'Added Small Passive Skills have 25% increased Effect'] : [])]
      const own = kind > 5 ? `Cluster Jewel Skill: ${r.chance(0.8) ? skill[0] : r.pick(['affliction_curse_effect', 'affliction_curse_effect_small', 'nobody'])}\nCluster Jewel Node Count: ${r.int(1, 13)}\n` : ''
      const magic = r.chance(0.2)
      return `<Item id="${i}">\nRarity: ${magic ? 'MAGIC' : 'RARE'}\n${magic ? `Notable ${size} Cluster Jewel of Fire` : `Doom Spark\n${size} Cluster Jewel`}\n${own}Implicits: ${r.int(0, Math.min(2, lines.length))}\n${lines.join('\n')}\n</Item>`
    }
    const other = (i: number) => {
      const pick = r.int(0, 5)
      const radius = r.pick(['Small', 'Medium', 'Large', 'Very Large', 'Massive', 'Variable'])
      const body = pick === 0 ? `UNIQUE\nElegant Hubris\nTimeless Jewel\nRadius: ${radius}\nImplicits: 0\nCommissioned 12040 coins to commemorate Cadiro\nPassives in radius are Conquered by the Eternal Empire`
        : pick === 1 ? `UNIQUE\nLethal Pride\nTimeless Jewel\nRadius: Large\nImplicits: 0\nCommanded leadership over 12345 warriors under Kaom`
          : pick === 2 ? `UNIQUE\nMight of the Meek\nCrimson Jewel\nRadius: ${radius}\nImplicits: 0\n50% increased Effect of non-Keystone Passive Skills in Radius`
            : pick === 3 ? `UNIQUE\nImpossible Escape\nViridian Jewel\nRadius: Small\nImplicits: 0\nPassives in Radius of Pain Attunement can be Allocated`
              : `RARE\nGrim Bliss\nCobalt Jewel\nImplicits: ${r.int(0, 1)}\n${r.int(5, 7)}% increased maximum Life\n+${r.int(5, 12)}% to all Elemental Resistances`
      return `<Item id="${i}">\nRarity: ${body}\n</Item>`
    }
    const starts = [...base.values()].filter(n => n.kind === 'start').map(n => n.id)
    const outer = Object.entries(c.sockets)
    const sockets = [...base.values()].filter(n => n.kind === 'jewel').map(n => n.id)
    const cases = Array.from({ length: 60 }, () => {
      let at = 0
      const items: string[] = []
      const start = r.pick(starts)
      const spec = (title: string, before: number[]) => {
        const put: string[] = []
        for (const [id, s] of outer) {
          if (!r.chance(0.35)) continue
          items.push(cluster((['Small', 'Medium', 'Large'] as const)[r.chance(0.85) ? s.size : r.int(0, 2)], ++at))
          put.push(`<Socket nodeId="${id}" itemId="${at}"/>`)
        }
        for (const id of r.some(sockets.filter(s => !put.some(p => p.includes(`"${s}"`))), 0.2)) { items.push(other(++at)); put.push(`<Socket nodeId="${id}" itemId="${at}"/>`) }
        const taken = new Set([...before.filter(() => r.chance(0.9)), ...walk(base, near, start, r.int(5, 130), r), ...put.filter(() => r.chance(0.6)).map(p => Number(/\d+/.exec(p)![0])), ...(r.chance(0.3) ? [0x10000 + r.int(0, 400), 70000] : [])])
        if (r.chance(0.7)) { const a = r.pick([...base.values()].filter(n => n.kind === 'ascstart')); for (const id of walk(base, near, a.id, 8, r)) taken.add(id) }
        const picked = [...taken].filter(id => base.get(id)?.kind === 'mastery').map(id => `{${id},${r.pick(Object.keys(file.masteryEffects))}}`)
        return { ids: [...taken], xml: `<Spec title="${title}" nodes="${[...taken].join(',')}" masteryEffects="${picked.join(',')}"><URL>x</URL><Sockets>${put.join('')}</Sockets></Spec>` }
      }
      const a = spec('a', [])
      const b = spec('b', a.ids)
      const xml = `<PathOfBuilding><Build level="90" className="Witch"/><Items>${items.join('\n')}</Items><Tree activeSpec="1">${a.xml}${b.xml}</Tree></PathOfBuilding>`
      const [from, to] = parseBuild(xml).trees
      expect(to.nodes!.length).toBeGreaterThan(4)
      const by = new Map((to.sockets ?? []).map(s => [s.node, s.item]))
      const grown = buildClusters(c, base, id => by.get(id), file.groups.length)
      const placed = placeAscendancies(base, new Set(to.nodes), file, file.groups.length + grown.groups.length)
      const all = new Map(base)
      for (const n of [...grown.nodes, ...placed.nodes]) all.set(n.id, n)
      const jewels = socketedJewels(to.sockets).filter(j => to.nodes!.includes(j.node))
      const d = treeDiff(all, from.nodes!, to.nodes!)
      const of = (id: number) => {
        const n = all.get(id)
        const j = jewels.find(j => j.node === id)
        if (n && j) return { ...n, stats: jewelStats(j.item) }
        const e = to.masteries?.[id]
        return n && n.kind === 'mastery' && e != null ? { ...n, stats: file.masteryEffects[e] ?? [] } : n
      }
      const view = { zoom: r.pick([0.05, 0.1, 0.3]), ox: r.int(200, 700), oy: r.int(200, 500) }
      const near2 = Array.from({ length: 12 }, () => { const n = all.get(r.pick(to.nodes!)); return [Math.round((n?.x ?? 0) * view.zoom + view.ox + r.int(-14, 14)), Math.round((n?.y ?? 0) * view.zoom + view.oy + r.int(-14, 14))] })
      return {
        xml,
        grown: [grown.nodes.map(flat), grown.groups],
        placed: [placed.nodes.map(flat), placed.groups, placed.bubbles.map(b => [b.x, b.y, b.r])],
        inTree: placeAscendancies(base, new Set(to.nodes), file, 0, true).bubbles.length,
        diff: [d.added, d.removed, d.addedAscendancy, d.addedNames.map(n => n.id), d.removedNames.map(n => n.id)],
        first: treeDiff(all, [], to.nodes!).added,
        jewels: jewels.map(j => [j.node, j.radius, j.changes, nodesInRadius(all, j).map(n => n.id)]),
        ask: timelessAsk(all, jewels).ask,
        changed: [...all.values()].filter(n => n.id % 7 === 0).map(n => changedBy(all, jewels, n)?.node ?? 0).filter(Boolean),
        totals: totalsOf(all, to.nodes!, of, r),
        fit: Object.values(fitBox([...to.nodes!, ...from.nodes!].map(id => all.get(id)).filter((n): n is TreeNode => n != null))!),
        view, at: near2.map(([x, y]) => [x, y, nodeAt(all.values(), x, y, view, 14)?.id ?? 0])
      }
    })
    save('tree-poe1.json.gz', { cases, slots: file.jewelSlots })
    expect(cases.length).toBe(60)
  })
  it('poe2', async () => {
    Data.useGameData('poe2')
    const tree = await loadPoe2PassiveTree()
    const base = toTreeNodes(tree)
    const near = links(base)
    const r = random(8)
    const cases = Array.from({ length: 60 }, () => {
      const cls = r.pick(tree.classes)
      const asc = r.chance(0.8) ? r.pick(cls.ascendancies) : null
      const spec = (title: string, before: number[]) => {
        const main = [...before.filter(id => r.chance(0.9) && !base.get(id)?.asc), ...walk(base, near, cls.start, r.int(5, 120), r)]
        const ids = [...new Set([...main, ...(asc ? walk(base, near, asc.start ?? tree.ascendancy(asc.variantOf!)!.asc.start!, r.int(1, 9), r) : []), ...(r.chance(0.3) ? [99999, 88888].slice(r.int(0, 1)) : [])])]
        const set = (n: number) => `<WeaponSet${n} nodes="${ids.filter(id => r.chance(0.08) && base.get(id)?.kind === 'small').join(',')}"/>`
        const some = () => ids.filter(() => r.chance(0.3)).join(',')
        return { ids, xml: `<Spec treeVersion="${r.pick(['0_3', '0_10', '1_0', '1_9', '0.5', 'x'])}" ${asc && r.chance(0.7) ? `ascendancyInternalId="${asc.id}"` : r.chance(0.3) ? 'ascendancyInternalId="Nobody9"' : ''} title="${title}" nodes="${ids.join(',')}"><URL>x</URL>${r.chance(0.5) ? set(1) + set(2) : ''}<Overrides><AttributeOverride strNodes="${some()}" dexNodes="${some()}" intNodes="${some()}"/></Overrides></Spec>` }
      }
      const a = spec('a', [])
      const b = spec('b', a.ids)
      const xml = `<PathOfBuilding2><Build level="90" className="${cls.name}"/><Tree activeSpec="1">${a.xml}${b.xml}</Tree></PathOfBuilding2>`
      const [from, to] = parseBuild(xml).trees
      const mine = ascendancyIn(tree, to)
      const nodes = placedNodes(tree, mine, cls.name)
      const d = treeDiff(nodes, from.nodes!, to.nodes!)
      const owner = { className: cls.name, ascendancy: mine }
      const d2 = treeDiff(base, from.nodes!, to.nodes!, owner)
      const sets = weaponSetsIn(to.nodes!, to.weaponSets)
      const held = sets[0] ?? null
      const of = withAttributes(id => nodes.get(id), to.attributes)
      const view = { zoom: r.pick([0.02, 0.05, 0.2]), ox: r.int(200, 700), oy: r.int(200, 500) }
      const shown = [...nodes.values()].filter(n => nodeRadius(n) > 0)
      return {
        xml, cls: cls.name, asc: mine, scale: ascendancyScale(tree, mine), old: [oldTreeNote(from, tree.file), oldTreeNote(to, tree.file)],
        placed: [...nodes.values()].filter(n => n.placed || n.reads).map(n => [n.id, n.x, n.y, n.name, n.stats, n.icon, n.placed ?? false]),
        diff: [d.added, d.removed, d.addedAscendancy, d.addedNames.map(n => n.name), d.removedNames.map(n => n.name)],
        names: [d2.addedNames.map(n => n.name), d2.removedNames.map(n => n.name)],
        sets: [sets, heldIds(to.nodes!, to.weaponSets, held), weaponSetText(weaponSetAdded(to.nodes!, from.nodes!, to.weaponSets), '+')],
        totals: totalsOf(nodes, heldIds(to.nodes!, to.weaponSets, held), of, r),
        view, at: Array.from({ length: 12 }, () => { const n = r.pick(shown); const x = Math.round(n.x * view.zoom + view.ox + r.int(-14, 14)); const y = Math.round(n.y * view.zoom + view.oy + r.int(-14, 14)); return [x, y, nodeAt(shown, x, y, view, 14, nodeRadius)?.id ?? 0] })
      }
    })
    save('tree-poe2.json.gz', { cases, nodes: [...base.values()].map(n => [n.id, n.x, n.y, n.kind, n.name, n.out, n.group, n.asc ?? null, n.option ?? false, nodeAs(n, { className: 'Witch', ascendancy: 'Witch3b' }).name]), slots: tree.file.jewelSlots })
    expect(cases.length).toBe(60)
  })
})
