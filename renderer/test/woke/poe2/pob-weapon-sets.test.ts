// PoE 2 weapon set passives (which count while you hold a set) and PoE 2's
// full gem tooltip from the 1.0 game files (data/poe2/gem-levels.json).
import { afterEach, describe, it, expect } from 'vitest'
import fs from 'fs'
import path from 'path'
import { heldIds, weaponSetAdded, weaponSetText, weaponSetsIn } from '@/web/woke/pob-builds/poe2/weapon-sets'
import { passiveIds } from '@/web/woke/pob-builds/passive-ids'
import { treeDiff } from '@/web/woke/pob-builds/passive-tree'
import { treeAhead, useQuestPoints } from '@/web/woke/pob-builds/build-model'
import { Poe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import { toTreeNodes } from '@/web/woke/pob-builds/poe2/tree-nodes'
import { poe2GemTip, poe2Tip } from '@/web/woke/ui/tooltip/poe2/tip'
import { GEMLING_LABEL, GEMLING_ONLY_LABEL } from '@/web/woke/ui/tooltip/poe2/gem-tip'
import { separatorArt } from '@/web/woke/ui/tooltip/tip-art'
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

describe('PoE 2 weapon set passives are not passive points (bug hunt POB-2)', () => {
  afterEach(() => { useQuestPoints(() => null) })

  it("passiveIds leaves out the real Gemling build's 48 weapon set passives", () => {
    const { nodes, sets } = realTree()
    expect(nodes.length).toBe(155)
    expect(passiveIds({ nodes, weaponSets: sets }).length).toBe(107)
    // PoE 1 trees (no weapon sets): every node, unchanged.
    expect(passiveIds({ nodes: [1, 2, 3] })).toEqual([1, 2, 3])
    expect(passiveIds(null)).toEqual([])
  })

  it('the Next "+N" counts what the tree window does: passive points only', () => {
    const { nodes, sets } = realTree()
    const data = toTreeNodes(new Poe2PassiveTree(JSON.parse(fs.readFileSync(path.join(POE2_DATA, 'passive-tree.json'), 'utf8'))))
    const all = treeDiff(data, [], nodes)
    const bySet = weaponSetAdded(nodes, [], sets)
    // The tree window's count: all adds less the weapon set ones.
    const windowCount = all.added - bySet.reduce((a, b) => a + b, 0)
    expect(treeDiff(data, [], passiveIds({ nodes, weaponSets: sets })).added).toBe(windowCount)
  })

  it('a level 96 character moves on past the Gemling tree', () => {
    const { nodes, sets } = realTree()
    const t = (title: string, ids: number[], weaponSets?: Record<number, number>) => ({ title, url: '', isActive: false, nodes: ids, weaponSets })
    const list = [t('Level 90', nodes, sets), t('Endgame', [...nodes, 1, 2])]
    // 95 level points + 24 quest points = 119: enough for 106 passives
    // (107 less the class start), not for 154 with the weapon set ones.
    useQuestPoints(() => 24)
    expect(treeAhead(list, list[0], 96, 6).title).toBe('Endgame')
  })
})

describe('the weapon set count names its sets (bug hunt POB-7)', () => {
  it('says which set, never "0 + 3"', () => {
    expect(weaponSetText([0, 3], '+')).toBe('+3 on set II')
    expect(weaponSetText([2, 3])).toBe('2 on set I, 3 on set II')
    expect(weaponSetText([0, 0, 2], '+')).toBe('+2 on set III')
    expect(weaponSetText([])).toBe('')
    expect(weaponSetText([0, 0])).toBe('')
  })
  it('reads the real Gemling build', () => {
    const { nodes, sets } = realTree()
    expect(weaponSetText(weaponSetAdded(nodes, [], sets))).toBe('24 on set I, 24 on set II')
  })
})

describe('PoE 2 choice ascendancy options are free (bug hunt POB-1)', () => {
  it('the real level 96 Gemling spends 8 ascendancy points, not 9', () => {
    const { nodes } = realTree()
    const file = JSON.parse(fs.readFileSync(path.join(POE2_DATA, 'passive-tree.json'), 'utf8'))
    const data = toTreeNodes(new Poe2PassiveTree(file))
    // Implanted Gems (a choice) and its picked option Neurological Implants.
    expect(nodes).toContain(60287)
    expect(nodes).toContain(37397)
    expect(data.get(37397)!.option).toBe(true)
    const d = treeDiff(data, [], nodes)
    expect(d.addedAscendancy).toBe(8)
    // The option isn't a passive point either.
    expect(treeDiff(data, [], [37397]).added).toBe(0)
  })
})

describe("PoE 2's full gem tooltip", () => {
  const text = new Poe2ItemText(JSON.parse(fs.readFileSync(path.join(POE2_DATA, 'item-text.json'), 'utf8')))
  const gems = (JSON.parse(fs.readFileSync(path.join(POE2_DATA, 'gem-levels.json'), 'utf8')) as { gems: Record<string, Poe2GemLevels> }).gems
  const lines = (m: { sections: Array<Array<Array<{ text: string }>>> }) => m.sections.flat().map(l => l.map(p => p.text).join(''))

  // Guy (17 Dec): the header shows the skill's own icon (Sunder's slashes), not the gem's orb.
  it("heads Sunder with its skill icon, as the game's skill tooltip", () => {
    const icon = poe2GemTip('Sunder', text.gem('Sunder')!, { levels: gems.Sunder }).icon
    expect(icon).toBe('/images/poe2-skill-icons/Sunder.webp')
    expect(fs.existsSync(path.join(POE2_DATA, '../../images/poe2-skill-icons/Sunder.webp'))).toBe(true)
    expect(separatorArt('gem-s', { poe2: true })).toBe('url(/images/item-frame/poe2/skill-divider.png)')
    expect(separatorArt('gem-s', { poe2: false })).not.toContain('skill-divider')
  })

  // Guy (17 Dec): the game's skill tooltip has the skill's picture top right.
  it("gives Sunder the game's skill picture, and a gem without one (Incendiary Shot) none", () => {
    const art = poe2GemTip('Sunder', text.gem('Sunder')!, { levels: gems.Sunder }).skillArt
    expect(art).toBe('/images/poe2-gem-art/Sunder.webp')
    expect(fs.existsSync(path.join(POE2_DATA, '../../images/poe2-gem-art/Sunder.webp'))).toBe(true)
    expect(poe2GemTip('Incendiary Shot', text.gem('Incendiary Shot')!, { levels: gems['Incendiary Shot'] }).skillArt).toBeUndefined()
  })

  // Guy (17 Dec): the game shows each tab's own Attack Damage; Sunder's
  // Shockwave hits for less than its Wave.
  it("gives each of Sunder's tabs its own Attack Damage", () => {
    const tip = poe2GemTip('Sunder', text.gem('Sunder')!, { levels: gems.Sunder, variant: '10' })
    expect(lines(tip)).toContain('Attack Damage: 329%')
    const tabs = tip.tabs!.list
    expect(tabs.map(t => t.name)).toEqual(['Wave', 'Shockwave'])
    const swapped = (n: number) => tabs[n].swap?.map(l => l.map(p => p.text).join(''))
    expect(swapped(0)).toEqual(['Attack Damage: 329%'])
    expect(swapped(1)).toEqual(['Attack Damage: 133%'])
  })

  it("shows Flameblast's level, cost, cast time, crit, damage and quality, and no recommended supports", () => {
    const tip = poe2GemTip('Flameblast', text.gem('Flameblast')!, { levels: gems.Flameblast, variant: '15/20' })
    const all = lines(tip)
    // The level is the wheel's level bar, from its uncut tier to the data's 40.
    expect(tip.level).toEqual({ at: 15, min: 13, max: 40 })
    expect(all).toContain('Cost: 34.5 Mana per second')
    expect(all).toContain('Cast Time: 0.25 sec')
    expect(all).toContain('Critical Hit Chance: 8%')
    expect(all).toContain('Quality: +20%')
    expect(all).toContain('Deals 120 to 181 Fire Damage')
    expect(all).toContain('10 maximum Stages')
    expect(all).toContain('20% more Cast Speed')
    // Every PoE 2 gem tooltip names the uncut gem that makes it: a corner badge, and the same sentence as a dim line.
    expect(tip.source).toEqual({ text: 'Uncut Skill Gem', item: 'Uncut Skill Gem', level: 13, title: 'Cut from an Uncut Skill Gem of level 13 or higher' })
    expect(all).toContain('Cut from an Uncut Skill Gem of level 13 or higher')
    // GGG's recommended supports are left out (Guy: redundant).
    expect(all.join('\n')).not.toMatch(/Recommended supports/)
    expect(all.join('\n')).not.toMatch(/Numbers at level/)
  })

  it('shows what quality also adds for a Gemling with Advanced Thaumaturgy, under the normal quality line (Guy: Incendiary Shot)', () => {
    // The game files' second quality stats (GrantedEffectQualityStats.AltStats).
    expect(gems['Incendiary Shot'].altQuality).toBe('Fires +4 fragments per shot')
    expect(gems.Fireball.altQuality).toBe('+10% chance to fire 8 additional Projectiles in a circle')
    // Worded by another set's file (Blade Vortex: set 2) or by gem_stat_descriptions (Shield Wall).
    expect(gems['Blade Vortex'].altQuality).toBe('Blades deal 30% more damage for each additional Impale Extracted to create them')
    expect(gems['Shield Wall'].altQuality).toBe('Gains +20% of Physical damage as Fire damage')
    // The same fallback finds Blade Vortex's normal quality line, which was missing.
    expect(gems['Blade Vortex'].quality).toBe('+2 Hits before disintegrating')
    const all = lines(poe2GemTip('Incendiary Shot', text.gem('Incendiary Shot')!, { levels: gems['Incendiary Shot'], variant: '5' }))
    const q = all.indexOf('Additional Effects From 20% Quality:')
    // A short dim heading, the line in the game's mod blue (Guy, 13 Dec, pick B).
    expect(all.slice(q, q + 4)).toEqual([
      'Additional Effects From 20% Quality:',
      '+15% increased Ignite duration for each Fragment in a single hit',
      GEMLING_LABEL,
      'Fires +4 fragments per shot'
    ])
    const tipLines = poe2GemTip('Incendiary Shot', text.gem('Incendiary Shot')!, { levels: gems['Incendiary Shot'] }).sections.flat()
    expect(tipLines.find(l => l[0]?.text === GEMLING_LABEL)![0].tone).toBe('dim')
    expect(tipLines.find(l => l[0]?.text === 'Fires +4 fragments per shot')![0].tone).toBe('mod')
    // Most skills have one; a gem without (a support with none) shows no heading.
    expect(Object.values(gems).filter(g => g.altQuality).length).toBeGreaterThan(250)
    const none = Object.entries(gems).find(([n, g]) => !g.altQuality && text.gem(n))!
    expect(lines(poe2GemTip(none[0], text.gem(none[0])!, { levels: none[1] }))).not.toContain(GEMLING_LABEL)
    // With no normal quality line above it, the heading says it's quality.
    const only = Object.entries(gems).find(([n, g]) => g.altQuality && !g.quality && text.gem(n))!
    const onlyLines = lines(poe2GemTip(only[0], text.gem(only[0])!, { levels: only[1] }))
    expect(onlyLines).toContain(GEMLING_ONLY_LABEL)
    expect(onlyLines).not.toContain(GEMLING_LABEL)
  })

  it('joins a wrapped stat into one labelled line, and a wrapped quality sentence with a space (bug hunt POB-4, POB-5)', () => {
    // Herald of Ash: the game wraps its Explosion stat over two lines; one line here.
    expect(gems['Herald of Ash'].levels!['20'].lines).toEqual(['Explosion: Ignites as though dealing 49% of Overkill damage as unscalable Fire damage'])
    expect(gems['Herald of Ash'].quality).toBe('Ignites as though dealing +5% of Overkill damage as unscalable Fire damage')
    const herald = poe2GemTip('Herald of Ash', text.gem('Herald of Ash')!, { levels: gems['Herald of Ash'], variant: '20' })
    const all = [...lines(herald), ...(herald.tabs?.list ?? []).flatMap(t => t.lines.map(l => l.map(p => p.text).join('')))]
    // The tooltip shows it on its Explosion tab, as the game does.
    expect(herald.tabs?.list.find(t => t.name === 'Explosion')?.lines.map(l => l.map(p => p.text).join(''))).toContain('Ignites as though dealing 49% of Overkill damage as unscalable Fire damage')
    expect(all).not.toContain('Overkill damage as unscalable Fire damage')
    expect(all.join('\n')).not.toMatch(/\+5% of;/)
    // Blade Vortex: "Blades: ... against" / "Normal and Magic monsters" is one line.
    expect(gems['Blade Vortex'].static).toContain('Blades: Blades disintegrate 65% slower against Normal and Magic monsters')
    // Viper Strike (Guy's screenshot): "30%" / "less damage" is one line, and its
    // Hidden set shows only what differs from the stab, not a "Hidden:" copy of each line.
    const viper = gems['Viper Strike'].static!
    expect(viper).toContain('While Dual Wielding, both weapons Hit separately with 30% less damage')
    expect(viper.filter(l => l.startsWith('Hidden: '))).toEqual(['Hidden: +0.8 metres to Melee Strike Range'])
    // Siphon Elements: three stats, each one sentence, "; " only between them.
    expect(gems['Siphon Elements'].quality).toBe('+2% chance per Power to spawn a Cold Remnant on Freezing a target; +2% chance to spawn a Fire Remnant on Igniting a non-Ignited target; +2% chance to spawn a Lightning Remnant on Shocking a non-Shocked target')
    // A stat's second sentence is not a wrap: it keeps its label.
    const frag = gems['Fragmentation Rounds'].static!
    expect(frag).toContain('Freeze Consumption: Secondary explosions cannot Consume Freeze')
    expect(frag).not.toContain('Secondary explosions cannot Consume Freeze')
    expect(gems['Gathering Storm'].static).toContain('Tempest Shockwave: Shocked Ground radius is 3.2 metres')
    expect(gems['Gathering Storm'].static).not.toContain('Shocked Ground radius is 3.2 metres')
    // Two stats stay two: Charged Slash.
    expect(gems['Charged Slash'].quality).toBe('25% increased Magnitude of Shock inflicted; Chains +2 times')
  })

  it("shows every level's own numbers to 40 (Guy: the table should go up to level 40)", () => {
    const all = lines(poe2GemTip('Flameblast', text.gem('Flameblast')!, { levels: gems.Flameblast, variant: '13' }))
    expect(all).toContain('Deals 90 to 134 Fire Damage')
    expect(all.join('\n')).not.toMatch(/Numbers at level/)
    // Past 20, the game's own numbers (a corrupted 21, a +levels item).
    const fb = (v: string) => lines(poe2GemTip('Fireball', text.gem('Fireball')!, { levels: gems.Fireball, variant: v }))
    expect(fb('21c')).toContain('Deals 302 to 453 Fire Damage')
    expect(fb('40')).toContain('Deals 3561 to 5342 Fire Damage')
    expect(fb('40').join('\n')).not.toMatch(/Numbers at level/)
  })

  // Review (12 Dec): a Hidden set's copy of a per-level line showed twice.
  it('shows no Hidden copy of a line at any level', () => {
    for (const n of ['Viper Strike', 'Ice Nova', 'Permafrost Bolts', 'Shadow Assault']) {
      for (const [l, row] of Object.entries(gems[n].levels ?? {})) {
        const shown = new Set(row.lines ?? [])
        expect((row.lines ?? []).filter(t => t.startsWith('Hidden: ') && shown.has(t.slice(8))), `${n} ${l}`).toEqual([])
      }
    }
  })

  it("shows an attack's speed and damage as the game does", () => {
    // Viper Strike at level 1 and 20, from the 1.0 game files.
    const at = (v: string) => lines(poe2GemTip('Viper Strike', text.gem('Viper Strike')!, { levels: gems['Viper Strike'], variant: v }))
    expect(at('1')).toEqual(expect.arrayContaining(['Cost: 5 Mana', 'Attack Speed: 85% of base', 'Attack Damage: 60%']))
    expect(at('20')).toEqual(expect.arrayContaining(['Cost: 40 Mana', 'Attack Damage: 217%']))
    // A spell has neither.
    expect(lines(poe2GemTip('Flameblast', text.gem('Flameblast')!, { levels: gems.Flameblast, variant: '1' })).some(l => l.startsWith('Attack'))).toBe(false)
  })

  // Guy (17 Dec): Earthshatter's tooltip in the game has Slam and Explosion tabs.
  it("shows a skill's stat sets as the game's tabs", () => {
    const m = poe2GemTip('Earthshatter', text.gem('Earthshatter')!, { levels: gems.Earthshatter, variant: '18' })
    expect(m.tabs?.list.map(t => t.name)).toEqual(['Slam', 'Explosion'])
    const tabLines = (n: number) => m.tabs!.list[n].lines.map(l => l.map(p => p.text).join(''))
    expect(tabLines(0)).toEqual(expect.arrayContaining(['Earthen Pillar duration is 8 seconds', 'Limit 9 Earthen Pillars']))
    expect(tabLines(1)).toContain('Explosion radius is 2 metres')
    // The tabs take the place of the one list, which shows the first tab for
    // views that draw no tabs; no "Explosion ...:" prefixed lines.
    expect(m.sections[m.tabs!.at]).toBe(m.tabs!.list[0].lines)
    expect(lines(m).some(l => /Explosion Stat Suppress/.test(l))).toBe(false)
    // A one-set skill has none.
    expect(poe2GemTip('Flameblast', text.gem('Flameblast')!, { levels: gems.Flameblast, variant: '1' }).tabs).toBeUndefined()
    // A first set the game gives no name is called by the gem's.
    expect(poe2GemTip('Ice Nova', text.gem('Ice Nova')!, { levels: gems['Ice Nova'], variant: '1' }).tabs?.list[0].name).toBe('Ice Nova')
  })

  it('says which weapons a skill needs', () => {
    const m = poe2GemTip('Cyclone', text.gem('Cyclone')!, { levels: gems.Cyclone, variant: '1' })
    const req = m.sections.flat().find(l => l[0]?.text === 'Requires: ')
    expect(req?.[1].text).toBe('Dual Swords, Two Hand Sword')
    // Guy's screenshot: a requirement with no string of its own names its classes.
    expect(gems.Earthshatter.weapons).toEqual(['One Hand Mace, Two Hand Mace'])
  })

  // Guy's Rapid Attacks III (12 Dec): a gem Ctrl+Space offers with only its
  // name and description. Every PoE 2 gem the app lists must have the game's
  // numbers and the wiki's text; a 0.5 gem 1.0 removed is marked gone instead.
  it('has full tooltip data for every PoE 2 gem the app lists', () => {
    const items = fs.readFileSync(path.join(POE2_DATA, 'en/items.ndjson'), 'utf8').split('\n').filter(Boolean)
      .map(l => JSON.parse(l) as { name: string, namespace: string, gone?: boolean })
      .filter(i => i.namespace === 'GEM' && !i.gone)
    const names = [...new Set(items.map(i => i.name))]
    expect(names.length).toBeGreaterThan(800)
    expect(names.filter(n => !gems[n])).toEqual([])
    expect(names.filter(n => !text.gem(n))).toEqual([])
    // A skill gem has lines or a level table. A support has lines, or the game
    // gives it no stats at all (Daze, Hobble) and its description says it all.
    const thin = names.filter(n => {
      const g = text.gem(n)!
      const L = gems[n]
      if (g.class === 'support') return !(L.static?.length || L.levels?.['1']?.lines?.length || g.text)
      return !(L.static?.length || L.levels?.['1'])
    })
    expect(thin).toEqual([])
    // The removed ones really are gone from 1.0's gem table.
    expect(gems['Rapid Attacks III']).toBeUndefined()
    expect(gems['Rapid Attacks II']).toBeTruthy()
  })

  // Review (12 Dec): "Level 1" for a gem cut only from a level 13 uncut gem.
  it('with no level asked, starts at the lowest level the gem can be', () => {
    const tip = poe2GemTip('Flameblast', text.gem('Flameblast')!, { levels: gems.Flameblast })
    expect(tip.level).toEqual({ at: 13, min: 13, max: 40 })
    expect(lines(tip)).toContain('Deals 90 to 134 Fire Damage')
    expect(lines(tip).join('\n')).not.toMatch(/Numbers at level/)
    // "Level: 13" in its lines, as the game's skill tooltip has it.
    expect(lines(tip)).toContain('Level: 13')
    // A support whose numbers never change: no level bar, no level line.
    const daze = poe2GemTip('Daze', text.gem('Daze')!, { levels: gems.Daze, variant: '1' })
    expect(daze.level).toBeUndefined()
    expect(lines(daze).some(l => l.startsWith('Level:'))).toBe(false)
    // The uncut gem chip names that gem, for its art and tooltip.
    expect(tip.source?.item).toBe('Uncut Skill Gem')
    // A support: the Uncut Support Gem at its tier (Guy's example, Magnified Area I and II).
    expect(poe2GemTip('Magnified Area I', text.gem('Magnified Area I')!).source).toMatchObject({ text: 'Uncut Support Gem', item: 'Uncut Support Gem', level: 1 })
    expect(poe2GemTip('Magnified Area II', text.gem('Magnified Area II')!).source?.level).toBe(3)
    // The badge's sentence also shows as a dim line in the body, since the hover tooltip can't show its title.
    expect(lines(poe2GemTip('Magnified Area II', text.gem('Magnified Area II')!))).toContain('Cut from an Uncut Support Gem of level 3 or higher')
    // A skill no uncut gem makes in 1.0: no badge, a line saying why instead.
    expect(daze.source?.item).toBeUndefined()
    expect(lines(daze)).toContain('No uncut gem makes it in 1.0: an item, your ascendancy or a passive grants it, or it left the gem list')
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
    // With its Int, as the game words it (an early access Spark said 155 at 90,
    // testing/fixtures/poe2/SkillGemSockets.txt; 1.0's is 157).
    expect(lines(poe2GemTip('Spark', text.gem('Spark')!, { levels, variant: '20' }))).toContain('Requires: Level 90, 157 Int')
    expect(lines(poe2GemTip('Spark', text.gem('Spark')!, { levels, variant: '10' }))).toContain('Requires: Level 36, 65 Int')
    // A corrupted 21 needs what 20 does (the table ends at 20).
    expect(lines(poe2GemTip('Spark', text.gem('Spark')!, { levels, variant: '21c' }))).toContain('Requires: Level 90, 157 Int')
    // A lineage support needs only its level, though the game files give it a
    // split: "Requires: Level 65" (testing/fixtures/poe2/LineageSupportGem.txt).
    expect(gems["Ahn's Citadel"].attributes?.some(Boolean)).toBe(true)
    expect(lines(poe2GemTip("Ahn's Citadel", text.gem("Ahn's Citadel")!, { levels: gems["Ahn's Citadel"] })).filter(l => l.startsWith('Requires'))).toEqual(['Requires: Level 65'])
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
