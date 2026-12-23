// PoE 2 tree nodes a class reads its own way
// (Witch, Huntress, Druid... share a start with another class), and the tree
// window after PoB drops the last tree. Shipped tree data.
import fs from 'fs'
import path from 'path'
import { beforeAll, expect, it, vi } from 'vitest'
import { createSSRApp, effectScope, nextTick, reactive, ssrContextKey } from 'vue'
import { Poe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import { nodeAs, treeDiff } from '@/web/woke/pob-builds/passive-tree'

const file = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../public/data/poe2/passive-tree.json'), 'utf8'))
const tree = new Poe2PassiveTree(file)
vi.mock('@/assets/data/poe2/passive-tree', async (orig) => ({ ...await orig<object>(), loadPoe2PassiveTree: async () => tree }))
vi.mock('@/web/woke/pob-builds/poe2/tree-art', async (orig) => ({ ...await orig<object>(), loadPoe2TreeArt: async () => { throw new Error('no art') } }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [], woke: { off: [] } }), pushHostConfig: () => {}, poeWebApi: () => '' }))
vi.mock('@/web/background/IPC', () => ({ Host: {}, MainProcess: { onEvent: () => ({ off () {} }) } }))
vi.stubGlobal('requestAnimationFrame', () => 1)
vi.stubGlobal('cancelAnimationFrame', () => {})
vi.stubGlobal('window', { innerWidth: 1920, innerHeight: 1080, devicePixelRatio: 1, addEventListener () {}, removeEventListener () {} })
vi.stubGlobal('document', { documentElement: { style: { setProperty () {} }, dataset: {} }, addEventListener () {}, createElement: () => ({}) })

let BuildTree: any
let loadNodes: typeof import('@/web/woke/pob-builds/poe2/tree-nodes').loadNodes
let poe2CharacterDiff: typeof import('@/web/woke/pob-builds/poe2/character').poe2CharacterDiff
beforeAll(async () => {
  BuildTree = (await import('@/web/woke/pob-builds/poe2/BuildTreePoe2.vue')).default
  loadNodes = (await import('@/web/woke/pob-builds/poe2/tree-nodes')).loadNodes
  poe2CharacterDiff = (await import('@/web/woke/pob-builds/poe2/character')).poe2CharacterDiff
}, 60_000)

// A notable the Witch reads as another than the Sorceress does.
const [ID, SORC, WITCH] = Object.keys(tree.class('Witch')!.overrides!).map(Number)
  .filter(id => tree.node(id)!.kind === 'notable')
  .map(id => [id, tree.node(id)!.name, tree.nodeIn(id, 'Witch')!.name] as const)
  .find(([, a, b]) => a !== b)!
const spec = (title: string, nodes: number[], ascendancy?: string) => ({ title, url: '', isActive: false, nodes, jewels: [], ...(ascendancy ? { ascendancy } : {}) })

async function mount (props: Record<string, unknown>) {
  const p = reactive(props)
  const app = createSSRApp({ render: () => null }).provide(ssrContextKey, { modules: new Set() })
  const s = app.runWithContext(() => effectScope(true).run(() => BuildTree.setup(p, { expose () {}, emit () {}, slots: {}, attrs: {} }))!) as any
  await new Promise(resolve => setTimeout(resolve, 0)); await nextTick()
  const get = (k: string) => { const v = s[k]; return v && typeof v === 'object' && 'value' in v ? v.value : v }
  return { p, get }
}

it('with an ascendancy the tree window names the Witch\'s own passive', async () => {
  const w = await mount({ specs: [spec('End', [ID, 1, 2], 'Witch1')], start: { title: 'End' }, className: 'Witch' })
  expect(w.get('nodeOf')(ID).name).toBe(WITCH)
})
it('before the ascendancy it names the Witch\'s passive too, not the Sorceress\'s', async () => {
  const w = await mount({ specs: [spec('Act 1', [ID, 1, 2])], start: { title: 'Act 1' }, className: 'Witch' })
  expect(w.get('nodeOf')(ID).name).toBe(WITCH)
})
it('what to take next on the Character tab names the Witch\'s passive', async () => {
  const details = (nodes: number[]) => ({ className: 'Witch', ascendClassName: 'Infernalist', skills: [], skillSets: [], itemSets: [], trees: [{ ...spec('T', nodes, 'Witch1'), isActive: true }] }) as any
  const me = { name: 'A', entry: {} as any, details: details([1, 2, 3]) }
  const d = poe2CharacterDiff(me, details([1, 2, 3, ID]), await loadNodes())
  expect(SORC).not.toBe(WITCH)
  expect(d.tree!.addedNames.map(n => n.name)).toEqual([WITCH])
})
it('after PoB drops the last tree, the one shown is still compared with the one before', async () => {
  const ids = file.nodes.filter((n: any) => n.kind === 'small' && !n.asc).slice(0, 9).map((n: any) => n.id) as number[]
  const all = [spec('A', ids.slice(0, 3)), spec('B', ids.slice(0, 5)), spec('C', ids)]
  const w = await mount({ specs: all, start: { title: 'C' }, className: 'Monk' })
  expect(w.get('passivePoints')).toBe(4)
  w.p.specs = all.slice(0, 2)
  await nextTick()
  expect(w.get('shown').title).toBe('B')
  expect(w.get('passivePoints')).toBe(2)
})
it('the next step on the tree names them by class, with or without an ascendancy', async () => {
  const nodes = await loadNodes()
  const names = (owner?: { className?: string, ascendancy?: string }) => treeDiff(nodes, [], [ID], owner).addedNames.map(n => n.name)
  expect(names({ className: 'Witch' })).toEqual([WITCH])
  expect(names({ className: 'Witch', ascendancy: 'Witch1' })).toEqual([WITCH])
  expect(names({ className: 'Sorceress' })).toEqual([SORC])
  expect(names()).toEqual([SORC])
})
it('every class and ascendancy reads every passive as the tree data says', async () => {
  const nodes = await loadNodes()
  for (const cls of tree.classes) {
    for (const asc of [undefined, ...cls.ascendancies.map(a => a.id)]) {
      for (const n of file.nodes) {
        const own = nodeAs(nodes.get(n.id)!, { className: cls.name, ascendancy: asc })
        const want = tree.nodeIn(n.id, cls.name, asc)!
        if (own.stats.join() !== want.stats.join() || (own.name && own.name !== want.name)) expect.fail(`${cls.name} ${asc} ${n.id}: ${own.name}, not ${want.name}`)
      }
    }
  }
})
