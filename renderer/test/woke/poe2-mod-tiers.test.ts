// PoE 2 mod tiers and weights from poe2db (scripts/build-poe2-mod-tiers.mjs).
import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { Poe2ModTiers, template, itemLineWording, type Poe2ModTierFile } from '@/assets/data/poe2/mod-tiers'
// @ts-expect-error plain .mjs build script
import { modsView, plain, addTiers, ladderOf, weightOf, template as buildTemplate } from '../../scripts/build-poe2-mod-tiers.mjs'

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
    expect(data.find(kind, 'Impenetrable', { gen: 'prefix' })?.tier).toBe(1)
    expect(data.find(kind, 'Hardened', { gen: 'prefix' })?.tier).toBe(1)
    expect(data.find(kind, 'Unmoving', { gen: 'prefix' })?.tier).toBe(2)
    expect(data.find(kind, 'of the Titan', { gen: 'suffix' })?.tier).toBe(1)
    // One family holds bleed, poison and ignite duration: each is its own ladder.
    expect(data.find(kind, 'of Allaying', { gen: 'suffix' })?.tier).toBe(3)
    const top = data.find(kind, 'Impenetrable')!
    expect(top.tiers).toBeGreaterThan(top.tier)
    expect(top.text).toMatch(/% increased Armour$/)
  })

  it('keeps a ladder whole when its wording or mod id changes', () => {
    // testing/fixtures/poe2/RareWithImplicit.txt: "of the Wrestler" (Tier: 7).
    expect(data.find('Rings', 'of the Wrestler')).toMatchObject({ tier: 7, tiers: 8 })
    expect(data.find('Crossbows', 'of Bursting')).toMatchObject({ tier: 1, tiers: 2 })
    expect(data.find('Crossbows', 'of Shelling')).toMatchObject({ tier: 2, tiers: 2 })
  })

  it('finds desecrated mods with their tier', () => {
    const m = data.find('Amulets', 'of Amanamu')
    expect(m?.desecrated).toBe(true)
    expect(m?.tier).toBeGreaterThan(0)
  })

  it('tells apart mods that share a name by the item line', () => {
    const twins = data.mods('Time-Lost_Diamond').filter(m => m.name === 'of Potency')
    expect(twins.length).toBe(2)
    for (const t of twins) {
      const line = t.text.split('\n')[0].replace(/\+?\((-?[\d.]+)--?[\d.]+\)/g, '$1')
      expect(data.find('Time-Lost_Diamond', 'of Potency', { line })).toBe(t)
    }
  })

  it('gives a roll chance from the weights', () => {
    const kind = 'Body_Armours_str'
    const top = data.find(kind, 'Impenetrable')!
    const p = data.chance(kind, top, 82)!
    expect(p).toBeGreaterThan(0)
    expect(p).toBeLessThan(0.2)
    // Families already on the item leave the pool: the rest get likelier.
    expect(data.chance(kind, top, 82, ['IncreasedLife'])!).toBeGreaterThan(p)
    // Its own family taken: it can't roll.
    expect(data.chance(kind, top, 82, [top.family])).toBe(0)
    expect(data.chance(kind, top, top.level - 1)).toBe(0)
    // Pages poe2db gives no weights for.
    expect(data.chance('Life_Flasks', data.mods('Life_Flasks')[0], 82)).toBeNull()
    expect(data.mods('Claws').every(m => m.weight === 0)).toBe(true)
    // A top tier without a weight borrows its ladder's, flagged.
    expect(data.find('Bows', 'of the Vampire')).toMatchObject({ weight: 1000, guessed: true })
  })

  it('names the essences for a mod, once each', () => {
    const life = data.mods('Body_Armours_str').find(m => /to maximum Life$/.test(m.text))!
    const ess = data.essences('Body_Armours_str', life.gen, life.family)
    expect(ess.some(e => /Essence of the Body/.test(e.essence))).toBe(true)
    const all = file.classes.Body_Armours_str.essence
    expect(new Set(all.map(e => `${e[4]}|${e[3]}`)).size).toBe(all.length)
    expect(all.every(e => /\bEssence\b/.test(file.words[e[4]]))).toBe(true)
  })

  it('leaves out stat lines the game never prints', () => {
    expect(file.texts.filter(t => /\[[-\d, .]+\]/.test(t))).toEqual([])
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

  it('reads weights: strings are real, the number 1 is unknown', () => {
    expect(weightOf('1000')).toBe(1000)
    expect(weightOf('0')).toBe(0)
    expect(weightOf(1)).toBeNull()
  })

  it('numbers tiers by gen, family, and shared wording or mod id stem', () => {
    expect(ladderOf('ManaLeechLocal5')).toBe('ManaLeechLocal')
    expect(ladderOf('LocalIncreasedPhysicalDamageReductionRatingPercent8_')).toBe('LocalIncreasedPhysicalDamageReductionRatingPercent')
    // [gen, family, level, id, wording]
    const rows = [
      [2, 0, 10, 'ReducedBleedDuration1', 'bleed'],
      [2, 0, 40, 'ReducedBleedDuration2', 'bleed'],
      [2, 0, 30, 'ReducedPoisonDuration1', 'poison'],
      [2, 1, 20, 'AdditionalAmmo1', 'an additional bolt'],
      [2, 1, 60, 'AdditionalAmmo2', '# additional bolts'],
      [2, 2, 1, 'Strength1', 'str'],
      [2, 2, 55, 'StrengthOdd1', 'str'],
      [2, 2, 74, 'Strength8', 'str']
    ]
    addTiers(rows, (r: unknown[]) => ladderOf(r[3]), (r: unknown[]) => r[4])
    expect(rows.map(r => [r[5], r[6]])).toEqual([[2, 2], [1, 2], [1, 1], [2, 2], [1, 2], [3, 3], [2, 3], [1, 3]])
  })

  it('takes numbers out of wording like the app does', () => {
    for (const t of ['+(25-39) to maximum Life', '(-10--5)% reduced Cost', 'Adds (1-2) to (3-4) Fire Damage', '+1 to Level of all Spell Skills']) {
      expect(buildTemplate(t)).toBe(template(t))
    }
    expect(template('(-10--5)% reduced Cost')).toBe('#% reduced Cost')
    expect(itemLineWording('+70(70-86) to Armour (desecrated)')).toBe(template('+(76-95) to Armour'))
    expect(itemLineWording('48(50-46)% reduced Duration of Bleeding on You')).toBe(template('(46-50)% reduced Duration of Bleeding on You'))
  })
})
