// The Builds window's Leveling tab: its Skills view puts each skill's
// supports under it, and PoE 2's gems have their own icons. Real builds: a
// PoE 1 build (testing/fixtures/pob/Loadouts.xml) and a PoE 2 build
// (testing/fixtures/pob-poe2/Flameblast Gemling.xml).
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { parseBuild } from '../../../main/src/woke/pob-parse'
import { allLinkGroups, skillChain } from '@/web/woke/pob-builds/build-model'
import type { PobSkillGroup } from '@/web/woke/pob-builds/widget'

const FIX = path.join(__dirname, '../../../testing/fixtures')
const build = (rel: string) => parseBuild(fs.readFileSync(path.join(FIX, rel), 'utf8'))
const names = (gems: Array<{ name: string }>) => gems.map(g => g.name)

describe('Leveling Skills view', () => {
  it('PoE 1: a link splits into its skill and its supports', () => {
    const d = build('pob/Loadouts.xml')
    const set = d.skillSets.find(s => s.title === 'Day 1 No Cluster')!
    const c = skillChain(allLinkGroups(set.groups)[0])
    expect(names(c.skills)).toEqual(['Arc'])
    expect(names(c.supports)).toEqual(['Added Fire Damage'])
    expect(c.skills[0].level).toBe(20)
  })

  it('PoE 2: each skill with its supports, meta gems with all their skills', () => {
    const d = build('pob-poe2/Flameblast Gemling.xml')
    const groups = allLinkGroups(d.skillSets[0].groups)
    const flame = skillChain(groups.find(g => g.gems.some(x => x.name === 'Flameblast'))!)
    expect(names(flame.skills)).toEqual(['Flameblast'])
    expect(names(flame.supports)).toEqual(['Controlled Destruction', 'Burgeon II', 'Considered Casting', 'Searing Flame II', 'Concentrated Area'])
    // Cast on Elemental Ailment holds two skills: all three sit on the skill line.
    const meta = skillChain(groups.find(g => g.gems.some(x => x.name === 'Contagion'))!)
    expect(names(meta.skills)).toEqual(['Cast on Elemental Ailment', 'Contagion', 'Despair'])
    expect(names(meta.supports)).toEqual(['Magnified Area II', 'Efficiency II', 'Fluke'])
    // A disabled gem stays out.
    const off: PobSkillGroup = { label: '', slot: '', enabled: true, isMain: false, gems: [{ name: 'Fireball', level: 1, quality: 0, enabled: true, support: false }, { name: 'Fluke', level: 1, quality: 0, enabled: false, support: true }] }
    expect(names(skillChain(off).supports)).toEqual([])
  })

  it('PoE 2: every gem the build uses has its own art in PoE 2 item data', () => {
    const d = build('pob-poe2/Flameblast Gemling.xml')
    const used = new Set(allLinkGroups(d.skillSets[0].groups).flatMap(g => g.gems.filter(x => x.enabled).map(x => x.name)))
    const art = new Map<string, string>()
    for (const line of fs.readFileSync(path.join(__dirname, '../../public/data/poe2/en/items.ndjson'), 'utf8').split('\n')) {
      if (!line) continue
      const o = JSON.parse(line) as { name: string, namespace: string, icon?: string, localArt?: string }
      if (o.namespace === 'GEM') art.set(o.name, o.icon && o.icon !== '%NOT_FOUND%' ? o.icon : o.localArt ?? '')
    }
    expect(used.size).toBeGreaterThan(40)
    // Sigil of Power and Virtuous Barrier come from the ascendancy, not a gem.
    expect([...used].filter(n => !art.get(n)).sort()).toEqual(['Sigil of Power', 'Virtuous Barrier'])
  })
})
