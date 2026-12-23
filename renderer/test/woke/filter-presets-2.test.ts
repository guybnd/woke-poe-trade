// Loot filter presets, second batch: flasks in maps, levelling helpers, volume
// and beams.
import { describe, it, expect } from 'vitest'
import fs from 'fs'
import path from 'path'
import { FIXTURES } from '../helpers/game-data'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { insertBuildBlocks } from '@/web/woke/loot-filter/build-rules'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { RULE_TYPE, ruleBlocks } from '@/web/woke/loot-filter/rules'
import { applyPresetChanges, presetBlocks } from '@/web/woke/loot-filter/preset-rules'
import { defaultPresets, normalizePresets, presetsOn, toggleWeaponClass } from '@/web/woke/loot-filter/presets'
import type { Presets } from '@/web/woke/loot-filter/presets'

const NS = fs.readFileSync(path.join(FIXTURES, 'filters/neversink-presets.filter'), 'utf8')
const SAMPLE = fs.readFileSync(path.join(FIXTURES, 'filters/neversink-sample.filter'), 'utf8')

function item (f: Partial<ItemFacts>): ItemFacts {
  return {
    name: f.baseType ?? 'x',
    influences: [],
    explicitModNames: [],
    areaLevel: 83,
    identified: true,
    corrupted: false,
    mirrored: false,
    fractured: false,
    synthesised: false,
    replica: false,
    foulborn: false,
    transfigured: false,
    zanaMemory: false,
    blightedMap: false,
    uberBlightedMap: false,
    anyEnchantment: false,
    hasImplicitMod: false,
    corruptedMods: 0,
    quality: 0,
    socketGroups: [],
    ...f
  }
}

function withPresets (patch: Partial<Presets>, weaponClasses: string[] | null = null): FilterDoc {
  const doc = parseFilter(NS)
  const p = normalizePresets({ ...defaultPresets(), ...patch })
  insertBuildBlocks(doc, presetBlocks(p, null, weaponClasses))
  applyPresetChanges(doc, p)
  return doc
}

const shown = (doc: FilterDoc, f: Partial<ItemFacts>) => matchItem(doc, item(f)).visibility === 'Show'
const finalTier = (doc: FilterDoc, f: Partial<ItemFacts>) => matchItem(doc, item(f)).final?.block.tier

describe('presets, second batch', () => {
  it('all start off, and old configs read them as off', () => {
    const d = defaultPresets()
    expect(presetsOn(d)).toBe(false)
    const old = normalizePresets({ quiet: { on: true, keepTiers: 2 } } as Partial<Presets>)
    expect(old.cheapCards).toEqual({ on: false, chaos: 2 })
    expect(old.lowMaps).toEqual({ on: false, tier: 14 })
    expect(old.volume).toEqual({ on: false, percent: 60 })
    expect(old.weapons).toEqual({ on: false, archetype: 'auto', classes: [] })
    expect(normalizePresets({ weapons: { on: true, archetype: 'wizard' as 'auto', classes: [] }, volume: { on: true, percent: 900 } }).weapons.archetype).toBe('auto')
    expect(normalizePresets({ volume: { on: true, percent: 900 } }).volume.percent).toBe(100)
  })

  it('the fixture parses and stays valid with every preset on', () => {
    const all = Object.fromEntries(Object.entries(defaultPresets()).map(([k, v]) => [k, { ...v, on: true }])) as unknown as Presets
    const doc = withPresets(all)
    expect(validateFilter(doc)).toEqual([])
    expect(validateFilter(parseFilter(serializeFilter(doc)))).toEqual([])
  })

  it('hides flasks in maps, but not 20% quality or unique ones', () => {
    const doc = withPresets({ hideFlasks: { on: true } })
    const flask = (f: Partial<ItemFacts>) => ({ itemClass: 'Utility Flasks', baseType: 'Quicksilver Flask', rarity: 'Magic' as const, itemLevel: 80, ...f })
    expect(shown(doc, flask({}))).toBe(false)
    expect(shown(doc, flask({ quality: 20, rarity: 'Normal' }))).toBe(true)
    expect(shown(doc, flask({ rarity: 'Unique' }))).toBe(true)
    // Still shown while levelling.
    expect(shown(doc, flask({ areaLevel: 40, itemLevel: 40 }))).toBe(true)
  })

  it('highlights movement speed boots while levelling', () => {
    const doc = withPresets({ msBoots: { on: true } })
    const boots = (mods: string[], f: Partial<ItemFacts> = {}) => ({ itemClass: 'Boots', baseType: 'Leather Boots', rarity: 'Magic' as const, itemLevel: 20, areaLevel: 20, explicitModNames: mods, ...f })
    const m = matchItem(doc, item(boots(["Runner's"])))
    expect(m.final?.block.tier).toBe('msboots')
    expect(m.actions.some(a => a.key === 'PlayAlertSound')).toBe(true)
    expect(finalTier(doc, boots(['of the Penguin']))).not.toBe('msboots')
    expect(finalTier(doc, boots(["Runner's"], { areaLevel: 70, itemLevel: 70 }))).not.toBe('msboots')
  })

  it('shows 20% quality flasks for the vendor', () => {
    const doc = withPresets({ vendorQuality: { on: true } })
    expect(finalTier(doc, { itemClass: 'Life Flasks', baseType: 'Divine Life Flask', rarity: 'Magic', quality: 20, itemLevel: 70, areaLevel: 70 })).toBe('vendorflasks')
  })

  it('scales every drop sound, with quiet mode, but not your own rules', () => {
    const doc = parseFilter(SAMPLE)
    insertBuildBlocks(doc, ruleBlocks([{
      id: 1,
      name: 'mine',
      on: true,
      visibility: 'Show',
      conditions: [{ key: 'Class', op: '==', count: null, values: ['Rings'] }],
      patch: { sound: { id: '1', volume: 300 } }
    }]))
    applyPresetChanges(doc, normalizePresets({ volume: { on: true, percent: 50 }, quiet: { on: true, keepTiers: 2 } }))
    const t1 = doc.blocks.find(b => b.tier === 't1exalted')!
    expect(t1.actions).toContainEqual({ key: 'PlayAlertSound', args: ['6', '150'] })
    expect(doc.blocks.find(b => b.tier === 't3chaos')!.actions.some(a => a.key === 'PlayAlertSound')).toBe(false)
    const own = doc.blocks.find(b => b.type === RULE_TYPE)!
    expect(own.actions.filter(a => a.key === 'PlayAlertSound').every(a => a.args[1] === '300')).toBe(true)
  })

  it('keeps beams and minimap icons only on the top tiers, with their colours', () => {
    const doc = parseFilter(NS)
    applyPresetChanges(doc, normalizePresets({ beams: { on: true, keepTiers: 2 } }))
    const block = (type: string, tier: string) => doc.blocks.find(b => b.type === type && b.tier === tier)!
    expect(block('divination', 't1').actions.some(a => a.key === 'PlayEffect')).toBe(true)
    const t3 = block('currency->splinter', 't3')
    expect(t3.actions.some(a => a.key === 'PlayEffect' || a.key === 'MinimapIcon')).toBe(false)
    expect(t3.actions.some(a => a.key === 'SetTextColor')).toBe(true)
  })

  it('hides weapons other builds use while levelling, and dims their rares', () => {
    const doc = withPresets({ weapons: { on: true, archetype: 'bow', classes: [] } })
    const weapon = (itemClass: string, rarity: 'Normal' | 'Rare', areaLevel = 30) => ({ itemClass, baseType: 'x', rarity, areaLevel, itemLevel: areaLevel })
    expect(shown(doc, weapon('Wands', 'Normal'))).toBe(false)
    expect(finalTier(doc, weapon('Wands', 'Rare'))).toBe('otherweaponsrare')
    expect(finalTier(doc, weapon('Bows', 'Normal'))).not.toBe('otherweapons')
    expect(shown(doc, weapon('Bows', 'Normal'))).toBe(true)
    // In maps it's NeverSink's call again.
    expect(finalTier(doc, weapon('Wands', 'Rare', 75))).not.toBe('otherweaponsrare')
    // Auto takes the PoB build's weapons; with no build it adds nothing.
    const auto = withPresets({ weapons: { on: true, archetype: 'auto', classes: [] } }, ['Wands'])
    expect(finalTier(auto, weapon('Bows', 'Rare'))).toBe('otherweaponsrare')
    expect(finalTier(auto, weapon('Wands', 'Rare'))).not.toBe('otherweaponsrare')
    const none = withPresets({ weapons: { on: true, archetype: 'auto', classes: [] } })
    expect(none.blocks.some(b => b.tier === 'otherweapons')).toBe(false)
    // Custom keeps exactly the picked types.
    const custom = withPresets({ weapons: { on: true, archetype: 'custom', classes: ['Wands', 'Claws'] } })
    expect(shown(custom, weapon('Claws', 'Normal'))).toBe(true)
    expect(shown(custom, weapon('Bows', 'Normal'))).toBe(false)
    expect(finalTier(custom, weapon('Wands', 'Rare'))).not.toBe('otherweaponsrare')
    // Nothing picked hides every white and blue weapon, but 5-links still show.
    const empty = withPresets({ weapons: { on: true, archetype: 'custom', classes: [] } })
    expect(shown(empty, weapon('Wands', 'Normal'))).toBe(false)
    expect(shown(empty, { ...weapon('Wands', 'Normal'), socketGroups: ['RGBRG'] })).toBe(true)
  })

  it('reads a custom weapon list safely', () => {
    const w = (v: unknown) => normalizePresets({ weapons: v } as Partial<Presets>).weapons
    expect(w({ on: true, archetype: 'custom', classes: ['Wands', 'Wands', 'Spoons', 'Bows'] })).toEqual({ on: true, archetype: 'custom', classes: ['Bows', 'Wands'] })
    expect(w({ on: true, archetype: 'custom', classes: 'Wands' })).toEqual({ on: true, archetype: 'custom', classes: [] })
    // A list left over from Custom is dropped once a build type is chosen.
    expect(w({ on: true, archetype: 'bow', classes: ['Wands'] })).toEqual({ on: true, archetype: 'bow', classes: [] })
  })

  it('clicking a weapon type starts Custom, and a list that matches a build type goes back to it', () => {
    const at = (weapons: Presets['weapons']) => ({ ...defaultPresets(), weapons })
    const bowPlusWands = toggleWeaponClass(at({ on: true, archetype: 'bow', classes: [] }), null, 'Wands')
    expect(bowPlusWands).toEqual({ on: true, archetype: 'custom', classes: ['Bows', 'Wands'] })
    expect(toggleWeaponClass(at(bowPlusWands), null, 'Wands')).toEqual({ on: true, archetype: 'bow', classes: [] })
    // From Auto the build's weapons are the start.
    expect(toggleWeaponClass(at({ on: true, archetype: 'auto', classes: [] }), ['Wands', 'Sceptres'], 'Daggers'))
      .toEqual({ on: true, archetype: 'custom', classes: ['Daggers', 'Sceptres', 'Wands'] })
    // Auto with no build hides nothing, so a click hides just that type.
    const noClaws = toggleWeaponClass(at({ on: true, archetype: 'auto', classes: [] }), null, 'Claws')
    expect(noClaws.archetype).toBe('custom')
    expect(noClaws.classes).toHaveLength(14)
    expect(noClaws.classes).not.toContain('Claws')
    // Back to the build's own list is Auto again, so it follows the build.
    const build = ['Bows']
    const plus = toggleWeaponClass(at({ on: true, archetype: 'auto', classes: [] }), build, 'Wands')
    expect(toggleWeaponClass(at(plus), build, 'Wands')).toEqual({ on: true, archetype: 'auto', classes: [] })
  })
})
