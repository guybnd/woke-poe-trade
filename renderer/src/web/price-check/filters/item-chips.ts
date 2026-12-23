// woke: a shorter mod list in Tooltip lines (Guy's picks 2026-12-16). Sockets,
// socketed runes and a granted skill are small chips beside the item's numbers
// instead of rows under headings: one click searches it (lit when on). They are
// icons with their number (Guy's pick B, 23 Dec): the whole line, and a picked
// one's min, slider and Any / Near / Top, open on hover (StatHeader.vue).
import { FilterTag, type FilterOrGroup, type StatFilter } from './interfaces'

const CHIP_IDS = new Set(['item.rune_sockets', 'item.gem_sockets'])

export function isChipRow (s: FilterOrGroup): s is StatFilter {
  if (s.group) return false
  return s.fold === 'rune' || s.fold === 'skill' || CHIP_IDS.has(s.tradeId[0])
}

export interface ItemChip {
  key: string
  /** What it is: Skill, Rune, Not (an excluded rune line) or nothing (sockets). */
  kind: string
  /** What its icon tile says beside the art: the skill's level, the rune line's number. */
  num: string
  /** The whole line, for the hover text. */
  full: string
  filter: StatFilter
  /** A granted skill's gem, for its item tooltip. */
  itemTip?: string
}

function rollText (f: StatFilter): string {
  return f.roll ? String(f.roll.value) : ''
}

export function itemChip (f: StatFilter): ItemChip {
  const id = f.tradeId[0]
  if (id === 'item.rune_sockets') {
    const n = rollText(f)
    return { key: id, kind: '', num: `${n} ${n === '1' ? 'socket' : 'sockets'}`, full: `Augmentable Sockets: ${n}`, filter: f }
  }
  if (id === 'item.gem_sockets') {
    const n = rollText(f)
    return { key: id, kind: '', num: `${n} gem ${n === '1' ? 'socket' : 'sockets'}`, full: `Gem Sockets: ${n}`, filter: f }
  }
  if (f.fold === 'skill') {
    const name = f.itemTip ?? f.text.replace(/^Grants Skill: /, '')
    return { key: `skill_${f.text}`, kind: 'Skill', num: rollText(f), full: `Grants Skill: Level ${rollText(f)} ${name}`, filter: f, itemTip: f.itemTip }
  }
  const line = f.roll ? f.text.replace('#', String(f.roll.value)) : f.text
  // An excluded rune line says Not (Guy's pick 2026-12-19, right-click Exclude it).
  // Unticked as a row, it searches nothing: a plain rune chip again.
  const kind = (f.not && !f.disabled) ? 'Not' : f.tag === FilterTag.Enchant ? 'Rune' : ''
  return { key: `rune_${f.text}`, kind, num: lineNumber(line), full: line, filter: f }
}

/** "54%" of "54% increased Armour", "+9" of "+9 to Dexterity"; none for a line with no number. */
function lineNumber (line: string): string {
  return /[+-]?\d+(?:\.\d+)?%?/.exec(line)?.[0] ?? ''
}
