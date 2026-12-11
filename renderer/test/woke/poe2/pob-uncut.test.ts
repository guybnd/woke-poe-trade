// PoE 2 builds after 1.0: which uncut gem cuts each gem, builds saved on an
// older tree, and the third weapon set's gear. Real data: PoE 2's 1.0 gem
// tables and tree, and real PoB 2 builds (testing/fixtures/pob-poe2).
import { describe, expect, it, vi } from 'vitest'
import fs from 'fs'
import path from 'path'

vi.mock('@/web/woke/game', () => ({ activeGame: { value: 'poe2' } }))
import { gemInfo } from '@/web/woke/pob-builds/poe2/gems'
import { uncutGroups, uncutLine } from '@/web/woke/pob-builds/gems'
import type { Poe2GemInfo } from '@/web/woke/pob-builds/gems'
import { oldTreeNote, treeVersionNumber } from '@/web/woke/pob-builds/poe2/old-tree'
import { gearLayout, isGearSlot, slotLabel } from '@/web/woke/pob-builds/build-model'
import type { Poe2Gem } from '@/assets/data/poe2/wiki'

const DATA = path.join(__dirname, '../../../public/data/poe2')
const FIXTURES = path.join(__dirname, '../../../../testing/fixtures/pob-poe2')
const itemText = JSON.parse(fs.readFileSync(path.join(DATA, 'item-text.json'), 'utf8')) as { gems: Record<string, Poe2Gem> }
const info: ReadonlyMap<string, Poe2GemInfo> = new Map(Object.entries(itemText.gems).map(([n, g]) => [n, gemInfo(g)]))
const fixture = (name: string) => fs.readFileSync(path.join(FIXTURES, name), 'utf8')
const gemNames = (xml: string) => [...xml.matchAll(/<Gem\b[^>]*nameSpec="([^"]*)"/g)].map(m => m[1].replace(/&apos;/g, "'"))

describe('PoE 2 uncut gems', () => {
  it('names the uncut gem and lowest level for real 1.0 gems', () => {
    const u = (n: string) => info.get(n)?.uncut
    expect(u('Contagion')).toEqual({ kind: 'skill', level: 1 })
    expect(u('Flameblast')).toEqual({ kind: 'skill', level: 13 })
    // Persistent skills reserve Spirit: Uncut Spirit Gems.
    expect(u('Arctic Armour')).toEqual({ kind: 'spirit', level: 4 })
    expect(u('Mirage Archer')).toEqual({ kind: 'spirit', level: 8 })
    // A Persistent minion that isn't a Buff is a Skill gem.
    expect(u('Skeletal Arsonist')).toEqual({ kind: 'skill', level: 3 })
    // Supports, even Persistent ones, come from Uncut Support Gems.
    expect(u('Projectile Acceleration III')).toEqual({ kind: 'support', level: 5 })
    expect(u('Clarity II')?.kind).toBe('support')
    expect(u("Brutus' Brain")).toEqual({ kind: 'lineage' })
    expect(u('Virtuous Barrier')).toEqual({ kind: 'granted' })
    expect(uncutLine(u('Glacial Bolt'))).toBe('Cut from an Uncut Skill Gem of level 7 or higher')
  })

  it("every tiered gem's level is an uncut gem that exists", () => {
    // Uncut Skill Gems 1-20, Spirit 4-20, Support 1-5 (the 1.0 currency list).
    const max = { skill: 20, spirit: 20, support: 5 }
    for (const [name, i] of info) {
      const u = i.uncut!
      if (u.kind === 'lineage' || u.kind === 'granted') continue
      expect(u.level, name).toBeGreaterThanOrEqual(u.kind === 'spirit' ? 4 : 1)
      expect(u.level, name).toBeLessThanOrEqual(max[u.kind])
    }
  })

  it("groups a real build's gems: Skill, Spirit, Support by level, then the rest", () => {
    const groups = uncutGroups(gemNames(fixture('Flameblast Gemling.xml')), info)
    expect(groups.map(g => g.key)).toEqual(['skill', 'spirit', 'support', 'none'])
    for (const g of groups.slice(0, 3)) {
      const levels = g.rows.map(r => r.level!)
      expect(levels).toEqual([...levels].sort((a, b) => a - b))
    }
    expect(groups[0].rows.find(r => r.name === 'Flameblast')?.level).toBe(13)
    expect(groups[3].rows.map(r => r.name)).toContain('Virtuous Barrier')
    // Each gem once, though builds repeat supports.
    const all = groups.flatMap(g => g.rows.map(r => r.name))
    expect(new Set(all).size).toBe(all.length)
  })
})

describe('PoE 2 builds on an older tree', () => {
  const tree = JSON.parse(fs.readFileSync(path.join(DATA, 'passive-tree.json'), 'utf8')) as { version: string, nodes: Array<{ id: number }> }
  const spec = (xml: string) => {
    const a = /<Spec\b([^>]*)>/.exec(xml)![1]
    return { treeVersion: /treeVersion="([^"]*)"/.exec(a)![1], nodes: /\snodes="([^"]*)"/.exec(a)![1].split(',').map(Number) }
  }

  it('reads tree versions', () => {
    expect(treeVersionNumber('0_5')).toBe(0.5)
    expect(treeVersionNumber('1_0')).toBe(1)
    expect(treeVersionNumber(tree.version)).toBe(1)
    expect(treeVersionNumber(undefined)).toBeNull()
  })

  it('says how many passives of a real 0.5 build the 1.0 tree lacks', () => {
    const s = spec(fixture('Flameblast Gemling.xml'))
    expect(s.treeVersion).toBe('0_5')
    const gone = s.nodes.filter(id => !tree.nodes.some(n => n.id === id)).length
    expect(gone).toBeGreaterThan(0)
    expect(oldTreeNote(s, tree)).toBe(`Made on PoB's 0.5 tree: ${gone} passives aren't on the 1.0 tree. Open it in PoB to update it.`)
  })

  it('says nothing for a build on the current tree, or with no version', () => {
    expect(oldTreeNote({ treeVersion: '1_0', nodes: [1] }, tree)).toBeNull()
    expect(oldTreeNote({ nodes: [1] }, tree)).toBeNull()
  })

  it('compares two-digit minor versions as numbers', () => {
    const t = (version: string) => ({ version, nodes: [{ id: 1 }] })
    expect(oldTreeNote({ treeVersion: '0_10', nodes: [1] }, t('0_5'))).toBeNull()
    expect(oldTreeNote({ treeVersion: '0_5', nodes: [1] }, t('0_10'))).toBe("Made on PoB's 0.5 tree: PoE 2 is on the 0.10 tree now. Open it in PoB to update it.")
  })
})

describe("PoE 2's third weapon set", () => {
  const item = (name: string) => ({ rarity: 'RARE' as const, name, base: '', sockets: '', implicits: [], mods: [] })

  it('keeps set 3 weapons out of gear to buy, like swap weapons', () => {
    expect(isGearSlot('Weapon 1 Set 3')).toBe(false)
    expect(isGearSlot('Weapon 2 Set 3')).toBe(false)
    expect(isGearSlot('Weapon 1 Swap')).toBe(false)
    expect(isGearSlot('Weapon 1')).toBe(true)
    expect(slotLabel('Weapon 1 Set 3')).toBe('Weapon set 3')
    const l = gearLayout([{ slot: 'Weapon 1', item: item('Staff') }, { slot: 'Weapon 1 Set 3', item: item('Bow') }], [])
    expect([...l.linked, ...l.plain].map(r => r.item?.name)).toEqual(['Staff'])
  })
})
