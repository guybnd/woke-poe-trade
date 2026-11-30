// PoE 2 mod tiers and weights from poe2db (scripts/build-poe2-mod-tiers.mjs).
import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { Poe2ModTiers, template, type Poe2ModTierFile } from '@/assets/data/poe2/mod-tiers'
// @ts-expect-error plain .mjs build script
import { modsView, plain, addTiers, template as buildTemplate } from '../../scripts/build-poe2-mod-tiers.mjs'

const file = JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/mod-tiers.json'), 'utf8')) as Poe2ModTierFile
const data = new Poe2ModTiers(file)
const base = (name: string, category: string, tags: string[] = []) => ({ name, category, tags })

describe('PoE 2 mod tiers', () => {
  it('finds the kind of gear a base rolls as', () => {
    expect(data.kindOf(base('Soldier Cuirass', 'Body Armour', ['str_armour', 'ezomyte_basetype']))).toBe('Body_Armours_str')
    expect(data.kindOf(base('Rider Bow', 'Bow', ['bow']))).toBe('Bows')
    expect(data.kindOf(base('Time-Lost Ruby', 'Jewel', ['jewel']))).toBe('Time-Lost_Ruby')
    expect(data.kindOf(base('Ultimate Mana Flask', 'Flask'))).toBe('Mana_Flasks')
    expect(data.kindOf(base('Ultimate Life Flask', 'Flask'))).toBe('Life_Flasks')
    expect(data.kindOf(base('Topaz Charm', 'Charm'))).toBe('Charms')
    expect(data.kindOf(base('Crude Shield', 'Shield', ['str_armour', 'str_shield']))).toBe('Shields_str')
    expect(data.kindOf(base('Chaos Orb', 'Currency'))).toBeNull()
  })

  // The tiers the game's advanced copy shows on testing/fixtures/poe2/ArmourHighValueRareItem.txt.
  it('numbers tiers as the game does', () => {
    const kind = 'Body_Armours_str'
    expect(data.find(kind, 'Impenetrable', 'prefix')?.tier).toBe(1)
    expect(data.find(kind, 'Hardened', 'prefix')?.tier).toBe(1)
    expect(data.find(kind, 'Unmoving', 'prefix')?.tier).toBe(2)
    expect(data.find(kind, 'of the Titan', 'suffix')?.tier).toBe(1)
    // One family holds bleed, poison and ignite duration: each is its own ladder.
    expect(data.find(kind, 'of Allaying', 'suffix')?.tier).toBe(3)
    const top = data.find(kind, 'Impenetrable')!
    expect(top.tiers).toBeGreaterThanOrEqual(top.tier)
    expect(top.text).toMatch(/% increased Armour$/)
  })

  it('gives a roll chance from the weights', () => {
    const kind = 'Body_Armours_str'
    const top = data.find(kind, 'Impenetrable')!
    const p = data.chance(kind, top, 82)!
    expect(p).toBeGreaterThan(0)
    expect(p).toBeLessThan(0.2)
    // Families already on the item leave the pool: the rest get likelier.
    expect(data.chance(kind, top, 82, ['IncreasedLife'])!).toBeGreaterThan(p)
    expect(data.chance(kind, top, top.level - 1)).toBe(0)
    // Flasks and charms come without weights.
    const flask = data.mods('Life_Flasks')[0]
    expect(data.chance('Life_Flasks', flask, 82)).toBeNull()
  })

  it('names the essences for a mod', () => {
    const life = data.mods('Body_Armours_str').find(m => /to maximum Life$/.test(m.text))!
    const ess = data.essences('Body_Armours_str', life.gen, life.family)
    expect(ess.length).toBeGreaterThan(0)
    expect(ess.some(e => /Essence of the Body/.test(e.essence))).toBe(true)
    expect(data.desecrated('Body_Armours_str').length).toBeGreaterThan(0)
  })
})

describe('build-poe2-mod-tiers', () => {
  it('reads poe2db mod text', () => {
    expect(plain('<span class=\'mod-value\'>+(25<span class="ndash">—</span>39)</span> to <a href="x">maximum Life</a>')).toBe('+(25-39) to maximum Life')
  })

  it('reads the ModsView block, braces in strings and all', () => {
    const html = '<script>new ModsView({"normal":[{"str":"a } b \\" {"}],"opt":{"tags":"x"}}); other()</script>'
    expect(modsView(html)).toEqual({ normal: [{ str: 'a } b " {' }], opt: { tags: 'x' } })
    expect(modsView('<p>none</p>')).toBeNull()
  })

  it('numbers tiers by gen, family and wording', () => {
    const texts = ['(10-20)% reduced Bleeding', '(21-30)% reduced Bleeding', '(5-9)% reduced Poison']
    const rows = [[2, 0, 10, 0], [2, 0, 40, 1], [2, 0, 30, 2]]
    addTiers(rows, (i: number) => texts[i])
    expect(rows.map(r => r[4])).toEqual([2, 1, 1])
  })

  it('takes numbers out of wording like the app does', () => {
    for (const t of ['+(25-39) to maximum Life', '(-10--5)% reduced Cost', 'Adds (1-2) to (3-4) Fire Damage', '+1 to Level of all Spell Skills']) {
      expect(buildTemplate(t)).toBe(template(t))
    }
  })
})
