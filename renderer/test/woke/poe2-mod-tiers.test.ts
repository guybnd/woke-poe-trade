// PoE 2 mod tiers from the game's own files, weights from poe2db (scripts/build-poe2-mod-tiers.mjs).
import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { Poe2ModTiers, template, itemLineWording, type Poe2ModTierFile } from '@/assets/data/poe2/mod-tiers'
import { modsView, plain, addTiers, ladderOf, weightOf, template as buildTemplate, buildPoe2ModTiers, pageWeights, weighted, compare, keepWeights, KINDS } from '../../scripts/build-poe2-mod-tiers.mjs'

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
    // A weapon it has none for: worked out (poe2-weights.mjs), flagged. A mod for an attribute the weapon doesn't ask for is never likelier.
    expect(data.mods('Claws').every(m => m.weight > 0 && m.guessed)).toBe(true)
    // A top tier without a weight borrows its ladder's, flagged.
    // (1.0.0.5: Occultist's, the focus's top Spell Damage, borrows its ladder's 1000.)
    expect(data.find('Foci', "Occultist's")).toMatchObject({ weight: 1000, guessed: true })
  })

  it('names the essences for a mod, once each', () => {
    const life = data.mods('Body_Armours_str').find(m => /to maximum Life$/.test(m.text))!
    const ess = data.essences('Body_Armours_str', life.gen, life.family)
    expect(ess.some(e => /Essence of the Body/.test(e.essence))).toBe(true)
    const all = file.classes.Body_Armours_str.essence
    // Once per side: Essence of the Abyss adds a prefix or a suffix, one row each.
    expect(new Set(all.map(e => `${e[0]}|${e[4]}|${e[3]}`)).size).toBe(all.length)
    expect(all.every(e => /\bEssence\b/.test(file.words[e[4]]))).toBe(true)
  })

  it('keeps every kind\'s essences, the random-outcome ones too', () => {
    const names = (kind: string) => new Set(file.classes[kind].essence.map(e => file.words[e[4]]))
    // 1.0 split shields into three item classes: each kind still finds its essences.
    for (const kind of ['Shields_str', 'Shields_str_dex', 'Shields_str_int', 'Bucklers']) expect(names(kind).size, kind).toBeGreaterThan(10)
    // Essences that roll one of several mods (OutcomeMods): the Infinite on amulets, the Abyss on belts.
    expect(names('Amulets')).toContain('Essence of the Infinite')
    expect(names('Belts')).toContain('Essence of the Abyss')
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

// Things the game's own files say that poe2db's pages had wrong or missing.
describe('PoE 2 mod tiers from the game files', () => {
  it('comes from the game files', () => {
    expect(file.source).toMatch(/^game files \d+\.\d+/)
  })

  it('rolls minion life recovery on life flasks only', () => {
    // Mods FlaskHealsMinions1-5 spawn on life_flask only; poe2db listed them on mana flasks too.
    expect(data.mods('Life_Flasks').some(m => /Life Recovery to Minions/.test(m.text))).toBe(true)
    expect(data.mods('Mana_Flasks').some(m => /Life Recovery to Minions/.test(m.text))).toBe(false)
  })

  it('gives the cannon its own mods, and files 1.0 shields by their tags', () => {
    expect(data.kindOf(base('Trarthan Cannon', 'Crossbow', ['cannon', 'crossbow', 'ranged', 'two_hand_weapon', 'twohand', 'weapon']))).toBe('Cannons')
    expect(data.kindOf(base('Tense Crossbow', 'Crossbow', ['crossbow', 'ranged', 'two_hand_weapon', 'twohand', 'weapon']))).toBe('Crossbows')
    expect(data.mods('Cannons').some(m => /^Grenade Skills/.test(m.text))).toBe(true)
    // 1.0 lets any crossbow roll the grenade cooldown use suffixes; the extra grenade
    // projectiles stay the cannon's own.
    expect(data.mods('Crossbows').some(m => /^Grenade Skills Fire/.test(m.text))).toBe(false)
    expect(data.mods('Cannons').some(m => /^Grenade Skills Fire/.test(m.text))).toBe(true)
    expect(data.mods('Cannons').some(m => m.weight > 0)).toBe(true)
    // 1.0 split shields into Tower Shields, Targes and Crest Shields, and made the
    // Venerable Defender (0.5's one str/dex buckler) a Targe: the app files them all as
    // Shield, told apart by their tags, so it rolls the str/dex shields' mods.
    expect(data.kindOf(base('Runemastered Venerable Defender', 'Shield', ['str_dex_armour', 'str_dex_shield']))).toBe('Shields_str_dex')
    expect(data.kindOf(base('Blazon Crest Shield', 'Shield', ['str_int_armour', 'str_int_shield']))).toBe('Shields_str_int')
    expect(data.kindOf(base('Splintered Tower Shield', 'Shield', ['str_armour', 'str_shield']))).toBe('Shields_str')
    expect(data.kindOf(base('Leather Buckler', 'Buckler', ['dex_armour', 'dex_shield', 'buckler']))).toBe('Bucklers')
    expect(data.mods('Bucklers').some(m => /to Strength$/.test(m.text))).toBe(false)
    expect(data.file.classes.Bucklers_str_dex).toBeUndefined()
  })

  it('words Time-Lost jewel mods as the game does', () => {
    expect(data.find('Time-Lost_Ruby', 'Armoured')?.text).toMatch(/^Small Passive Skills in Radius also grant \(\d+-\d+\)% increased Armour$/)
    // All but the jewel's own mods (its radius, the effect of passives in it).
    const own = data.mods('Time-Lost_Diamond').filter(m => !/^(Small|Notable) Passive Skills in Radius also grant /.test(m.text))
    expect(own.map(m => m.text).every(t => /Radius/.test(t))).toBe(true)
    expect(own.length).toBeLessThanOrEqual(4)
  })
})

describe('buildPoe2ModTiers', () => {
  // A tiny game: rings with two life tiers, a radius jewel mod and essences.
  const wording = (string: string, extra = {}) => ({ condition: [{}], format: ['#'], index_handlers: [[]], string, ...extra })
  const tr = (id: string, ...English: object[]) => ({ ids: [id], English })
  const mod = (id: string, o: object) => ({ id, domain: 1, gen: 1, level: 1, name: id, families: ['F'], stats: [], spawn: [], essenceOnly: false, ...o })
  const raw = {
    stat_translations: [
      // A gem's quality wording comes first in the file: mods never take it.
      tr('life', wording('quality {0}', { gem_quality: true }), wording('+{0} to maximum Life')),
      tr('armour_pct', wording('{0}% increased Armour')),
      tr('display_attr', wording('+{0} to Strength, Dexterity or Intelligence'))
    ],
    radiusWording: { small: 'Small Passive Skills in Radius also grant {0}', notable: 'Notable Passive Skills in Radius also grant {0}' },
    bases: [
      { id: 'a', name: 'Iron Ring', cls: 'Ring', domain: 1, tags: ['ring'] },
      { id: 'j', name: 'Time-Lost Ruby', cls: 'Jewel', domain: 11, tags: ['jewel', 'radius_jewel'] }
    ],
    mods: {
      Life1: mod('Life1', { name: 'Hale', families: ['IncreasedLife'], stats: [{ id: 'life', min: 10, max: 19 }], spawn: [{ tag: 'ring', weight: 1 }] }),
      Life2: mod('Life2', { level: 20, name: 'Healthy', families: ['IncreasedLife'], stats: [{ id: 'life', min: 20, max: 29 }], spawn: [{ tag: 'ring', weight: 1 }] }),
      // The Genesis Tree's pools: on a ring with the tag; one off on rings (a belt's) stays out.
      GenSpell: mod('GenSpell', { name: 'Apprentice', families: ['SpellDamage'], stats: [{ id: 'armour_pct', min: 6, max: 9 }], spawn: [{ tag: 'belt', weight: 0 }, { tag: 'genesis_tree_caster', weight: 1 }, { tag: 'default', weight: 0 }] }),
      GenMinion: mod('GenMinion', { name: 'Leader', families: ['MinionLife'], level: 30, stats: [{ id: 'life', min: 30, max: 39 }], spawn: [{ tag: 'belt', weight: 0 }, { tag: 'genesis_tree_minion', weight: 1 }, { tag: 'default', weight: 0 }] }),
      GenBeltOnly: mod('GenBeltOnly', { name: 'Flasked', families: ['SpellDamageDuringFlask'], stats: [{ id: 'life', min: 1, max: 2 }], spawn: [{ tag: 'ring', weight: 0 }, { tag: 'genesis_tree_caster', weight: 1 }, { tag: 'default', weight: 0 }] }),
      NoRing: mod('NoRing', { stats: [{ id: 'life', min: 1, max: 1 }], spawn: [{ tag: 'ring', weight: 0 }, { tag: 'default', weight: 1 }] }),
      JewelArmour: mod('JewelArmour', { domain: 11, name: 'Armoured', radius: 'small', stats: [{ id: 'armour_pct', min: 2, max: 3 }], spawn: [{ tag: 'radius_jewel', weight: 1 }] }),
      EssLife: mod('EssLife', { gen: 2, level: 33, families: ['Strength'], stats: [{ id: 'life', min: 5, max: 5 }] }),
      EssDisplay: mod('EssDisplay', { stats: [{ id: 'display_attr', min: 17, max: 20 }] })
    },
    essences: [
      { essence: 'Essence of the Infinite', classes: ['Ring'], mod: 'EssLife', display: 'EssDisplay' },
      { essence: 'Essence of the Abyss', classes: ['Ring'], mod: 'EssLife', text: 'Mark of the Abyssal Lord' },
      { essence: 'Runic Alloy', classes: ['Ring'], mod: 'EssLife' }
    ]
  }
  const page = '<script>new ModsView({"normal":[{"hover":"?s=Data%5CMods%2FLife2","DropChance":"800","Name":"Healthy","Level":"20"}]})</script>'
  const built = buildPoe2ModTiers(raw, (kind: string) => kind === 'Rings' ? pageWeights(page) : null)
  const rows = (kind: string, part = 'mods') => (built.classes[kind]?.[part] ?? []).map((r: number[]) => [built.words[r[4]], built.texts[r[3]], ...r.slice(5)])

  it('places mods by their spawn tags, tiers them and words them', () => {
    // Life1 has no weight on poe2db: it borrows its ladder's, flagged.
    expect(rows('Rings')).toEqual([['Hale', '+(10-19) to maximum Life', 800, 2, 2, 1], ['Healthy', '+(20-29) to maximum Life', 800, 1, 2]])
  })

  it("reads weights by name, level and family when poe2db's link hides the mod id (December 2026)", () => {
    const hidden = '<script>new ModsView({"normal":[' +
      '{"hover":"?s=LZ4ujEwczH6dppHQ5f","DropChance":"800","Name":"Healthy","Level":"20","ModFamilyList":["IncreasedLife"]},' +
      '{"hover":"?s=LZ4ujEwczH6dppHQ5g","DropChance":"1000","Name":"Healthy","Level":"20","ModFamilyList":["Other"]},' +
      '{"hover":"?s=LZ4ujEwczH6dppHQ5h","DropChance":"600","Name":"Hale","Level":"1","ModFamilyList":["IncreasedLife"]}]})</script>'
    const b = buildPoe2ModTiers(raw, (kind: string) => kind === 'Rings' ? pageWeights(hidden) : null)
    expect(b.classes.Rings.mods.map((r: number[]) => [b.words[r[4]], r[5]])).toEqual([['Hale', 600], ['Healthy', 800]])
    expect(weighted(b)).toBe(2)
    expect(weighted(buildPoe2ModTiers(raw))).toBe(0)
  })

  it('adds the radius wording to Time-Lost jewel mods', () => {
    expect(rows('Time-Lost_Ruby')).toEqual([['Armoured', 'Small Passive Skills in Radius also grant (2-3)% increased Armour', 0, 1, 1]])
    expect(built.classes.Ruby).toBeUndefined()
  })

  it('shows an essence by its display mod or its own line, and lists alloys apart', () => {
    expect(rows('Rings', 'essence')).toEqual([['Essence of the Infinite', '+(17-20) to Strength, Dexterity or Intelligence'], ['Essence of the Abyss', 'Mark of the Abyssal Lord']])
    expect(built.classes.Rings.essence[0].slice(0, 3)).toEqual([2, built.words.indexOf('Strength'), 33])
    expect(rows('Rings', 'alloy')).toEqual([['Runic Alloy', '+5 to maximum Life']])
    // A kind no alloy goes on has no list.
    expect(built.classes['Time-Lost_Ruby'].alloy).toBeUndefined()
  })

  it("lists the Genesis Tree's pools on the kinds it births, not the ones off on that kind", () => {
    const genesis = (built.classes.Rings.pools ?? []).map((r: number[]) => [built.words[r[4]], built.texts[r[3]], built.words[r[7]]])
    expect(genesis).toEqual([['Apprentice', '(6-9)% increased Armour', 'Genesis Caster'], ['Leader', '+(30-39) to maximum Life', 'Genesis Minion']])
    expect(built.classes['Time-Lost_Ruby'].pools).toBeUndefined()
  })

  it('lists kinds the game has no bases for', () => {
    expect(built.missing).toContain('Amulets')
  })

  it('compares two files by tier', () => {
    const before = { texts: built.texts, words: built.words, classes: built.classes }
    expect(compare(before, before).gone).toEqual([])
    const after = { ...before, classes: { ...built.classes, Rings: { ...built.classes.Rings, mods: built.classes.Rings.mods.slice(1) } } }
    expect(compare(before, after).gone).toEqual(['Rings P|IncreasedLife|1|Hale "+(10-19) to maximum Life"'])
  })

  // December 2026: poe2db swapped its shield pages' and some weapons' Critical
  // Hit Chance weights for placeholders; a rebuild keeps the old weights.
  it("keeps the previous file's own weight where poe2db's page now has none", () => {
    const previous = {
      words: ['Strength', 'of the Brute', 'Life', 'Hale'],
      classes: { Shields_str: { mods: [[2, 0, 1, 0, 1, 1000, 1, 8], [1, 2, 1, 0, 3, 500, 1, 8, 1]] } }
    }
    const page = new Map<string, number | null>([['of the Brute|1|Strength', null], ['Other|1', 250]])
    const w = keepWeights(page, previous, 'Shields_str')!
    expect(w.get('of the Brute|1|Strength')).toBe(1000)
    expect(w.get('of the Brute|1')).toBe(1000)
    // A borrowed weight (flag at 8) isn't kept; the page's own weight wins.
    expect(w.get('Hale|1|Life')).toBeUndefined()
    expect(w.get('Other|1')).toBe(250)
    page.set('of the Brute|1|Strength', 800)
    expect(w.get('of the Brute|1|Strength')).toBe(800)
    // Nothing to keep: the page as it is.
    expect(keepWeights(page, null, 'Shields_str')).toBe(page)
  })

  it("reads 1.0's shield pages by poe2db's new names", () => {
    expect(['Shields_str', 'Shields_str_dex', 'Shields_str_int'].map(k => (KINDS as Record<string, { page?: string }>)[k].page)).toEqual(['Tower_Shields', 'Targes', 'Crest_Shields'])
  })

  it('ships weights for Daggers and keeps them for shields (data rebuilt 2026-12-20 from 1.0.0.5.3)', () => {
    const file = JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/mod-tiers.json'), 'utf8')) as Poe2ModTierFile
    const share = (kind: string) => { const m = file.classes[kind].mods; return m.filter(r => r[5] > 0).length / m.length }
    expect(share('Daggers')).toBe(1)
    for (const k of ['Shields_str', 'Shields_str_dex', 'Shields_str_int']) expect(share(k)).toBeGreaterThan(0.9)
    // Traps take the Battle, Haste and Seeking essences; of Ulaman's penalty is "reduced".
    expect(file.classes.Traps.essence.map(r => file.words[r[4]])).toEqual(expect.arrayContaining(['Essence of Battle', 'Perfect Essence of Haste', 'Essence of Seeking']))
    expect(file.classes.One_Hand_Swords.desecrated.map(r => file.texts[r[3]])).toContain('(14-22)% reduced Movement Speed Penalty while Readied')
  })
})
