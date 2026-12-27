// What a build means for its window (build-model.ts, gems.ts, uncut.ts), for the
// builds of goldens/loot/build-<game>. Read by crates/pob/tests/all/model.rs.
import fs from 'fs'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import { describe, expect, it } from 'vitest'
import { activeGame } from '@/web/woke/game'
import { gemsReady, gemWhere, nextGems, poe2Gems, uncutGroups, uncutLine } from '@/web/woke/pob-builds/gems'
import { gemInfo } from '@/web/woke/pob-builds/poe2/gems'
import { allLinkGroups, chainGems, gearChange, gearLayout, gemChange, itemSetsOf, loadoutOf, nextSet, noteRuns, POE2_ACT_START_LEVEL, POE2_QUEST_POINTS, relevantGems, skillSetsOf, slotLabel, statCellsOf, statLine, treeAfter, useActStarts, useLivePoints, useQuestPoints } from '@/web/woke/pob-builds/build-model'
import type { GearRow } from '@/web/woke/pob-builds/build-model'
import { pobItemLabel } from '@/web/woke/pob-builds/item-look'
import { parseBuild } from '../../../../main/src/woke/pob-parse'
import { random } from '../loot/setup'

const CLASSES = ['Duelist', 'Marauder', 'Ranger', 'Scion', 'Shadow', 'Templar', 'Witch', 'Warden', 'Nobody']
const NOTES = ['^xFF0000Fire ^7and ice', '^0black^9 grey ^1a^2b^3c^4d^5e^6f^8g', '^x101010dark^xZZ no ^', 'plain', '', '^x1', '^^7x\n^xabcdefé']

describe('a build in its window', () => {
  for (const game of ['poe1', 'poe2'] as const) {
    it(game, async () => {
      await gemsReady
      const poe2 = game === 'poe2'
      activeGame.value = game
      const { xmls } = JSON.parse(gunzipSync(fs.readFileSync(path.join(__dirname, `../loot/build-${game}.json.gz`))).toString()) as { xmls: string[] }
      if (poe2) {
        const all = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../../renderer/public/data/poe2/item-text.json'), 'utf8'))
        poe2Gems.value = new Map(Object.entries(all.gems).map(([n, g]) => [n, gemInfo(g as never)]))
      }
      useActStarts(() => poe2 ? POE2_ACT_START_LEVEL : null)
      const r = random(poe2 ? 12 : 11)
      const cases = xmls.flatMap((xml, x) => {
        const d = parseBuild(xml)
        const titles = skillSetsOf(d).map(s => s.title)
        const gears = itemSetsOf(d).map(s => s.title)
        return Array.from({ length: 8 }, (_, n) => {
          const act = r.chance(0.1) ? null : r.int(1, poe2 ? 6 : 11)
          const level = r.chance(0.1) ? null : r.int(1, 100)
          const quests = poe2 && r.chance(0.3) ? r.int(0, 24) : null
          useQuestPoints(() => quests ?? (poe2 ? POE2_QUEST_POINTS[Math.min(act ?? 1, 6)] : null))
          const have = !poe2 && r.chance(0.2) ? r.int(0, 123) : null
          useLivePoints(() => have == null ? null : { have, points: (ids: number[]) => ids.filter(id => id < 40000).length })
          const pick = r.chance(0.25) ? { ...(r.chance(0.7) ? { skillSet: r.pick(titles) } : {}), ...(gears.length && r.chance(0.5) ? { itemSet: r.pick(gears) } : {}) } : undefined
          const who = r.pick(CLASSES)
          const l = loadoutOf(d, level, act, pick)
          const groups = l.skillSet?.item.groups ?? []
          const name = (g: { slot: string, label: string, gems: Array<{ name: string }> }) => `${g.slot}|${g.label}|${g.gems.length}`
          const row = (w: GearRow) => [w.slot, slotLabel(w.slot), w.item && pobItemLabel(w.item), w.groups.map(name)]
          const lay = gearLayout(l.itemSet?.item.slots ?? [], groups)
          const nextSkills = l.skillSet ? nextSet(skillSetsOf(d), l.skillSet.item) : null
          const nextGear = l.itemSet ? nextSet(itemSetsOf(d), l.itemSet.item) : null
          const wanted = relevantGems(d, level, act, pick)
          return {
            x, level, act, quests, have, pick: pick ?? null, who,
            sets: [l.skillSet && [l.skillSet.item.title, l.skillSet.byStage, l.skillSet.later.map(s => s.title)], l.itemSet && [l.itemSet.item.title, l.itemSet.byStage, l.itemSet.later.map(s => s.title)], l.tree?.title ?? null],
            next: [l.tree ? treeAfter(d.trees, l.tree)?.title ?? null : null, nextSkills?.title ?? null, nextGear?.title ?? null],
            gems: nextSkills && l.skillSet ? gemChange(l.skillSet.item, nextSkills) : null,
            gear: nextGear && l.itemSet ? gearChange(l.itemSet.item, nextGear).map(c => [c.slot, c.now?.name ?? null]) : null,
            links: allLinkGroups(groups).map(g => [name(g), chainGems(g).map(q => q.name)]),
            layout: [lay.main && row(lay.main), lay.linked.map(row), lay.plain.map(row), lay.loose.map(name)],
            list: poe2 ? uncutGroups(wanted, poe2Gems.value!).map(g => [g.title, g.rows.map(q => [q.name, q.level, q.note ?? null])]) : nextGems(d, level, who, wanted, 'campaign').map(g => [g.act, g.quest, g.name, g.requiredLevel, g.reward ? null : g.npc]),
            ...(n ? {} : { line: statLine(d.stats), cells: statCellsOf(d.stats).map(c => [c.label, c.value]) })
          }
        })
      })
      const numbers = [0, 0.4, 0.6, 999.5, 9999, 9999.5, 10000, 10500, 999499, 999500, 999950, 1e6, 1049999, 1.05e6, 5604073, 999949999, 999950000, 1.25e10, 1234].map(n => [n, statLine({ TotalEHP: n })])
      const names = poe2 ? [...poe2Gems.value!.keys()] : ['Combustion', 'Kinetic Blast of Clustering', 'Fireball', 'No such gem']
      const tips = names.map(n => [n, poe2 ? uncutLine(poe2Gems.value!.get(n)?.uncut) : gemWhere(n, 'Witch'), poe2 ? poe2Gems.value!.get(n)!.colour : null])
      fs.writeFileSync(path.join(__dirname, `model-${game}.json.gz`), gzipSync(JSON.stringify({ cases, numbers, tips, notes: NOTES.map(n => [n, noteRuns(n).map(q => [q.text, q.colour])]) }), { level: 9 }))
      expect(cases.length).toBeGreaterThan(1000)
    })
  }
})
