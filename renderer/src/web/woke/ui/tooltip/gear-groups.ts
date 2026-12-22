// The gear groups an essence, rune or other currency names before what it does
// on them ("One Handed Melee Weapon or Bow: Gain ..."), as framed tags with a
// starter base's art (Guy's tooltip colour pick 5C, 2026-12-19). The game's
// text for PoE 2 essences runs every group into one paragraph; this splits it
// back into one line per group. Pure: the tags are drawn by TipSections.vue.
import type { TipLine, TipPart, TipTone } from './tip-content'

export type GearTag = [label: string, art?: string]

// A starter base of each group, for its art (names checked against each
// game's item data in gear-groups.test.ts).
const ART2: Record<string, string> = {
  'One Handed Melee Weapon': 'Cutlass',
  'Two Handed Melee Weapon': 'Jagged Greataxe',
  'Martial Weapon': 'Wooden Club',
  'Melee Weapon': 'Cutlass',
  'Caster Weapon': 'Withered Wand',
  'One Hand Mace': 'Wooden Club',
  'Two Hand Mace': 'Felled Greatclub',
  'One Hand Sword': 'Cutlass',
  'All Equipment': 'Rusted Cuirass',
  'Weapon': 'Cutlass',
  'Bow': 'Crude Bow',
  'Crossbow': 'Makeshift Crossbow',
  'Focus': 'Twig Focus',
  'Wand': 'Withered Wand',
  'Sceptre': 'Rattling Sceptre',
  'Staff': 'Ashen Staff',
  'Quarterstaff': 'Wrapped Quarterstaff',
  'Mace': 'Wooden Club',
  'Spear': 'Hardwood Spear',
  'Talisman': 'Alpha Talisman',
  'Quiver': 'Broadhead Quiver',
  'Dagger': 'Arcane Dirk',
  'Flail': 'Guarded Flail',
  'Sword': 'Cutlass',
  'Axe': 'Bandit Hatchet',
  'Trap': 'Clay Trap',
  'Armour': 'Rusted Cuirass',
  'Body Armour': 'Rusted Cuirass',
  'Equipment': 'Rusted Cuirass',
  'Belt': 'Rawhide Belt',
  'Jewellery': 'Iron Ring',
  'Gloves': 'Stocky Mitts',
  'Boots': 'Rough Greaves',
  'Helmet': 'Rusted Greathelm',
  'Shield': 'Splintered Tower Shield',
  'Buckler': 'Wooden Buckler',
  // PoE 2 1.0's shield kinds ("Bucklers and Targes:", "Tower and Crest Shields:").
  'Targe': 'Polished Targe',
  'Tower': 'Splintered Tower Shield',
  'Crest Shield': 'Blazon Crest Shield',
  'Amulet': 'Crimson Amulet',
  'Ring': 'Iron Ring'
}
// PoE 1's essence groups, as essence-tip.ts slotLabel words them.
const ART1: Record<string, string> = {
  'Weapons': 'Rusted Sword',
  'One-hand weapons': 'Rusted Sword',
  'Two-hand weapons': 'Corroded Blade',
  'Armour': 'Plate Vest',
  'Jewellery': 'Iron Ring',
  'Claw': 'Nailed Fist',
  'Dagger': 'Glass Shank',
  'One-handed Axe': 'Rusted Hatchet',
  'One-handed Mace': 'Driftwood Club',
  'One-handed Sword': 'Rusted Sword',
  'Rapier': 'Rusted Spike',
  'Sceptre': 'Driftwood Sceptre',
  'Wand': 'Driftwood Wand',
  'Bow': 'Short Bow',
  'Staff': 'Gnarled Branch',
  'Two-handed Axe': 'Stone Axe',
  'Two-handed Mace': 'Driftwood Maul',
  'Two-handed Sword': 'Corroded Blade',
  'Body Armour': 'Plate Vest',
  'Boots': 'Iron Greaves',
  'Gloves': 'Iron Gauntlets',
  'Helmet': 'Iron Hat',
  'Shield': 'Splintered Tower Shield',
  'Amulet': 'Coral Amulet',
  'Ring': 'Iron Ring',
  'Belt': 'Leather Belt',
  'Quiver': 'Serrated Arrow Quiver'
}
export const GEAR_ART = { poe1: ART1, poe2: ART2 }

// A plural the game writes for a group ("Daggers", "Staves") to its art's key.
const SINGULAR: Record<string, string> = { Staves: 'Staff', Quarterstaves: 'Quarterstaff', Foci: 'Focus' }
const single = (w: string) => SINGULAR[w] ?? (ART2[w] ? w : w.replace(/s$/, ''))

const escape = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
const WORD = `(?:${[...Object.keys(ART2), ...Object.keys(SINGULAR)].sort((a, b) => b.length - a.length).map(escape).join('|')})s?`
// A run of groups ("Belt, Boots, Gloves or Helmet") and its colon, after a
// space or at the start: never the end of a word ("increased Armour Boots:"
// takes only Boots).
const RUN = new RegExp(`(?<![\\w'-])(${WORD}(?:(?:, | or | and )${WORD})*): `, 'g')
const SPLIT = /, | or | and /

/** A PoE 2 group run's tags, each with its art. */
export function poe2Tags (run: string): GearTag[] {
  // "Tower and Crest Shields": the first tag reads Tower Shields (Guy, 22 Dec), not Tower.
  return run.split(SPLIT).map(w => [w === 'Tower' ? 'Tower Shields' : w, ART2[single(w)]])
}

/** PoE 1's essence group words ("Boots, Gloves, Helmet") as tags. */
export function poe1Tags (label: string): GearTag[] {
  return label.split(', ').map(w => [w, ART1[w]])
}

export const tagPart = (tags: GearTag[], text: string): TipPart => ({ text, tone: 'slot', tags })

/** A PoE 2 line that starts with its groups ("Daggers: ..."): the tags, then the rest. */
export function poe2SlotLine (text: string, tone: TipTone): TipLine {
  RUN.lastIndex = 0
  const m = RUN.exec(text)
  if (!m || m.index !== 0) return [{ text, tone }]
  return [tagPart(poe2Tags(m[1]), m[0]), { text: text.slice(m[0].length), tone }]
}

/** A PoE 2 paragraph with groups in it, one line for what comes before them and one per group. */
export function poe2SlotLines (text: string, tone: TipTone): TipLine[] {
  const runs = [...text.matchAll(RUN)]
  if (!runs.length) return [[{ text, tone }]]
  const out: TipLine[] = []
  const lead = text.slice(0, runs[0].index).trim()
  if (lead) out.push([{ text: lead, tone }])
  runs.forEach((m, i) => {
    const end = i + 1 < runs.length ? runs[i + 1].index : text.length
    out.push([tagPart(poe2Tags(m[1]), m[0]), { text: text.slice(m.index! + m[0].length, end).trim(), tone }])
  })
  return out
}
