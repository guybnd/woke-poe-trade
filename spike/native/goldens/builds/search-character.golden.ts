// PoE 2's character in the Ctrl + Space search: the builds of
// goldens/loot/build-poe2 in use, each against the next one as your character's
// import. Read by crates/builds/tests/search.rs.
import fs from 'fs'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import { expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { poe2Character, poe2CharacterState, poe2TreeNodes } from '@/web/woke/pob-builds/poe2/character'
import { provider } from '@/web/woke/pob-builds/poe2/search'
import { itemSetsOf, skillSetsOf } from '@/web/woke/pob-builds/build-model'
import { parseBuild } from '../../../../main/src/woke/pob-parse'
import { useGame } from '../loot/setup'

// The look's modules set the page up as they load: a page that takes anything.
vi.hoisted(() => {
  const any: any = new Proxy(function () {}, { get: (_, k) => k === Symbol.toPrimitive ? () => '' : k === Symbol.iterator ? function * () {} : any, apply: () => any, construct: () => any })
  Object.assign(globalThis, { document: any, window: globalThis, localStorage: { getItem: () => null, setItem () {} }, addEventListener () {}, matchMedia: () => any })
})
const now = vi.hoisted(() => ({ details: null as unknown, relPath: null as string | null, loadout: undefined as unknown, name: '' }))
vi.mock('@/web/woke/pob-builds/active', () => ({ useActiveBuild: () => ({ details: ref(now.details), relPath: ref(now.relPath), loadout: ref(now.loadout) }) }))
vi.mock('@/web/Config', async (whole) => ({ ...await whole<object>(), saveConfig: () => {}, AppConfig: (type?: string) => type ? { poe2: { state: { charName: now.name } } } : { widgets: [{ wmType: 'woke-pob-builds' }], woke: { off: [] } } }))
// The app starts for one game: the tree of that one, whatever was loaded before.
vi.mock('@/web/woke/pob-builds/passive-tree', async (whole) => {
  const [{ loadPoe2PassiveTree }, { toTreeNodes }] = await Promise.all([import('@/assets/data/poe2/passive-tree'), import('@/web/woke/pob-builds/poe2/tree-nodes')])
  return { ...await whole<object>(), loadPassiveTree: async () => toTreeNodes(await loadPoe2PassiveTree()) }
})
vi.mock('@/web/woke/modules', async (whole) => ({ ...await whole<object>(), isWidgetTypeOn: () => true }))

it('your character', async () => {
  await useGame('poe2')
  const nodes = poe2TreeNodes()
  await vi.waitFor(() => { if (!nodes.value) throw new Error('no tree yet') }, 20_000)
  const xmls = (JSON.parse(gunzipSync(fs.readFileSync(path.join(__dirname, '../loot/build-poe2.json.gz'))).toString()) as { xmls: string[] }).xmls
  const all = xmls.map(parseBuild)
  const words = ['character', 'char', 'chars', 'charm', 'my char', 'REFUND', ' respec all', 'ch', 'Frosty', 'rost', 'the Second', 'my imp', 'import', 'zzz']
  let found = 0
  const ask = () => { const look = provider.lookup()!; return words.map(q => { const a = look(q, {} as never); found += a.length; return [q, a] }) }
  const out: unknown[] = []
  // It would look the folder over: not here.
  vi.useFakeTimers()
  for (const name of ['', 'Frosty the Second']) {
    for (const looked of [false, true]) {
      Object.assign(now, { details: all[0], relPath: 'a.xml', loadout: undefined, name })
      poe2Character.value = null
      poe2CharacterState.value = { pending: true, error: '', looked }
      out.push({ name, looked, x: 0, rel: 'a.xml', asked: ask() })
    }
    for (const [x, d] of all.entries()) {
      const last = { skillSet: skillSetsOf(d).at(-1)?.title, itemSet: itemSetsOf(d).at(-1)?.title }
      for (const [rel, by, pick] of [['In/My plan.xml', 1, undefined], ['In/My plan.xml', 1, last], ['In/My plan.xml', 0, undefined], ['My import.xml', 0, undefined], [null, 1, undefined]] as const) {
        const you = (x + by) % all.length
        Object.assign(now, { details: rel && d, relPath: rel, loadout: pick, name })
        poe2Character.value = { name, entry: { relPath: 'My import.xml', name: 'My import' } as never, details: all[you] }
        out.push({ name, looked: true, x, you, rel, pick: pick ?? null, asked: ask() })
      }
    }
  }
  vi.useRealTimers()
  expect(found).toBeGreaterThan(200)
  fs.writeFileSync(path.join(__dirname, 'search-character.json.gz'), gzipSync(JSON.stringify(out), { level: 9 }))
}, 300_000)
