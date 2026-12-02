// The game-file reader behind tips/base-extras.json, on small game-table
// samples, and the Path of Building reader behind tips/unique-extras.json.
import { describe, expect, it } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { baseExtras } from '../../scripts/build-base-extras.mjs'
import { parseUnique, uniquesIn } from '../../scripts/build-unique-extras.mjs'
import * as parser from '../../../scripts/game-data/stat-descriptions.mjs'
import * as statText from '../../../scripts/game-data/stat-text.mjs'
import * as modText from '../../../scripts/game-data/mod-text.mjs'

const { parseStatDescriptions } = parser as any
const { wordings } = statText as any
const { modValues } = modText as any

const file = (...entries: string[][]) => parseStatDescriptions(entries.map(e => ['description', ...e, ''].join('\n')).join('\n'))
// The file order is the order lines show in game: maximum resistance first.
const TEXT = wordings([file(
  ['\t1 base_maximum_fire_damage_resistance_%', '\t1', '\t\t# "{0:+d}% to maximum [Resistances|Fire Resistance]"'],
  ['\t1 base_fire_damage_resistance_%', '\t1', '\t\t# "{0:+d}% to [Resistances|Fire Resistance]"'],
  ['\t1 base_chaos_damage_resistance_%', '\t1', '\t\t# "{0:+d}% to Chaos Resistance"'],
  ['\t1 base_additional_physical_damage_reduction_%', '\t1', '\t\t# "{0}% additional Physical Damage Reduction"'],
  ['\t1 local_display_self_crushed', '\t1', '\t\t# "You are Crushed"'],
  ['\t1 movement_velocity_+%', '\t1', '\t\t1|# "{0}% increased Movement Speed"'],
  ['\t1 onslaught_flag', '\t1', '\t\t# "Onslaught"'],
  ['\t1 max_frenzy_charges', '\t1', '\t\t# "{0:+d} to Maximum Frenzy Charges"'],
  ['\t1 stun_duration_+%', '\t1', '\t\t1|# "{0}% increased Stun Duration on Enemies"'],
  ['\t2 attack_minimum_added_physical_damage attack_maximum_added_physical_damage', '\t1', '\t\t# # "Adds {0} to {1} Physical Damage to Attacks"']
)])
const TINCTURE = wordings([file(['\t1 chance_to_ignite_%_with_tinctured_weapons', '\t1', '\t\t# "{0}% chance to Ignite with Melee Weapons"'])])

const STATS = ['base_maximum_fire_damage_resistance_%', 'base_fire_damage_resistance_%', 'base_chaos_damage_resistance_%',
  'base_additional_physical_damage_reduction_%', 'local_display_self_crushed', 'movement_velocity_+%', 'onslaught_flag',
  'max_frenzy_charges', 'stun_duration_+%', 'attack_minimum_added_physical_damage', 'attack_maximum_added_physical_damage',
  'chance_to_ignite_%_with_tinctured_weapons']
const s = (id: string) => STATS.indexOf(id)
const mod = (Id: string, ...stats: Array<[string, number, number]>) => ({
  Id, BuffTemplate1: null, ...Object.fromEntries(stats.flatMap(([id, min, max], i) => [[`StatsKey${i + 1}`, s(id)], [`Stat${i + 1}Min`, min], [`Stat${i + 1}Max`, max]]))
})
const MODS = [
  mod('ChaosResist', ['base_chaos_damage_resistance_%', 13, 19]),
  mod('FireAndLightning', ['base_fire_damage_resistance_%', 12, 16]),
  mod('FireOnly', ['base_fire_damage_resistance_%', 20, 30]),
  { ...mod('Crushed', ['local_display_self_crushed', 1, 1], ['base_additional_physical_damage_reduction_%', -15, -15], ['base_chaos_damage_resistance_%', 3, 3]), BuffTemplate1: 0 },
  mod('Frenzy', ['max_frenzy_charges', 1, 1]),
  mod('OldStun', ['stun_duration_+%', 25, 35]),
  mod('NewAdds', ['attack_minimum_added_physical_damage', 7, 9], ['attack_maximum_added_physical_damage', 13, 16]),
  mod('RoyaleFire', ['base_fire_damage_resistance_%', 40, 50]),
  mod('Ignite', ['chance_to_ignite_%_with_tinctured_weapons', 25, 25])
]
const m = (Id: string) => MODS.findIndex(x => x.Id === Id)
const CLASSES = [{ Id: 'Ring' }, { Id: 'UtilityFlask' }, { Id: 'Tincture' }, { Id: 'Quiver' }, { Id: 'Helmet' }, { Id: 'Amulet' }, { Id: 'Map' }, { Id: 'Jewel' }]
const c = (Id: string) => CLASSES.findIndex(x => x.Id === Id)
const base = (Name: string, Id: string, cls: string, implicits: string[] = [], enchants: string[] = []) =>
  ({ Name, Id, ItemClassesKey: c(cls), Implicit_ModsKeys: implicits.map(m), TalismanEnchants: enchants.map(m) })
const BASES = [
  base('Amethyst Ring', 'Metadata/Items/Rings/Ring10', 'Ring', ['ChaosResist']),
  base('Two-Stone Ring', 'Metadata/Items/Rings/Ring12', 'Ring', ['FireAndLightning']),
  base('Two-Stone Ring', 'Metadata/Items/Rings/Ring13', 'Ring', ['FireOnly']),
  base('Two-Stone Ring', 'Metadata/Items/Rings/Ring14', 'Ring', ['FireOnly']),
  base('Ruby Flask', 'Metadata/Items/Flasks/FlaskUtility2', 'UtilityFlask'),
  base('Silver Flask', 'Metadata/Items/Flasks/FlaskUtility14', 'UtilityFlask'),
  base('Ashbark Tincture', 'Metadata/Items/Tinctures/TinctureIgnite', 'Tincture'),
  base('Ashbark Tincture', 'Metadata/Items/Tinctures/Tincture4', 'Tincture', ['Ignite']),
  base('Blunt Arrow Quiver', 'Metadata/Items/Quivers/Quiver4', 'Quiver', ['OldStun']),
  base('Blunt Arrow Quiver', 'Metadata/Items/Quivers/QuiverNew4', 'Quiver', ['NewAdds']),
  base('Cured Quiver', 'Metadata/Items/Quivers/Quiver1', 'Quiver', ['OldStun']),
  base('Amethyst Ring', 'Metadata/Items/Rings/RingRoyale5', 'Ring', ['RoyaleFire']),
  base('Atonement Mask', 'Metadata/Items/Armours/Helmets/HelmetDexInt11', 'Helmet', ['Crushed']),
  base('Cobra Talisman', 'Metadata/Items/Amulets/Talismans/Talisman1_1', 'Amulet', ['Frenzy']),
  base('Cobra Talisman', 'Metadata/Items/Amulets/Talismans/TalismanSnake', 'Amulet', [], ['Frenzy']),
  base('Avian Twins Talisman', 'Metadata/Items/Amulets/Talismans/Talisman2_6_1', 'Amulet', ['ChaosResist']),
  base('Pit of the Chimera Map', 'Metadata/Items/Maps/MapGuardianChimera', 'Map', ['ChaosResist']),
  base('Crimson Jewel', 'Metadata/Items/Jewels/JewelStr', 'Jewel')
]
const b = (Name: string, Id: string) => BASES.findIndex(x => x.Name === Name && x.Id.endsWith(Id))
const TABLES = {
  bases: BASES,
  classes: CLASSES,
  mods: MODS,
  stats: STATS.map(Id => ({ Id })),
  flasks: [
    { BaseItemTypesKey: b('Ruby Flask', 'FlaskUtility2'), LifePerUse: 0, ManaPerUse: 0, RecoveryTime: 80, BuffDefinitionsKey: 0, BuffStatValues: [40, 5] },
    { BaseItemTypesKey: b('Silver Flask', 'FlaskUtility14'), LifePerUse: 0, ManaPerUse: 0, RecoveryTime: 60, BuffDefinitionsKey: 1, BuffStatValues: [] }
  ],
  charges: [
    { BaseItemTypesKey: 'Metadata/Items/Flasks/FlaskUtility2', MaxCharges: 50, PerCharge: 20 },
    { BaseItemTypesKey: 'Metadata/Items/Flasks/FlaskUtility14', MaxCharges: 60, PerCharge: 40 }
  ],
  buffs: [
    { StatsKeys: [s('base_fire_damage_resistance_%'), s('base_maximum_fire_damage_resistance_%')], GrantedFlags: [] },
    { StatsKeys: [], GrantedFlags: [s('onslaught_flag')] }
  ],
  tinctures: [{ BaseItem: b('Ashbark Tincture', 'Tincture4'), DebuffInterval: 600, Cooldown: 7000 }],
  templates: [{ StatsKey: [s('base_additional_physical_damage_reduction_%')] }]
}

describe('base extras', () => {
  const out = baseExtras(TABLES, TEXT, TINCTURE, modValues)
  it('words an implicit with its roll range', () => {
    expect(out['Amethyst Ring']).toEqual({ im: ['+(13-19)% to Chaos Resistance'] })
  })
  it("reads a flask's recovery, charges and buff, its lines in the game's order", () => {
    expect(out['Ruby Flask'].fl).toEqual({ d: 8, u: 20, x: 50, b: ['+5% to maximum Fire Resistance', '+40% to Fire Resistance'] })
    expect(out['Silver Flask'].fl).toEqual({ d: 6, u: 40, x: 60, b: ['Onslaught'] })
  })
  it("reads a tincture from its own description file, skipping the base's unused copy", () => {
    expect(out['Ashbark Tincture']).toEqual({ im: ['25% chance to Ignite with Melee Weapons'], tc: { mb: 0.6, cd: 7 } })
  })
  it('skips Battle Royale copies and the old quiver a reworked one replaced', () => {
    expect(out['Blunt Arrow Quiver']).toEqual({ im: ['Adds (7-9) to (13-16) Physical Damage to Attacks'] })
    expect(out['Cured Quiver']).toEqual({ im: ['(25-35)% increased Stun Duration on Enemies'] })
  })
  it("leaves out the stats of a buff the mod applies (Crushed's own Physical Damage Reduction)", () => {
    expect(out['Atonement Mask'].im).toEqual(['+3% to Chaos Resistance', 'You are Crushed'])
  })
  // Base ranks' tooltips (Guy, 2026-12-01): every base shows its implicits.
  it('lists each implicit of a name several bases share, once each', () => {
    expect(out['Two-Stone Ring']).toEqual({ iv: [['+(12-16)% to Fire Resistance'], ['+(20-30)% to Fire Resistance']] })
  })
  it("reads a 3.30 talisman's enchant, not its old numbered copy's implicit too", () => {
    expect(out['Cobra Talisman']).toEqual({ en: ['+1 to Maximum Frenzy Charges'] })
    expect(out['Avian Twins Talisman']).toEqual({ im: ['+(13-19)% to Chaos Resistance'] })
  })
  it('covers gear classes only, and leaves out a base with nothing to add', () => {
    expect(out['Pit of the Chimera Map']).toBeUndefined()
    expect(out['Crimson Jewel']).toBeUndefined()
  })
})

describe('base extras data', () => {
  const data = JSON.parse(fs.readFileSync(path.join(__dirname, '../../public/data/tips/base-extras.json'), 'utf8'))
  it('has the game-file implicits, flasks and tinctures', () => {
    expect(data['Amethyst Ring'].im).toEqual(['+(13-19)% to Chaos Resistance'])
    expect(data['Quicksilver Flask'].fl).toEqual({ d: 6, u: 30, x: 60, b: ['40% increased Movement Speed'] })
    expect(data['Divine Life Flask'].fl).toEqual({ l: 2400, d: 3.5, u: 15, x: 45 })
    expect(data['Prismatic Tincture'].tc).toEqual({ mb: 0.7, cd: 8 })
    expect(data['Atonement Mask'].im).toEqual(['+3% to maximum Chaos Resistance', 'You are Crushed'])
    expect(data['Two-Stone Ring'].iv).toHaveLength(3)
    expect(Object.keys(data).length).toBeGreaterThan(600)
  })
})

describe('unique extras', () => {
  it('splits implicits from mods and drops the headers', () => {
    const u = parseUnique(`Corpse Rose
Imbued Wand
League: Covens
Source: Drops from a boss
Implicits: 1
(33-37)% increased Spell Damage
{tags:caster}(20-30)% increased Cast Speed`)!
    expect(u).toEqual({ name: 'Corpse Rose', b: 'Imbued Wand', v: [{ i: ['(33-37)% increased Spell Damage'], e: ['(20-30)% increased Cast Speed'] }] })
  })
  it("keeps the last variant's lines and the lines every variant has", () => {
    const u = parseUnique(`Old Thing
Leather Belt
Variant: Pre 3.0
Variant: Current
Implicits: 0
{variant:1}10% old line
{variant:2}20% new line
Fixed line
Corrupted`)!
    expect(u.v).toEqual([{ i: [], e: ['20% new line', 'Fixed line'] }])
  })
  it('makes each copy of a pick-one unique a named variant', () => {
    const u = parseUnique(`String of Servitude
Heavy Belt
Variant: Life
Variant: Item Rarity
Implicits: 2
{variant:1}+(60-80) to maximum Life
{variant:2}(30-40)% increased Rarity of Items found
Implicit Modifier magnitudes are tripled`)!
    expect(u.v).toEqual([
      { i: [], e: ['Implicit Modifier magnitudes are tripled'] },
      { n: 'Life', i: ['+(60-80) to maximum Life'], e: ['Implicit Modifier magnitudes are tripled'] },
      { n: 'Item Rarity', i: ['(30-40)% increased Rarity of Items found'], e: ['Implicit Modifier magnitudes are tripled'] }
    ])
  })
  it('finds every block in a file', () => {
    expect(uniquesIn('return {\n[[\nA\nRing\nImplicits: 0\nx\n]], [[\nB\nBelt\nImplicits: 0\ny\n]]\n}').map(u => u.name)).toEqual(['A', 'B'])
  })
})
