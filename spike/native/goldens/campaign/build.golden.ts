// What the campaign card says of a Path of Building build (CampaignBuild.vue's
// computeds), for the builds of goldens/loot/build-poe1. Run the loot goldens first.
import fs from 'fs'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import { expect, it } from 'vitest'
import { gemData, gemsReady, gemWhere, nextGems } from '@/web/woke/pob-builds/gems'
import { actRewards, linkColours, linkGroups, loadoutOf, orderedGems, relevantGems, skillSetsOf, townBuys, useActStarts, useLivePoints, useQuestPoints } from '@/web/woke/pob-builds/build-model'
import { parseBuild } from '../../../../main/src/woke/pob-parse'
import { random } from '../loot/setup'

const CLASSES = ['Duelist', 'Marauder', 'Ranger', 'Scion', 'Shadow', 'Templar', 'Witch', 'Slayer', 'Chieftain', 'Raider', 'Warden', 'Reliquarian', 'Trickster', 'Guardian', 'Necromancer', 'Nobody', '', '']

function all () {
  const { xmls } = JSON.parse(gunzipSync(fs.readFileSync(path.join(__dirname, '../loot/build-poe1.json.gz'))).toString()) as { xmls: string[] }
  const r = random(77)
  useActStarts(() => null)
  useQuestPoints(() => null)
  const cases = xmls.flatMap((xml, x) => {
    const d = parseBuild(xml)
    const titles = skillSetsOf(d).map(s => s.title)
    return Array.from({ length: 24 }, () => {
      const act = r.chance(0.08) ? null : r.int(1, 11)
      // About the level of that act, now and then far off.
      const level = r.chance(0.08) ? null : r.chance(0.8) && act ? Math.max(1, Math.round(act * 6.4 - 5 + r.int(-5, 6))) : r.int(1, 100)
      const pick = r.chance(0.2) ? { skillSet: r.pick(titles) } : undefined
      const who = r.pick(CLASSES)
      const have = r.chance(0.2) ? r.int(0, 123) : null
      const town = r.chance(0.6)
      useLivePoints(() => have == null ? null : { have, points: (ids: number[]) => ids.filter(id => id < 40000).length })
      const cls = who || d.ascendClassName || d.className || ''
      const got = r.some(relevantGems(d, level, act, pick), r.pick([0, 0.1, 0.5]))
      const to = act != null && act <= 10 ? act : null
      const buys = to != null && town ? townBuys(d, cls, level, to, got, pick).slice(0, 6) : []
      const lvl = level ?? 1
      const next = to == null || buys.length ? null : nextGems(d, lvl, cls, relevantGems(d, level, act, pick).filter(n => !got.includes(n))).find(g => g.requiredLevel > lvl) ?? null
      const { tree, skillSet } = loadoutOf(d, level, act, pick)
      return {
        x, level, act, pick: pick?.skillSet ?? null, who, have, town, got,
        tree: tree ? [tree.title, /^https?:\/\//i.test(tree.url) ? tree.url : null] : null,
        buys: buys.map(b => [b.name, b.requiredLevel, b.npc, b.quest, b.act]),
        next: next && [next.name, next.requiredLevel, next.source],
        rewards: to != null ? actRewards(d, cls, level, to, got, pick).slice(0, 3).map(q => [q.quest, q.npc, q.gems]) : [],
        set: (skillSet?.byStage || skillSetsOf(d).length > 1 ? skillSet?.item.title : null) || null,
        links: skillSet ? linkGroups(skillSet.item.groups, 2).map(g => [linkColours(g).join(''), orderedGems(g).map(q => gemData(q.name)?.name ?? q.name)]) : []
      }
    })
  })
  const table = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../../renderer/src/web/woke/pob-builds/gem-sources.json'), 'utf8'))
  const where = [...Object.keys(table), 'Combustion', 'Kinetic Blast of Clustering', 'No such gem'].flatMap((g, i) => [CLASSES[i % 7], ''].map(c => [g, c, gemWhere(g, c)]))
  return JSON.stringify({ cases, where })
}
it('the build on the campaign card', async () => {
  await gemsReady
  const said = all()
  expect(all() === said).toBe(true)
  fs.writeFileSync(path.join(__dirname, 'build.json.gz'), gzipSync(said, { level: 9 }))
}, 600_000)
