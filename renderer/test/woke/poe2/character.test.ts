// PoE 2's Character tab: your character is the build PoB (PoE 2) imported
// from it, known by <Import lastCharacterHash> (pob-builds/poe2/character.ts).
import { describe, expect, it, vi } from 'vitest'

import { parseBuild, summarize } from '../../../../main/src/woke/pob-parse'
import { findImport, poe2CharacterDiff, poe2Defences, sha1Hex } from '@/web/woke/pob-builds/poe2/character'
import { gearDiff } from '@/web/woke/pob-builds/character'
import type { PobBuildEntry } from '@/web/woke/pob-builds/widget'

vi.mock('@/web/Config', () => ({ AppConfig: () => undefined }))
vi.mock('@/web/background/IPC', () => ({ Host: { onEvent: () => {} }, MainProcess: { onEvent: () => {} } }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => null }))

const item = (rarity: string, name: string, base: string) => `Rarity: ${rarity}\n${name}\n${base}\nItem Level: 80`

function xml (o: { hash?: string, nodes: string, helmet: string, gems: string[] }) {
  return `<PathOfBuilding2><Build level="90" className="Monk" ascendClassName="Invoker"></Build>
    ${o.hash ? `<Import lastRealm="PoE2" lastCharacterHash="${o.hash}" exportParty="false"/>` : '<Import exportParty="false"/>'}
    <Skills activeSkillSet="1"><SkillSet id="1" title="Main"><Skill enabled="true" slot="Body Armour">${o.gems.map(g => `<Gem nameSpec="${g}" enabled="true"/>`).join('')}</Skill></SkillSet></Skills>
    <Tree activeSpec="1"><Spec title="Tree" nodes="${o.nodes}"></Spec></Tree>
    <Items activeItemSet="1"><Item id="1">${o.helmet}</Item><ItemSet id="1" title="Gear"><Slot name="Helmet" itemId="1"/></ItemSet></Items>
    </PathOfBuilding2>`
}

describe('PoE 2 character import', () => {
  it('reads the imported character hash into the build summary', () => {
    const d = parseBuild(xml({ hash: '16C4F9C730580C682C4342A464BDDA3B96076B76', nodes: '1,2,3', helmet: item('RARE', 'Doom Crown', 'Kamasan Tiara'), gems: ['Falling Thunder'] }))
    expect(summarize(d).importHash).toBe('16c4f9c730580c682c4342a464bdda3b96076b76')
    expect(summarize(parseBuild(xml({ nodes: '1,2,3', helmet: '', gems: [] }))).importHash).toBeUndefined()
  })

  it("hashes a name as PoB does (sha1 of the character's name)", async () => {
    expect(await sha1Hex('abc')).toBe('a9993e364706816aba3e25717850c26c9cd0d89d')
  })

  it('finds the newest import of that character, or of any without a name', () => {
    const e = (relPath: string, mtime: number, importHash?: string) => ({ relPath, mtime, importHash } as PobBuildEntry)
    const builds = [e('a.xml', 5, 'aa'), e('b.xml', 9, 'bb'), e('c.xml', 7, 'aa'), e('plan.xml', 20)]
    expect(findImport(builds, 'aa')?.relPath).toBe('c.xml')
    expect(findImport(builds, 'cc')).toBeNull()
    expect(findImport(builds, null)?.relPath).toBe('b.xml')
  })

  it('prefers the build you picked, then one named after the character, over a newer plan saved from it', () => {
    const e = (relPath: string, mtime: number) => ({ relPath, name: relPath.replace('.xml', ''), mtime, importHash: 'aa' } as PobBuildEntry)
    const builds = [e('Gemlin import.xml', 5), e('my plan.xml', 9)]
    expect(findImport(builds, 'aa', 'Gemlin')?.relPath).toBe('Gemlin import.xml')
    expect(findImport(builds, 'aa', 'Other')?.relPath).toBe('my plan.xml')
    expect(findImport(builds, 'aa', 'Gemlin', 'my plan.xml')?.relPath).toBe('my plan.xml')
  })

  it('compares the build with the import: points, gear and skills', () => {
    const mine = parseBuild(xml({ hash: 'a'.repeat(40), nodes: '1,2,3,4', helmet: item('RARE', 'Doom Crown', 'Kamasan Tiara'), gems: ['Falling Thunder', 'Extra Spare'] }))
    const plan = parseBuild(xml({ nodes: '1,2,3,5,6', helmet: item('UNIQUE', 'Atziri\'s Disdain', 'Gold Circlet'), gems: ['Falling Thunder', 'Martial Tempo'] }))
    const c = { name: 'someone', entry: { relPath: 'import.xml', mtime: 1 } as PobBuildEntry, details: mine }
    const diff = poe2CharacterDiff(c, plan, null)
    expect(diff.tree).toMatchObject({ added: 2, removed: 1 })
    expect(diff.gear).toEqual([expect.objectContaining({ slot: 'Helmet', state: 'differs' })])
    expect(diff.gems[0].gems).toEqual([
      { name: 'Falling Thunder', support: false, have: true },
      { name: 'Martial Tempo', support: false, have: false }
    ])
    expect(diff.gems[0].extra).toEqual(['Extra Spare'])
  })
})

describe('gear compare', () => {
  it('counts the same magic item as a match', () => {
    const flask = { name: 'Seething Ultimate Life Flask of the Brewer', base: '', rarity: 'MAGIC' } as never
    expect(gearDiff([{ slot: 'Flask 1', item: flask }], [{ slot: 'Flask 1', item: { ...(flask as object) } as never }])[0].state).toBe('match')
  })
})

describe('PoE 2 resists and attributes', () => {
  const stats = (o: Record<string, number>) => `<PathOfBuilding2><Build level="90">${Object.entries(o).map(([k, v]) => `<PlayerStat stat="${k}" value="${v}"/>`).join('')}</Build></PathOfBuilding2>`
  it("reads PoB's numbers for you and the build, and what the build needs that you lack", () => {
    const mine = parseBuild(stats({ FireResist: 75, FireResistOverCap: 12, ColdResist: 60, LightningResist: 75, ChaosResist: 10, Str: 50, Dex: 80, Int: 140 }))
    const plan = parseBuild(stats({ FireResist: 75, ColdResist: 75, LightningResist: 75, ChaosResist: 20, Str: 60, Dex: 80, Int: 160, ReqStr: 55, ReqDex: 40, ReqInt: 150 }))
    const d = poe2Defences({ name: '', entry: { relPath: 'a.xml', mtime: 1 } as PobBuildEntry, details: mine }, plan)!
    expect(d.now.res).toEqual({ Fire: 75, Cold: 60, Lightning: 75, Chaos: 10 })
    expect(d.now.over.Fire).toBe(12)
    expect(d.withBuild?.attr).toEqual({ Str: 60, Dex: 80, Int: 160 })
    expect(d.needs).toEqual([{ attr: 'Strength', need: 55, have: 50 }, { attr: 'Intelligence', need: 150, have: 140 }])
    expect(poe2Defences({ name: '', entry: { relPath: 'a.xml', mtime: 1 } as PobBuildEntry, details: parseBuild(stats({})) }, plan)).toBeNull()
  })
})
