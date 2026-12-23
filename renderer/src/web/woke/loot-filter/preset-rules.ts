// The presets' rules (presets.ts has their settings): some add rules at the
// top (chaos recipe, dust uniques, vendor quality), the others adjust the
// filter's rules after your edits (quiet mode, bigger labels, colour-blind
// beams and icons). Your own rules are never touched; the safety net only
// takes the colour-blind colours and bigger labels.
import { gameWeaponClasses } from './build-rules'
import { CURRENCY_TYPE } from './currency-settings'
import { DEFAULT_FONT, OWN_RULE_TYPE } from './edits'
import { act, cond, copyActions } from './filter-parts'
import { isPoe2Loot } from './loot-game'
import type { FilterAction, FilterBlock, FilterDoc } from './parse'
import { RECIPE_SLOTS, archetypeClasses } from './presets'
import type { Presets } from './presets'
import { RULE_TYPE, addedBlock } from './rules'
import { WEIGHT_TYPE } from './weight-settings'

export const PRESET_TYPE = 'woke->preset'

// Dust in the price rule is worked out for drops at this item level or more.
export const DUST_ILVL = 82

// Below this, you're still in the campaign.
const MAPS_FROM = 68

const FLASK_CLASSES = ['Life Flasks', 'Mana Flasks', 'Hybrid Flasks', 'Utility Flasks']
const MS_PREFIXES = ["Runner's", "Sprinter's", "Stallion's", "Gazelle's", "Cheetah's", "Hellion's"]
// The vendor rules show up to this area level (the white and yellow maps).
const EARLY_MAPS_TO = 77

function look (b: FilterBlock, rgb: readonly number[], size: number): FilterBlock {
  b.actions = [
    act('SetFontSize', String(size)),
    act('SetTextColor', ...rgb.map(String), '255'),
    act('SetBorderColor', ...rgb.map(String), '255'),
    act('SetBackgroundColor', '20', '20', '20', '230')
  ]
  return b
}

const DUST_LOOK: FilterAction[] = [
  act('SetFontSize', '45'),
  act('SetTextColor', '175', '96', '37', '255'),
  act('SetBorderColor', '175', '96', '37', '255'),
  act('SetBackgroundColor', '10', '30', '45', '255'),
  act('PlayEffect', 'Purple'),
  act('MinimapIcon', '1', 'Purple', 'Star')
]

// Magic and rare boots with movement speed, until maps (PoE 2's start at area
// level 65). The mod names and conditions are the same in both games.
export function speedBootsBlock (): FilterBlock {
  const b = addedBlock(PRESET_TYPE, 'msboots', 'boots with movement speed while levelling', [
    cond('AreaLevel', '<', [isPoe2Loot() ? 65 : MAPS_FROM]),
    cond('Rarity', '', ['Magic', 'Rare']),
    cond('Class', '==', ['Boots']),
    cond('HasExplicitMod', '', MS_PREFIXES)
  ], 'Show', 'Presets')
  b.actions = [
    act('SetFontSize', '42'),
    act('SetBorderColor', '0', '255', '200', '255'),
    act('SetBackgroundColor', '0', '40', '35', '240'),
    act('PlayAlertSound', '2', '300'),
    act('PlayEffect', 'Cyan', 'Temp'),
    act('MinimapIcon', '2', 'Cyan', 'Kite')
  ]
  return b
}

// Rules the presets add at the top, highest first. `dustBases` is the list
// from today's prices (disenchant/calc.ts dustBases), or null without prices;
// `weaponClasses` are your PoB build's.
export function presetBlocks (p: Presets, dustBases: string[] | null = null, weaponClasses: string[] | null = null): FilterBlock[] {
  const out: FilterBlock[] = []
  const levelling = cond('AreaLevel', '<', [MAPS_FROM])
  const inMaps = cond('AreaLevel', '>=', [MAPS_FROM])
  if (p.dust.on && p.dust.fromPrices && dustBases?.length) {
    const b = addedBlock(PRESET_TYPE, 'dust', `uniques worth ${p.dust.line} dust per chaos or more`, [
      cond('Rarity', '==', ['Unique']),
      cond('Replica', '', ['False']),
      cond('Foulborn', '', ['False']),
      cond('ItemLevel', '>=', [String(DUST_ILVL)]),
      cond('BaseType', '==', dustBases)
    ], 'Show', 'Presets')
    b.actions = copyActions(DUST_LOOK)
    out.push(b)
  }
  if (p.sixSockets.on) {
    out.push(look(addedBlock(PRESET_TYPE, 'sixsockets', '6-socket items for the vendor', [
      cond('Sockets', '>=', ['6']),
      cond('Rarity', '<=', ['Rare'])
    ], 'Show', 'Presets'), [200, 200, 200], 38))
  }
  if (p.chaosRecipe.on) {
    for (const slot of RECIPE_SLOTS) {
      if (!p.chaosRecipe.slots.includes(slot.key)) continue
      const conditions = [
        cond('Rarity', '==', ['Rare']),
        cond('Identified', '', ['False']),
        cond('ItemLevel', '>=', ['60']),
        cond('ItemLevel', '<=', ['74']),
        cond('Class', '==', [...slot.classes])
      ]
      if (slot.key === 'weapon') conditions.push(cond('Height', '<=', ['3']))
      out.push(look(addedBlock(PRESET_TYPE, `recipe${slot.key}`, `chaos recipe: ${slot.label.toLowerCase()}`, conditions, 'Show', 'Presets'), slot.colour, 36))
    }
  }
  if (p.msBoots.on) out.push(speedBootsBlock())
  if (p.vendorQuality.on) {
    out.push(look(addedBlock(PRESET_TYPE, 'vendorflasks', '20% quality flasks for the vendor', [
      cond('AreaLevel', '<=', [EARLY_MAPS_TO]),
      cond('Quality', '>=', [20]),
      // Endgame flasks start at item level 82.
      cond('ItemLevel', '<', [82]),
      cond('Rarity', '', ['Normal', 'Magic']),
      cond('Class', '==', FLASK_CLASSES)
    ], 'Show', 'Presets'), [120, 220, 255], 38))
  }
  if (p.weapons.on) {
    const keep = archetypeClasses(p, weaponClasses)
    const others = keep ? gameWeaponClasses().filter(c => !keep.includes(c)) : []
    if (others.length) {
      // 5- and 6-links and 6-socket items keep their look: they're worth
      // picking up whoever uses the weapon.
      const plain = [cond('LinkedSockets', '<', [5]), cond('Sockets', '<', [6])]
      out.push(addedBlock(PRESET_TYPE, 'otherweapons', 'white and blue weapons for other builds while levelling', [
        levelling,
        cond('Rarity', '', ['Normal', 'Magic']),
        cond('Class', '==', others),
        ...plain
      ], 'Hide', 'Presets'))
      const dim = addedBlock(PRESET_TYPE, 'otherweaponsrare', 'rare weapons for other builds, dimmed, while levelling', [
        levelling,
        cond('Rarity', '', ['Rare']),
        cond('Class', '==', others),
        ...plain
      ], 'Show', 'Presets')
      dim.actions = [
        act('SetFontSize', '26'),
        act('SetBorderColor', '0', '0', '0', '0'),
        act('SetBackgroundColor', '0', '0', '0', '150'),
        act('DisableDropSound', 'True')
      ]
      out.push(dim)
    }
  }
  if (p.hideFlasks.on) {
    out.push(addedBlock(PRESET_TYPE, 'hideflasks', 'flasks under 20% quality once in maps', [
      inMaps,
      cond('Quality', '<', [20]),
      cond('Rarity', '', ['Normal', 'Magic']),
      cond('Class', '==', FLASK_CLASSES)
    ], 'Hide', 'Presets'))
  }
  return out
}

// Red-green safe swaps for beam and minimap colours.
const COLOUR_BLIND: Record<string, string> = { Green: 'Blue', Brown: 'Yellow', Red: 'Orange', Pink: 'Purple' }

// Returns true when it changed a colour.
export function colourBlindActions (b: FilterBlock): boolean {
  let touched = false
  b.actions = b.actions.map(a => {
    if ((a.key === 'PlayEffect' && COLOUR_BLIND[a.args[0]]) || (a.key === 'MinimapIcon' && COLOUR_BLIND[a.args[1]])) {
      touched = true
      const args = [...a.args]
      const i = a.key === 'PlayEffect' ? 0 : 1
      args[i] = COLOUR_BLIND[args[i]]
      return { key: a.key, args }
    }
    return a
  })
  return touched
}

// The volume is the second argument of each, custom sounds included.
const SOUND_KEYS = ['PlayAlertSound', 'PlayAlertSoundPositional', 'CustomAlertSound', 'CustomAlertSoundOptional']

// How high a block ranks, 1 the top. The Loot and Equipment tabs' steps:
// Tink and Beam count as tier 1.
export function tierNumber (b: Pick<FilterBlock, 'type' | 'tier'>): number | null {
  const w = /^s([1-5])$/.exec(b.tier ?? '')
  // (NaN for any other rule named s1-s5: never above a kept tier.)
  if (w) return (b.type === CURRENCY_TYPE ? 6 : b.type === WEIGHT_TYPE ? 5 : NaN) - +w[1]
  const m = /^t(\d+)/.exec(b.tier ?? '')
  return m ? Number(m[1]) : null
}

// Quiet mode drops the sounds and fewer beams the beams and map icons of
// rules below the tiers they keep.
function quietBeams (b: FilterBlock, n: number | null, p: Presets): boolean {
  const had = b.actions.length
  for (const [on, keep, keys] of [[p.quiet.on, p.quiet.keepTiers, SOUND_KEYS], [p.beams.on, p.beams.keepTiers, BEAM_KEYS]] as const) {
    if (on && n != null && n > keep) b.actions = b.actions.filter(a => !keys.includes(a.key))
  }
  return b.actions.length < had
}

const BEAM_KEYS = ['PlayEffect', 'MinimapIcon']

// A block's drop sounds at `percent` of their volume. Returns true when it
// changed one.
export function scaleVolume (b: FilterBlock, percent: number): boolean {
  let touched = false
  b.actions = b.actions.map(a => {
    if (!SOUND_KEYS.includes(a.key) || a.args[1] == null || !Number.isFinite(Number(a.args[1]))) return a
    touched = true
    return { key: a.key, args: [a.args[0], String(Math.max(1, Math.round(Number(a.args[1]) * percent / 100))), ...a.args.slice(2)] }
  })
  return touched
}

// Bigger labels: the size a rule's label never goes under. Null for the ones
// it leaves alone: hidden ones, and the rules you made or set for one item.
export function labelFloor (b: FilterBlock, p: Presets['bigger']): number | null {
  return p.on && b.visibility !== 'Hide' && b.type !== RULE_TYPE && b.type !== OWN_RULE_TYPE ? p.size : null
}

// Returns true when it made the label bigger. A Continue rule with no size
// leaves it to the rules below.
export function biggerLabel (b: FilterBlock, p: Presets['bigger']): boolean {
  const floor = labelFloor(b, p)
  const at = b.actions.findIndex(a => a.key === 'SetFontSize')
  if (floor == null || (at < 0 && b.continue) || !((at >= 0 ? Number(b.actions[at].args[0]) : DEFAULT_FONT) < floor)) return false
  const size = act('SetFontSize', String(floor))
  b.actions = at >= 0 ? b.actions.map((a, i) => i === at ? size : a) : [size, ...b.actions]
  return true
}

// Adjusts the filter's rules in place.
export function applyPresetChanges (doc: FilterDoc, p: Presets): void {
  for (const b of doc.blocks) {
    if (b.disabled || b.type === RULE_TYPE) continue
    // Volume follows every drop sound but your own rules': build rules and
    // the presets' own too.
    let touched = p.volume.on && p.volume.percent < 100 && scaleVolume(b, p.volume.percent)
    if (p.colourBlind.on && b.type !== OWN_RULE_TYPE && colourBlindActions(b)) touched = true
    if (biggerLabel(b, p.bigger)) touched = true
    // Quiet mode and fewer beams reach the Loot and Equipment tabs' steps
    // too (Guy's pick, 2026-11-28).
    if (quietBeams(b, tierNumber(b), p)) touched = true
    if (touched) b.dirty = true
  }
}
