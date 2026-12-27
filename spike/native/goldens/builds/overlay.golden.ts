// What is drawn over the game's own tree, as TreeOverlay.vue and AtlasOverlay.vue put it
// together. Read by crates/builds/tests/all/overlay.rs and crates/on-tree/tests/atlas.rs.
import fs from 'fs'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import { expect, it, vi } from 'vitest'
import { loadPassiveTree, passiveTreeArt } from '@/web/woke/pob-builds/passive-tree'
import type { TreeNode } from '@/web/woke/pob-builds/passive-tree'
import * as lib from '@/web/woke/pob-builds/tree-overlay'
import type { BuildLine, BuildPath } from '@/web/woke/pob-builds/tree-overlay'
import { realSets, treeAfter } from '@/web/woke/pob-builds/build-model'
import { readAtlasTree } from '@/web/woke/atlas/atlas-tree'
import { NO_MECHANIC, planColours } from '@/web/woke/atlas/mechanic-colours'
import { parseBuild } from '../../../../main/src/woke/pob-parse'
import { random, useGame } from '../loot/setup'

vi.hoisted(() => {
  const any: any = new Proxy(function () {}, { get: (_, k) => k === Symbol.toPrimitive ? () => '' : k === Symbol.iterator ? function * () {} : any, apply: () => any, construct: () => any })
  Object.assign(globalThis, { document: any, window: globalThis, localStorage: { getItem: () => null, setItem () {} }, addEventListener () {}, matchMedia: () => any })
})
const root = path.resolve(__dirname, '../../../..')
const save = (name: string, what: unknown) => fs.writeFileSync(path.join(__dirname, name), gzipSync(JSON.stringify(what), { level: 9 }))
const round = (n: number) => Math.round(n * 100) / 100
const key = (l: BuildLine) => [Math.min(l.a, l.b), Math.max(l.a, l.b)]
const byKey = (all: Array<[number[], unknown]>) => all.sort((a, b) => a[0][0] - b[0][0] || a[0][1] - b[0][1])
/** Which lines are lit is made up, the same on both sides: by the line's ends. */
const isLit = (l: BuildLine, one: number, of: number) => { const [a, b] = key(l); return (a * 7 + b * 13) % of < one }
const big = (n: TreeNode) => n.kind === 'notable' || n.kind === 'key' || n.kind === 'jewel' || (n.kind === 'asc' && n.name !== '')
const order = (s: unknown[]) => [JSON.stringify(s[0]), s[1], s[2], ((s[3] as unknown[][])[0]).length].join('\u0001')
const strokes = (all: Array<{ colour: string, lines?: number[][], rings?: number[][], bold?: boolean, cross?: boolean }>) => all
  .map(s => [s.colour, s.bold ?? false, s.cross ?? false, [...(s.lines ?? []), ...(s.rings ?? [])].map(l => l.map(round)).sort((a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2])])
  .filter(s => (s[3] as unknown[]).length).sort((a, b) => order(a) < order(b) ? -1 : 1)

it('builds', async () => {
  await useGame('poe1')
  const all = await loadPassiveTree()
  const art = passiveTreeArt()!
  const xmls = (JSON.parse(gunzipSync(fs.readFileSync(path.join(__dirname, '../loot/build-poe1.json.gz'))).toString()) as { xmls: string[] }).xmls
  // Every class start has a build, and one with points in the ascendancy that the game's tree has.
  const duelist = [...all.values()].filter(n => n.asc === 'Gladiator' && n.kind === 'asc').slice(0, 5).map(n => n.id)
  const cases = xmls.map((x, i) => ({ build: i, trees: realSets(parseBuild(x).trees) }))
  const out = []
  for (const { build, trees } of cases) {
    for (const [i, tree] of trees.entries()) {
      for (const more of duelist.length && i === 0 ? [[], duelist] : [[]]) {
        const ids = [...tree.nodes ?? [], ...more]
        const spec = { ...tree, nodes: ids }
        const after: string[] = []
        const seen = new Set<typeof tree>()
        const keep = new Set(ids)
        for (let t = treeAfter(trees, tree, seen); t; t = treeAfter(trees, t, seen)) { seen.add(t); after.push(t.title); for (const id of t.nodes ?? []) keep.add(id) }
        const path = lib.buildPath(all, spec.nodes, art)
        const lay = lib.placeAscendancies(all, new Set(ids), art, art.groups.length, true)
        const asc = lay.nodes[0]?.asc
        let placed = all
        let ascPath: BuildPath | null = null
        if (asc) {
          placed = new Map(all)
          for (const n of lay.nodes) placed.set(n.id, n)
          ascPath = lib.ascPath(placed, ids, { ...art, groups: [...art.groups, ...lay.groups] }, asc)
        }
        const shown = ascPath ? { nodes: [...path.nodes, ...ascPath.nodes], lines: [...path.lines, ...ascPath.lines] } : path
        const probes = [...lib.probesOf(path, placed), ...(ascPath ? lib.probesOf(ascPath, placed) : [])]
        const off = lib.offBuildLines(all, ids, art)
        const offProbes = lib.lineProbes(off, all)
        const inBuild = new Set(ids)
        const starts = new Set<number>()
        for (const l of off) {
          if (all.get(l.a)?.kind === 'start' && inBuild.has(l.b)) starts.add(l.a)
          if (all.get(l.b)?.kind === 'start' && inBuild.has(l.a)) starts.add(l.b)
        }
        const main = asc ?? lib.buildAscendancy(all, ids)
        const looks = [[0, 1, 0, 1], [1, 2, 1, 9], [4, 5, 1, 3], [1, 1, 1, 40]].map(([a, b, c, d]) => {
          const taken = lib.takenNodes(shown, shown.lines.map(l => isLit(l, a, b)))
          const lit = off.map(l => isLit(l, c, d))
          const inPath = new Set(path.nodes.map(n => n.id))
          off.forEach((l, i) => { if (lit[i]) for (const id of [l.a, l.b]) if (inPath.has(id)) taken.add(id) })
          const refund = lib.refundNodes(off, lit, new Set([...taken, ...starts]), keep)
          const refundLit = off.filter((l, i) => lit[i] && (refund.has(l.a) || refund.has(l.b)))
          const todo = shown.nodes.filter(n => !taken.has(n.id))
          return { lit: [a, b, c, d], left: path.nodes.filter(n => !taken.has(n.id)).length, asc: ascPath ? ascPath.nodes.filter(n => !taken.has(n.id)).length : 0, refund: [...refund].sort((a, b) => a - b),
            strokes: strokes([
              { colour: 'rgba(70, 215, 255, 0.9)', lines: lib.lineMarks(shown.lines.filter(l => !taken.has(l.a) || !taken.has(l.b)), placed) },
              { colour: 'rgba(70, 215, 255, 0.95)', rings: lib.ringMarks(todo.filter(n => !big(n))) }, { colour: 'rgba(255, 220, 90, 0.95)', rings: lib.ringMarks(todo.filter(big)) },
              ...lib.refundMarks(refundLit, refund, placed)]) }
        })
        out.push({ build, tree: i, more, after, names: ids.map(id => all.get(id)).filter(n => n?.kind === 'asc' && n.name && n.asc === main).map(n => n!.name), probes: byKey(shown.lines.map((l, i) => [key(l), probes[i].map(round)])),
          off: off.length, offSome: byKey(off.map((l, i): [number[], unknown] => [key(l), offProbes[i].map(round)])).filter((_, i) => i % 40 === 0), looks })
      }
    }
  }
  expect(out.some(o => o.after.length > 0) && out.some(o => o.looks.some(l => l.refund.length > 0)) && out.some(o => o.looks[0].asc > 0)).toBe(true)
  save('overlay-poe1.json.gz', { points: lib.fitPoints(all), cases: out })
})

it('an atlas strategy', () => {
  const model = readAtlasTree(JSON.parse(fs.readFileSync(path.join(root, 'testing/fixtures/atlas-tree-export.json'), 'utf8')))
  const rnd = random(11).next
  const nodes = [...model.nodes.values()]
  const looksOf = (count: number) => {
    // A walk from the start.
    const ids: number[] = []
    const next = new Map<number, number[]>()
    for (const n of nodes) for (const m of n.out) { next.set(n.id, [...next.get(n.id) ?? [], m]); next.set(m, [...next.get(m) ?? [], n.id]) }
    let edge = [...next.get(model.start) ?? []]
    while (ids.length < count && edge.length) { const [id] = edge.splice(Math.floor(rnd() * edge.length), 1); if (ids.includes(id) || id === model.start || !model.nodes.has(id)) continue; ids.push(id); edge.push(...next.get(id) ?? []) }
    const withStart = [model.start, ...ids]
    const plan = lib.buildPath(model.nodes, withStart, model.art)
    const probes = lib.probesOf(plan, model.nodes)
    const off = lib.offBuildLines(model.nodes, withStart, model.art)
    const keep = new Set(withStart)
    const colours = planColours(ids.map(id => model.mechanicOf.get(id) ?? ''))
    const colour = (id: number) => colours.get(model.mechanicOf.get(id) ?? '') ?? NO_MECHANIC
    const looks = [[0, 1, 0, 1], [1, 2, 1, 9], [4, 5, 1, 3]].map(([a, b, c, d]) => {
      const lit = plan.lines.map(l => isLit(l, a, b))
      const extraLit = off.map(l => isLit(l, c, d))
      const taken = lib.takenNodes(plan, lit)
      taken.add(model.start)
      const litAt = new Set<number>()
      plan.lines.forEach((l, i) => { if (lit[i]) { litAt.add(l.a); litAt.add(l.b) } })
      off.forEach((l, i) => { if (extraLit[i]) { litAt.add(l.a); litAt.add(l.b) } })
      const offStart: number[] = []
      for (const id of model.links.get(model.start) ?? []) { if (!litAt.has(id)) continue; if (keep.has(id)) taken.add(id); else offStart.push(id) }
      off.forEach((l, i) => { if (!extraLit[i]) return; if (keep.has(l.a)) taken.add(l.a); if (keep.has(l.b)) taken.add(l.b) })
      const refund = lib.refundNodes(off, extraLit, new Set([...taken, ...offStart]), keep)
      for (const id of offStart) refund.add(id)
      const refundLit = off.filter((l, i) => extraLit[i] && (refund.has(l.a) || refund.has(l.b)))
      const byColour = new Map<string, BuildLine[]>()
      for (const l of plan.lines) { if (taken.has(l.a) && taken.has(l.b)) continue; const c = model.mechanicOf.has(l.b) ? colour(l.b) : colour(l.a); byColour.set(c, [...byColour.get(c) ?? [], l]) }
      const rings = new Map<string, { colour: string, bold: boolean, nodes: TreeNode[] }>()
      for (const n of plan.nodes) { if (taken.has(n.id)) continue; const c = colour(n.id); const bold = n.kind === 'notable' || n.kind === 'key'; const r = rings.get(c + bold) ?? { colour: c, bold, nodes: [] }; r.nodes.push(n); rings.set(c + bold, r) }
      return { lit: [a, b, c, d], left: plan.nodes.filter(n => !taken.has(n.id)).length, refund: [...refund].sort((a, b) => a - b),
        strokes: strokes([...[...byColour].map(([c, l]) => ({ colour: c, lines: lib.lineMarks(l, model.nodes) })), ...[...rings.values()].map(r => ({ colour: r.colour, bold: r.bold, rings: lib.ringMarks(r.nodes) })), ...lib.refundMarks(refundLit, refund, model.nodes)]) }
    })
    return { ids, inks: ids.map(id => [id, model.mechanicOf.has(id) ? colour(id) : null]), probes: byKey(plan.lines.map((l, i) => [key(l), probes[i].map(round)])), off: off.length, looks }
  }
  const cases = [20, 60, 130].map(looksOf)
  expect(cases.some(c => c.looks.some(l => l.refund.length > 0))).toBe(true)
  save('overlay-atlas.json.gz', { none: NO_MECHANIC, start: model.start, points: lib.fitPoints(model.nodes), groups: model.art.groups.map(g => [g[0], g[1]]), nodes: nodes.map(n => [n.id, n.x, n.y, n.kind, n.out, n.group, n.radius, n.angle]), cases })
})
