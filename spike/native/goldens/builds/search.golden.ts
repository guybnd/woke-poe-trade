// Builds in the Ctrl + Space search: each saved one, and PoE 2's build in use
// with its skills. For the builds of goldens/loot/build-<game>. Read by
// crates/builds/tests/all/search.rs.
import fs from 'fs'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import { expect, it, vi } from 'vitest'
import { ref } from 'vue'
import { activeGame } from '@/web/woke/game'
import { savedCard, savedItems } from '@/web/woke/search/lookups/saved'
import { provider } from '@/web/woke/search/poe2/builds'
import { itemSetsOf, skillSetsOf } from '@/web/woke/pob-builds/build-model'
import { parseBuild } from '../../../../main/src/woke/pob-parse'

const now = vi.hoisted(() => ({ details: null as unknown, relPath: '', loadout: undefined as unknown }))
vi.mock('@/web/woke/pob-builds/active', () => ({ useActiveBuild: () => ({ details: ref(now.details), relPath: ref(now.relPath), loadout: ref(now.loadout) }) }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [], woke: { off: ['pob-builds'] } }), saveConfig: () => {} }))

const read = (game: string) => (JSON.parse(gunzipSync(fs.readFileSync(path.join(__dirname, `../loot/build-${game}.json.gz`))).toString()) as { xmls: string[] }).xmls
const write = (name: string, all: unknown) => { fs.writeFileSync(path.join(__dirname, `${name}.json.gz`), gzipSync(JSON.stringify(all), { level: 9 })) }

it('saved builds', () => {
  const all = ['poe1', 'poe2'].flatMap(game => read(game).map((xml, x) => {
    const d = parseBuild(xml)
    const [name, folder] = [`Build ${x}`, x % 3 === 0 ? '' : x % 3 === 1 ? 'League start' : 'Bosses/Uber']
    const b = { ...d, relPath: `${folder ? folder + '/' : ''}${name}.xml`, name, folder, mtime: 1 }
    if (x % 5 === 4) b.ascendClassName = 'None'
    const s = savedItems({ builds: [b] })[0]
    return { entry: { relPath: b.relPath, name, folder, mtime: 1, className: b.className, ascendClassName: b.ascendClassName, level: b.level, mainSkill: b.mainSkill, stats: {} }, folder: s.folder, tags: s.tags, card: savedCard(s) }
  }))
  expect(all.length).toBeGreaterThan(20)
  write('search-saved', all)
})

it('the build in use', () => {
  activeGame.value = 'poe2'
  let found = 0
  const all = read('poe2').flatMap((xml, x) => {
    const d = parseBuild(xml)
    const last = [skillSetsOf(d).at(-1)?.title, itemSetsOf(d).at(-1)?.title]
    return [undefined, { skillSet: last[0], itemSet: last[1] }].map(pick => {
      Object.assign(now, { details: d, relPath: `Bosses/Frost ${x}.xml`, loadout: pick })
      const names = [...new Set(skillSetsOf(d).flatMap(s => s.groups).flatMap(g => g.gems).map(g => g.name).filter(Boolean))]
      const words = ['build', ' POB', 'bu', 'frost', `rost ${x}`, 'zzz', ...names.slice(0, 40).flatMap(n => [n, n.slice(0, 4).toLowerCase(), n.split(' ').at(-1)!])]
      const lookup = provider.lookup()!
      const asked = [...new Set(words)].map(q => { const a = lookup(q, {} as never); found += a.length; return [q, a] })
      return { x, pick: pick ?? null, asked }
    })
  })
  expect(found).toBeGreaterThan(200)
  write('search-poe2', all)
}, 300_000)
