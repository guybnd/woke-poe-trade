// PoE 2 weapon set passives (which count while you hold a set) and PoE 2's
// full gem tooltip from the 1.0 game files (data/poe2/gem-levels.json).
import { describe, it, expect } from 'vitest'
import fs from 'fs'
import path from 'path'
import { heldIds, weaponSetAdded, weaponSetsIn } from '@/web/woke/pob-builds/poe2/weapon-sets'
import { poe2GemTip, poe2Tip } from '@/web/woke/ui/tooltip/poe2/tip'
import { Poe2ItemText } from '@/assets/data/poe2/wiki'
import type { Poe2GemLevels } from '@/web/woke/search/poe2/cards'

const POE2_DATA = path.resolve(__dirname, '../../../public/data/poe2')
const FIXTURES = path.resolve(__dirname, '../../../../testing/fixtures/pob-poe2')

// The real Flameblast Gemling build's tree: its nodes and <WeaponSetN nodes>.
function realTree () {
  const xml = fs.readFileSync(path.join(FIXTURES, 'Flameblast Gemling.xml'), 'utf8')
  const spec = /<Spec\b([^>]*)>([\s\S]*?)<\/Spec>/.exec(xml)!
  const nodes = /\snodes="([^"]*)"/.exec(spec[1])![1].split(',').map(Number)
  const sets: Record<number, number> = {}
  for (const w of spec[2].matchAll(/<WeaponSet(\d)\b[^>]*\snodes="([^"]*)"/g)) for (const id of w[2].split(',')) if (id) sets[Number(id)] = Number(w[1])
  return { nodes, sets }
}

describe('PoE 2 weapon set passives', () => {
  it('finds the sets a real build uses, and counts only the held one', () => {
    const { nodes, sets } = realTree()
    expect(weaponSetsIn(nodes, sets)).toEqual([1, 2])
    const one = heldIds(nodes, sets, 1)
    const two = heldIds(nodes, sets, 2)
    const main = nodes.filter(id => !sets[id])
    expect(one.filter(id => sets[id]).every(id => sets[id] === 1)).toBe(true)
    expect(two.filter(id => sets[id]).every(id => sets[id] === 2)).toBe(true)
    expect(one.length - main.length).toBe(24)
    expect(two.length - main.length).toBe(24)
    expect(weaponSetAdded(nodes, [], sets)).toEqual([24, 24])
  })

  it('keeps every passive with no set held or no sets', () => {
    expect(heldIds([1, 2, 3], { 2: 1 }, null)).toEqual([1, 2, 3])
    expect(heldIds([1, 2, 3], undefined, 1)).toEqual([1, 2, 3])
    expect(weaponSetsIn([1, 2], undefined)).toEqual([])
  })

  it('counts set 3 and only passives added over the tree before', () => {
    expect(weaponSetAdded([1, 2, 3, 4], [2], { 2: 1, 3: 3, 4: 3 })).toEqual([0, 0, 2])
    expect(weaponSetsIn([1, 3], { 3: 3 })).toEqual([3])
  })
})

describe("PoE 2's full gem tooltip", () => {
  const text = new Poe2ItemText(JSON.parse(fs.readFileSync(path.join(POE2_DATA, 'item-text.json'), 'utf8')))
  const gems = (JSON.parse(fs.readFileSync(path.join(POE2_DATA, 'gem-levels.json'), 'utf8')) as { gems: Record<string, Poe2GemLevels> }).gems
  const lines = (m: { sections: Array<Array<Array<{ text: string }>>> }) => m.sections.flat().map(l => l.map(p => p.text).join(''))

  it("shows Flameblast's level, cost, cast time, crit, damage, quality and supports", () => {
    const tip = poe2GemTip('Flameblast', text.gem('Flameblast')!, { levels: gems.Flameblast, variant: '15/20' })
    const all = lines(tip)
    expect(all).toContain('Level: 15')
    expect(all).toContain('Cost: 34.5 Mana per second')
    expect(all).toContain('Cast Time: 0.25 sec')
    expect(all).toContain('Critical Hit Chance: 8%')
    expect(all).toContain('Quality: +20%')
    expect(all).toContain('Deals 120 to 181 Fire Damage')
    expect(all).toContain('10 maximum Stages')
    expect(all).toContain('20% more Cast Speed')
    // Every PoE 2 gem tooltip names the uncut gem that makes it.
    expect(all).toContain('Cut from an Uncut Skill Gem of level 13 or higher')
    expect(all.join('\n')).toMatch(/Recommended supports:\n.*Overchannel/)
    expect(all.join('\n')).not.toMatch(/Numbers at level/)
  })

  it('says so when the level sits between the data levels', () => {
    const all = lines(poe2GemTip('Flameblast', text.gem('Flameblast')!, { levels: gems.Flameblast, variant: '13' }))
    expect(all).toContain('Level: 13')
    expect(all).toContain('Deals 56 to 84 Fire Damage')
    expect(all).toContain('Numbers at level 10: the game data has levels 1, 5, 10, 15, 20')
  })

  it("with no level asked, says the numbers are level 1's", () => {
    const all = lines(poe2GemTip('Flameblast', text.gem('Flameblast')!, { levels: gems.Flameblast }))
    expect(all.some(l => l.startsWith('Level:'))).toBe(false)
    expect(all).toContain('Deals 7 to 11 Fire Damage')
    expect(all).toContain('Numbers at level 1')
  })

  it("shows a Spirit gem's reservation and cooldown", () => {
    const all = lines(poe2GemTip('Arctic Armour', text.gem('Arctic Armour')!, { levels: gems['Arctic Armour'], variant: '20' }))
    expect(all).toContain('Reservation: 30 Spirit')
    expect(all).toContain('Cooldown Time: 0.25 sec')
    expect(all).toContain('Deals 164 to 246 Cold Damage')
  })

  it("shows the character level the gem's level needs, from the game's table", () => {
    const file = JSON.parse(fs.readFileSync(path.join(POE2_DATA, 'gem-levels.json'), 'utf8')) as { requires: number[] }
    const levels = { ...gems.Spark, requires: file.requires }
    // A real level 20 Spark: "Requires: Level 90, 155 Int" (testing/fixtures/poe2/SkillGemSockets.txt).
    expect(lines(poe2GemTip('Spark', text.gem('Spark')!, { levels, variant: '20' }))).toContain('Requires Level 90')
    expect(lines(poe2GemTip('Spark', text.gem('Spark')!, { levels, variant: '10' }))).toContain('Requires Level 36')
    // A corrupted 21 needs what 20 does (the table ends at 20).
    expect(lines(poe2GemTip('Spark', text.gem('Spark')!, { levels, variant: '21c' }))).toContain('Requires Level 90')
    // Level 1 needs no level.
    expect(lines(poe2GemTip('Spark', text.gem('Spark')!, { levels, variant: '1' })).some(l => l.startsWith('Requires'))).toBe(false)
  })

  it('a support shows what it does; a gem with no level data keeps the short tooltip', () => {
    const support = Object.keys(gems).find(n => text.gem(n)?.class === 'support' && gems[n].static?.length)!
    expect(lines(poe2Tip(support, 'gem', null, text, { levels: n => gems[n] })!)).toEqual(expect.arrayContaining(gems[support].static!))
    const tip = poe2Tip('Flameblast', 'gem', null, text)!
    expect(lines(tip).some(l => l.startsWith('Cast Time'))).toBe(false)
  })
})
