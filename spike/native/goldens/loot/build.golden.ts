// What the filter's build rules read of a Path of Building build (build-input.ts):
// real builds, and made-up ones whose set titles name acts and levels every way
// guides do, for every kind of character progress.
import fs from 'fs'
import path from 'path'
import { it, vi } from 'vitest'
import { shallowRef } from 'vue'
import * as Data from '@/assets/data'
import { gemsReady } from '@/web/woke/pob-builds/gems'
import { POE2_ACT_START_LEVEL, POE2_QUEST_POINTS, useActStarts, useLivePoints, useQuestPoints } from '@/web/woke/pob-builds/build-model'
import { useBuildRuleInput } from '@/web/woke/loot-filter/build-input'
import { parseBuild } from '../../../../main/src/woke/pob-parse'
import { random, readJson, useGame, type Game, type Random } from './setup'
import { saveJson } from './save'

const now = vi.hoisted(() => ({ build: null as any }))
vi.mock('@/web/woke/pob-builds/active', () => ({ useActiveBuild: () => now.build }))

const FIXTURES = path.resolve(__dirname, '../../../../testing/fixtures')
const REAL = { poe1: ['pob/Loadouts.xml', 'pob/Showcase.xml'], poe2: ['pob-poe2/Flameblast Gemling.xml', 'pob-poe2/Forge Hammer Titan.xml', 'pob-poe2/Gemling import.xml', 'pob-poe2/Hollow Form Monk.xml'] }
const TITLES = ['Act 1', 'Act 2', 'act3', 'A4', 'Act 6 {2}', 'Act 10', 'Act 11', 'Act 12 lvl 30', 'level 49 - nodes mid act 7', 'act 7 at level 49', 'Level 12-28', 'lvl 40', 'Lv. 90', 'lvl 120', 'level 8', '68', '31+', '13-Pre-Cyclone',
  '5-link', '6L', '2 Stone', '2 to 14', '(24) start', '[33] mid', '25 - 32', '32 - 40', 'PS Swap', 'Endgame', 'End game budget', 'Final', 'Finals', 'Late maps', 'Later', 'late', 'Maps', 'Mapping', 'Mapsheet', 'Early Game', 'Day 3', 'Default',
  'Uber', '^xFF0000Act 5', '^7Level 55', 'Level 70+ {3}', '100', '101', '0', '12\u20134', '7 \u2013 link', 'ACT 8', 'Bact 2', 'Level\u00a020', 'n\u00e4me 4', '']
const esc = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;').replace(/'/g, '&apos;')

function made (r: Random, game: Game, bases: string[], gems: string[]): string {
  const two = game === 'poe2'
  // Sets of the three kinds share titles, as loadouts do.
  const titles = Array.from({ length: r.int(1, 7) }, () => r.pick(TITLES))
  const some = () => r.chance(0.8) ? r.pick(titles) : r.pick(TITLES)
  const list = (i: number) => r.chance(0.7) ? titles[i % titles.length] : some()
  const slots = ['Weapon 1', 'Weapon 2', 'Helmet', 'Body Armour', 'Ring 1', 'Ring 2', 'Belt', 'Weapon 1 Swap', 'Weapon 2 Swap', 'Weapon 1 Set 3', 'Helmet Abyssal Socket 1', 'Graft 1', 'Flask 1']
  const items = Array.from({ length: 14 }, (_, i) => {
    const rarity = r.pick(['RARE', 'RARE', 'UNIQUE', 'RELIC', 'MAGIC', 'NORMAL'])
    const base = r.pick(bases) + (r.chance(0.15) ? ' (Fire/Cold)' : '')
    return `<Item id="${i + 1}">\nRarity: ${rarity}\n${rarity === 'MAGIC' || rarity === 'NORMAL' ? esc(base) : `Name ${r.int(1, 9)}\n${esc(base)}`}\nImplicits: 0\n</Item>`
  })
  const skill = () => `<Skill enabled="${!r.chance(0.15)}" label="" slot="${r.pick(slots)}"${r.chance(0.1) ? ' source="Tree:1"' : ''}>${Array.from({ length: r.int(0, 6) }, () => {
    const g = r.pick(gems)
    return `<Gem nameSpec="${esc(r.chance(0.7) ? g.replace(/ Support$/, '') : g)}" gemId="${/ Support$/.test(g) ? 'Metadata/Items/Gems/SupportGemX' : 'Metadata/Items/Gems/SkillGemX'}" level="1" enabled="${!r.chance(0.15)}"/>`
  }).join('')}</Skill>`
  const ids: number[] = []
  const grow = (n: number) => { for (let i = 0; i < n; i++) ids.push(r.int(1, 60000)); return r.chance(0.1) ? '' : ids.join(',') }
  const many = <T>(f: (i: number) => T) => Array.from({ length: r.int(0, 7) }, (_, i) => f(i)).join('\n')
  return `<PathOfBuilding${two ? '2' : ''}>
<Build level="72" className="Witch" ascendClassName="Elementalist" mainSocketGroup="${r.int(0, 4)}" mainSkillName="x"/>
<Skills activeSkillSet="${r.int(1, 4)}">${many(i => `<SkillSet id="${i + 1}" title="${esc(list(i))}">${r.chance(0.12) ? '' : Array.from({ length: r.int(1, 4) }, skill).join('')}</SkillSet>`)}</Skills>
<Tree activeSpec="${r.int(1, 4)}">${many(i => `<Spec title="${esc(list(i))}" nodes="${grow(r.int(0, 30))}">${two && ids.length > 4 ? `<WeaponSet1 nodes="${ids.slice(0, 2).join(',')}"/><WeaponSet2 nodes="${ids[3]}"/>` : ''}<URL>x</URL></Spec>`)}</Tree>
<Items activeItemSet="${r.int(1, 4)}">${items.join('\n')}${many(i => `<ItemSet id="${i + 1}" title="${esc(list(i))}">${r.chance(0.12) ? '' : slots.filter(() => r.chance(0.5)).map(s => `<Slot name="${s}" itemId="${r.int(1, 15)}"/>`).join('')}</ItemSet>`)}</Items>
</PathOfBuilding${two ? '2' : ''}>`
}

for (const game of ['poe1', 'poe2'] as Game[]) {
  it(game, async () => {
    await useGame(game)
    await gemsReady
    const table = Object.keys(readJson('src/web/woke/pob-builds/gem-sources.json'))
    const gems = [...table, ...table.slice(0, 40).map(g => `${g} of Testing`), 'Not a Gem', 'Not a Gem of Any Kind']
    const bases = [...new Set(['Two-Stone Ring', 'Not a Base'].concat([...Data.ITEMS_ITERATOR('"craftable":')].filter(i => i.namespace === 'ITEM' && i.craftable).map(i => i.refName)))]
    saveJson(`build-${game}`, () => {
      const r = random(game === 'poe1' ? 501 : 502)
      const xmls = [...REAL[game].map(f => fs.readFileSync(path.join(FIXTURES, f), 'utf8')), ...Array.from({ length: 150 }, () => made(r, game, bases, gems))]
      const cases = xmls.flatMap((xml, x) => {
        const d = parseBuild(xml)
        const titles = [...d.trees ?? [], ...d.skillSets ?? [], ...d.itemSets ?? []].map(s => s.title)
        const pickOf = () => r.chance(0.7) ? r.pick(titles.length ? titles : ['x']) : r.pick(TITLES)
        return Array.from({ length: 16 }, (_, i) => {
          const level = i === 0 || r.chance(0.12) ? null : r.int(1, 100)
          const act = i === 0 || r.chance(0.12) ? null : r.int(1, game === 'poe2' ? 6 : 11)
          const pick = r.chance(0.35) ? { ...(r.chance(0.7) ? { skillSet: pickOf() } : {}), ...(r.chance(0.5) ? { itemSet: pickOf() } : {}) } : undefined
          const quest = game === 'poe2' && r.chance(0.5) ? r.int(0, 24) : null
          const live = game === 'poe1' && r.chance(0.25) ? { have: r.int(0, 123), under: r.int(20000, 60000) } : null
          useActStarts(() => game === 'poe2' ? POE2_ACT_START_LEVEL : null)
          useQuestPoints(() => game === 'poe2' ? quest ?? POE2_QUEST_POINTS[Math.min(act ?? 1, POE2_QUEST_POINTS.length - 1)] : null)
          useLivePoints(() => live && { have: live.have, points: (ids: number[]) => ids.filter(id => id < live.under).length })
          const rel = r.pick(['Mine.xml', 'Live/Some One.XML', 'a/b/c d', '.xml', ''])
          now.build = { details: shallowRef(d), level: shallowRef(level), act: shallowRef(act), loadout: shallowRef(pick), relPath: shallowRef(rel) }
          return { x, rel, level, act, pick: pick ?? null, quest, live, input: useBuildRuleInput().value }
        })
      })
      return { xmls, cases }
    })
  })
}
