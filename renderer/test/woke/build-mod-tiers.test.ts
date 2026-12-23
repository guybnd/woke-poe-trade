// scripts/build-mod-tiers.mjs: mod tiers from the game's data (RePoE), in the
// same shape the poedb build had, and the shipped file it made.
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import * as script from '../../scripts/build-mod-tiers.mjs'
import { tiersOfMods } from '@/web/woke/ui/tooltip/mod-tiers'
import type { TierData } from '@/web/woke/ui/tooltip/mod-tiers'

// The build script is plain JS: its inferred types are too narrow for fixtures.
const { modText, sources, buildModTiers, carryOver, compare, CARRIED } = script as any

const tr = (ids: string[], English: unknown[]) => ({ ids, English })
const en = (string: string, format: string[], handlers: string[][] = format.map(() => []), condition: unknown[] = format.map(() => ({}))) =>
  ({ string, format, index_handlers: handlers, condition })

const src = sources({
  stat_translations: [
    tr(['additional_strength'], [en('{0} to Strength', ['+#'])]),
    tr(['number_of_additional_arrows'], [
      en('Bow Attacks fire an additional Arrow', ['ignore'], [[]], [{ min: 1, max: 1 }]),
      en('Bow Attacks fire {0} additional Arrows', ['#'], [[]], [{ min: 2 }])
    ]),
    tr(['life_regeneration_rate_per_minute'], [en('Regenerate {0} Life per second', ['#'], [['per_minute_to_per_second']])]),
    tr(['melee_range_+'], [en('{0} metres to Melee Strike Range', ['+#'], [['locations_to_metres']])]),
    tr(['base_item_found_rarity_+%'], [en('{0}% to [PlayerItemRarity|Item Rarity]', ['+#'])]),
    tr(['local_display_nearby_enemy_fire_damage_resistance_%'], [en('Enemies within 6 metres have {0}% to Fire Resistance', ['+#'])]),
    tr(['base_fire_damage_resistance_%'], [en('{0}% to Fire Resistance', ['+#'])]),
    tr(['base_skill_area_of_effect_+%'], [en('{0}% increased Area of Effect', ['#'])])
  ],
  gems: { SupportIncreasedAreaOfEffect: { display_name: 'Increased Area of Effect Support', is_support: true }, DecoyTotem: { display_name: 'Decoy Totem', is_support: false } },
  mods: {},
  base_items: {},
  item_classes: {}
})

describe('modText', () => {
  it('writes value ranges the way the game does', () => {
    expect(modText(src, [{ id: 'additional_strength', min: 8, max: 12 }])).toBe('+(8-12) to Strength')
    expect(modText(src, [{ id: 'additional_strength', min: 10, max: 10 }])).toBe('+10 to Strength')
  })

  it('picks the wording for the value', () => {
    expect(modText(src, [{ id: 'number_of_additional_arrows', min: 1, max: 1 }])).toBe('Bow Attacks fire an additional Arrow')
    expect(modText(src, [{ id: 'number_of_additional_arrows', min: 2, max: 2 }])).toBe('Bow Attacks fire 2 additional Arrows')
  })

  it('applies the game\'s number handlers', () => {
    expect(modText(src, [{ id: 'life_regeneration_rate_per_minute', min: 2000, max: 2000 }])).toBe('Regenerate 33.3 Life per second')
    expect(modText(src, [{ id: 'melee_range_+', min: 2, max: 2 }])).toBe('+0.2 metres to Melee Strike Range')
  })

  it('drops the game\'s markup', () => {
    expect(modText(src, [{ id: 'base_item_found_rarity_+%', min: 6, max: 10 }])).toBe('+(6-10)% to Item Rarity')
  })

  it('shows only the aura line of a nearby-enemies mod', () => {
    expect(modText(src, [
      { id: 'local_display_nearby_enemy_fire_damage_resistance_%', min: -9, max: -9 },
      { id: 'base_fire_damage_resistance_%', min: -9, max: -9 }
    ])).toBe('Enemies within 6 metres have -9% to Fire Resistance')
  })

  it('leaves out lines of a shared translation the mod sets to 0', () => {
    const s2 = sources({
      stat_translations: [tr(['zombie', 'spectre'], [en('{0} to Level of all Raise Zombie Gems\n{1} to Level of all Raise Spectre Gems', ['+#', '+#'])]),
        tr(['reservation'], [en('{0}% increased Mana Reservation Efficiency', ['#'], [['negate_and_double']])])],
      gems: {}, mods: {}, base_items: {}, item_classes: {}
    })
    expect(modText(s2, [{ id: 'zombie', min: 0, max: 0 }, { id: 'spectre', min: 1, max: 1 }])).toBe('+1 to Level of all Raise Spectre Gems')
    expect(modText(s2, [{ id: 'reservation', min: -5, max: -4 }])).toBe('(8-10)% increased Mana Reservation Efficiency')
  })

  it('adds supported-by and granted skill lines', () => {
    expect(modText(src, [{ id: 'base_skill_area_of_effect_+%', min: 7, max: 9 }], [{ granted_effect_id: 'SupportIncreasedAreaOfEffect', level: 16 }]))
      .toBe('(7-9)% increased Area of Effect\nSocketed Gems are Supported by Level 16 Increased Area of Effect Support')
    expect(modText(src, [], [{ granted_effect_id: 'DecoyTotem', level: 20 }])).toBe('Grants Level 20 Decoy Totem')
  })
})

describe('buildModTiers', () => {
  const mods = {
    Strength1: { domain: 'item', generation_type: 'suffix', groups: ['Strength'], required_level: 1, spawn_weights: [{ tag: 'ring', weight: 1000 }, { tag: 'default', weight: 0 }], stats: [{ id: 'additional_strength', min: 8, max: 12 }] },
    Strength2Royale: { domain: 'item', generation_type: 'suffix', groups: ['Strength'], required_level: 4, spawn_weights: [{ tag: 'ring', weight: 1000 }], stats: [{ id: 'additional_strength', min: 1, max: 2 }] },
    StrengthOld: { domain: 'item', generation_type: 'suffix', groups: ['Strength'], required_level: 30, spawn_weights: [{ tag: 'ring', weight: 1000 }], stats: [{ id: 'additional_strength', min: 1, max: 2 }] },
    StrengthOldNew: { domain: 'item', generation_type: 'suffix', groups: ['Strength'], required_level: 31, spawn_weights: [{ tag: 'ring', weight: 1000 }], stats: [{ id: 'additional_strength', min: 20, max: 22 }] },
    StrengthShaper: { domain: 'item', generation_type: 'suffix', groups: ['Strength'], required_level: 68, spawn_weights: [{ tag: 'ring_shaper', weight: 500 }, { tag: 'default', weight: 0 }], stats: [{ id: 'additional_strength', min: 40, max: 45 }] },
    StrengthShaperMaven: { domain: 'item', generation_type: 'suffix', groups: ['Strength'], required_level: 85, spawn_weights: [{ tag: 'ring_shaper', weight: 0 }, { tag: 'default', weight: 0 }], stats: [{ id: 'additional_strength', min: 50, max: 55 }] },
    JunStrength: { domain: 'unveiled', generation_type: 'suffix', groups: ['Strength'], required_level: 60, spawn_weights: [{ tag: 'ring', weight: 100 }], stats: [{ id: 'additional_strength', min: 30, max: 32 }] },
    AmuletOnly: { domain: 'item', generation_type: 'suffix', groups: ['Strength'], required_level: 1, spawn_weights: [{ tag: 'amulet', weight: 1000 }, { tag: 'default', weight: 0 }], stats: [{ id: 'additional_strength', min: 1, max: 1 }] }
  }
  const s = sources({
    stat_translations: [tr(['additional_strength'], [en('{0} to Strength', ['+#'])])],
    gems: {},
    mods,
    base_items: { R: { item_class: 'Ring', release_state: 'released', domain: 'item', tags: ['ring', 'default'] } },
    item_classes: { Ring: { influence_tags: ['ring_shaper', 'ring_elder'] } }
  })
  const built = buildModTiers(s)
  const rows = (part: 'classes' | 'more') => (built[part].Rings ?? []).map((r: [number, string, number, number]) => `${built.texts[r[0]]}|${r[1]}|${r[3]}`)

  it('lists the mods that roll on the class, without Royale or replaced ones', () => {
    expect(rows('classes').sort()).toEqual(['+(20-22) to Strength|Strength|31', '+(8-12) to Strength|Strength|1'])
  })

  it('keeps a Maven tier only where the previous file had it on that class', () => {
    const previous = { texts: ['x'], classes: {}, more: { Amulets: [[0, 'shaper:Strength', 2, 85]] } }
    const again = buildModTiers(s, previous)
    const more = (again.more.Rings ?? []).map((r: [number, string, number, number]) => `${r[1]}|${r[3]}`)
    expect(more).toContain('shaper:Strength|68')
    expect(more).not.toContain('shaper:Strength|85')
  })

  it('lists Jun\'s mods and influence tiers, Maven ones included', () => {
    expect(rows('more').sort()).toEqual([
      '+(30-32) to Strength|veiled:Strength|60',
      '+(40-45) to Strength|shaper:Strength|68',
      '+(50-55) to Strength|shaper:Strength|85'
    ])
  })

  it('carries over only the sections RePoE can\'t place, every mod of a tier', () => {
    const previous = { texts: ['a', 'b', 'c', 'd'], classes: {}, more: { Rings: [[0, 'delve:X', 2, 1], [3, 'delve:X', 2, 1], [1, 'incursion:Y', 2, 50], [2, 'shaper:Strength', 2, 68]] } }
    const copy = structuredClone(built)
    expect(carryOver(copy, previous)).toBe(3)
    // Carrying again adds nothing.
    expect(carryOver(copy, previous)).toBe(0)
    expect(CARRIED).toEqual(['delve', 'incursion'])
    // The old shaper tier is still there; only the Maven one is new.
    expect(compare(previous, copy).shaper).toEqual({ lost: [], gained: ['Rings shaper:Strength|2|85'] })
  })
})

describe('the shipped mod-tiers.json', () => {
  const data = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/mod-tiers.json'), 'utf8')) as TierData & { source: string }

  it('comes from the game files, with Delve and Temple rows carried over', () => {
    expect(data.source).toMatch(/game files/)
    const sections = new Set(Object.values(data.more ?? {}).flat().map(r => r[1].split(':')[0]))
    for (const s of ['veiled', 'shaper', 'elder', 'crusader', 'redeemer', 'hunter', 'warlord', 'delve', 'incursion']) expect(sections).toContain(s)
  })

  it('gives real rolls the game\'s wording and tiers', () => {
    expect(tiersOfMods(data, 'Quivers', ['Bow Attacks fire an additional Arrow'])[0]?.gen).toBe('suffix')
    expect(tiersOfMods(data, 'Helmets_str', ['+25% to Item Rarity'])[0]?.gen).toBe('suffix')
    expect(tiersOfMods(data, 'Belts', ['+80 to maximum Life'])[0]?.gen).toBe('prefix')
  })
})
