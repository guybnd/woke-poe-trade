// The Craft window's item, in a material's tooltip: the lines for that item
// type ("Belt: ...") move to the top of their list and are lit, the others
// stay as they are; with none for it, one faint line says so (Guy's picks C
// with the others undimmed + N1, 2026-12-22). Pure: the tooltip model in, a
// new one out. Drawn by TipSections.vue (a tag part with `focus`).
import type { TipLine, TipModel } from './tip-content'

// An item class as the game writes it ("Body Armours", "Staves") to one item type.
const KIND: Record<string, string> = {
  'Staves': 'Staff',
  'Warstaves': 'Staff',
  'Quarterstaves': 'Quarterstaff',
  'Foci': 'Focus',
  'Focus': 'Focus',
  'Rune Daggers': 'Dagger',
  'Thrusting One Hand Swords': 'Thrusting One Hand Sword',
  'Boots': 'Boots',
  'Gloves': 'Gloves'
}
export const gearKind = (itemClass: string): string => KIND[itemClass] ?? itemClass.replace(/s$/, '')

// A tag's word to one item type or group name: PoE 2 writes plurals
// ("One Hand Maces"), PoE 1's essence words hyphenate ("One-handed Axe").
function word (label: string): string {
  const w = label.trim().replace(/^(One|Two)-handed /, '$1 Hand ')
  if (w === 'Rapier') return 'Thrusting One Hand Sword'
  // PoE 2's "Tower and Crest Shields" splits into Tower and Crest Shields.
  if (w === 'Tower') return 'Tower Shield'
  if (w in KIND) return KIND[w]
  if (w in GROUPS || w === 'Jewellery') return w
  return w.replace(/s$/, '')
}

const ONE_MELEE = ['One Hand Mace', 'One Hand Sword', 'One Hand Axe', 'Thrusting One Hand Sword', 'Spear', 'Flail', 'Dagger', 'Claw']
const TWO_MELEE = ['Two Hand Mace', 'Two Hand Sword', 'Two Hand Axe', 'Quarterstaff', 'Talisman']
const CASTER = ['Wand', 'Staff']
const RANGED = ['Bow', 'Crossbow']
const WEAPONS = [...ONE_MELEE, ...TWO_MELEE, ...CASTER, ...RANGED, 'Sceptre', 'Trap']
// PoE 2 1.0 has no Shields class: Tower Shields, Targes and Crest Shields.
const SHIELD = ['Shield', 'Tower Shield', 'Targe', 'Crest Shield']
const ARMOUR = ['Body Armour', 'Helmet', 'Gloves', 'Boots', ...SHIELD, 'Buckler', 'Focus']
const EQUIPMENT = [...WEAPONS, ...ARMOUR, 'Quiver', 'Amulet', 'Ring', 'Belt']

// The groups a tag can name, by the item types in them. PoE 1's essence words
// come from essence-tip.ts slotLabel; PoE 2's from the game's own text.
const GROUPS: Record<string, string[]> = {
  'Weapon': WEAPONS,
  'Weapons': WEAPONS,
  'Martial Weapon': [...ONE_MELEE, ...TWO_MELEE, ...RANGED],
  'Melee Weapon': [...ONE_MELEE, ...TWO_MELEE],
  'One Handed Melee Weapon': ONE_MELEE,
  'Two Handed Melee Weapon': TWO_MELEE,
  'Caster Weapon': CASTER,
  'One-hand weapons': ['Claw', 'Dagger', 'One Hand Axe', 'One Hand Mace', 'One Hand Sword', 'Sceptre', 'Thrusting One Hand Sword', 'Wand'],
  'Two-hand weapons': ['Bow', 'Staff', 'Two Hand Axe', 'Two Hand Mace', 'Two Hand Sword'],
  'Mace': ['One Hand Mace', 'Two Hand Mace'],
  'Sword': ['One Hand Sword', 'Two Hand Sword', 'Thrusting One Hand Sword'],
  'Axe': ['One Hand Axe', 'Two Hand Axe'],
  'Shield': SHIELD,
  'Armour': ARMOUR,
  'Equipment': EQUIPMENT,
  'All Equipment': EQUIPMENT
}
// Jewellery: PoE 1's essences count belts in it, PoE 2's text names Belt beside it.
const JEWELLERY = { poe1: ['Amulet', 'Ring', 'Belt'], poe2: ['Amulet', 'Ring'] }

/** Whether a tag ("Belt", "Jewellery", "One-handed Axe") covers this item type. */
export function tagFits (label: string, kind: string, game: 'poe1' | 'poe2'): boolean {
  const w = word(label)
  if (w === kind) return true
  const group = w === 'Jewellery' ? JEWELLERY[game] : GROUPS[w]
  return !!group?.includes(kind)
}

const slotted = (line: TipLine) => !!line[0]?.tags

/** The model with the crafted item type's lines first and lit; unchanged when it has no tags. */
export function focusGear (model: TipModel, itemClass: string, game: 'poe1' | 'poe2'): TipModel {
  const kind = gearKind(itemClass)
  if (!kind || !model.sections.some(s => s.some(slotted))) return model
  const fits = (line: TipLine) => slotted(line) && line[0].tags!.some(([label]) => tagFits(label, kind, game))
  let any = false
  let last = -1
  const sections = model.sections.map((lines, s) => {
    if (!lines.some(slotted)) return lines
    last = s
    const rows = lines.filter(slotted)
    const lit = rows.filter(fits)
    if (!lit.length) return lines
    any = true
    // The lit rows take the first row places, in their own order; the rest keep theirs.
    const order = [...lit.map(l => [{ ...l[0], focus: true }, ...l.slice(1)]), ...rows.filter(l => !fits(l))]
    let at = 0
    return lines.map(l => slotted(l) ? order[at++] : l)
  })
  // A section of its own after the lists, so it never reads as part of one ("Bonded:").
  if (!any && last >= 0) sections.splice(last + 1, 0, [[{ text: `Nothing here for ${kind}`, tone: 'faint' }]])
  return { ...model, sections }
}
