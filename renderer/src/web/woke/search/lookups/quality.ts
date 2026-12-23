// "quality ring", "catalyst life", "quality boots" in Ctrl+Space (Guy's picks,
// 17 Dec): which currency gives quality to that gear, or which catalyst
// enhances that kind of mod, priced. PoE 2's list is read from its item text
// (data/poe2/item-text.json); PoE 1's is the table below. Plain functions.
import { parseClass } from './unique-lists'
import type { Lookup, LookupRow } from './types'

export interface QualityItem {
  name: string
  // What it enhances or improves ("Life modifiers", "an armour").
  does: string
  // Item classes it goes on, as unique-lists' CLASS_WORDS name them.
  on: string[]
}

const JEWELLERY = ['Ring', 'Amulet']
const ARMOUR = ['Helmet', 'Body Armour', 'Gloves', 'Boots', 'Shield', 'Buckler', 'Focus']
const MARTIAL = ['Bow', 'Crossbow', 'Spear', 'Flail', 'Talisman', 'TrapTool', 'Claw', 'Dagger', 'Rune Dagger', 'Warstaff', 'One-Handed Axe', 'Two-Handed Axe', 'One-Handed Mace', 'Two-Handed Mace', 'One-Handed Sword', 'Two-Handed Sword']

export const POE1_QUALITY: QualityItem[] = [
  ...[
    ['Abrasive Catalyst', 'Attack modifiers'], ['Accelerating Catalyst', 'Speed modifiers'], ['Fertile Catalyst', 'Life and Mana modifiers'],
    ['Imbued Catalyst', 'Caster modifiers'], ['Intrinsic Catalyst', 'Attribute modifiers'], ['Noxious Catalyst', 'Physical and Chaos Damage modifiers'],
    ['Prismatic Catalyst', 'Resistance modifiers'], ['Tempering Catalyst', 'Defence modifiers'], ['Turbulent Catalyst', 'Elemental Damage modifiers'],
    ['Unstable Catalyst', 'Critical modifiers']
  ].map(([name, does]) => ({ name, does, on: [...JEWELLERY, 'Belt'] })),
  { name: "Blacksmith's Whetstone", does: 'weapon quality', on: [...MARTIAL, 'Wand', 'Sceptre', 'Staff'] },
  { name: "Armourer's Scrap", does: 'armour quality', on: ARMOUR },
  { name: "Glassblower's Bauble", does: 'flask quality', on: ['Flask'] },
  { name: "Gemcutter's Prism", does: 'gem quality', on: ['Gem'] }
]

// "a ring or amulet" -> Ring, Amulet; "an armour" -> the armour classes.
function classesIn (text: string): string[] {
  const t = text.toLowerCase()
  const out: string[] = []
  if (/ring or amulet/.test(t)) out.push(...JEWELLERY)
  if (/\bjewel\b/.test(t)) out.push('Jewel')
  if (/\barmour\b/.test(t)) out.push(...ARMOUR)
  if (/martial weapon/.test(t)) out.push(...MARTIAL)
  if (/wand, staff or sceptre/.test(t)) out.push('Wand', 'Staff', 'Sceptre')
  if (/\bflask\b/.test(t)) out.push('Flask', 'Charm')
  if (/skill gem/.test(t)) out.push('Gem')
  return out
}

/** PoE 2's quality currency from its item text. */
export function poe2Quality (stackables: Record<string, { text?: string }>): QualityItem[] {
  const out: QualityItem[] = []
  for (const [name, s] of Object.entries(stackables)) {
    const text = s.text ?? ''
    const enh = /^Adds quality that enhances (.+?) modifiers on (.+?)(?: Replaces|$)/.exec(text)
    const imp = /^Improves the quality of (.+?)(?:, exceeding|$)/.exec(text)
    if (enh) out.push({ name, does: `${enh[1]} modifiers`, on: classesIn(enh[2]) })
    else if (imp && !/^Vaal /.test(name)) out.push({ name, does: `${imp[1].replace(/^an? /, '')} quality`, on: classesIn(imp[1]) })
  }
  return out.filter(q => q.on.length)
}

const norm = (s: string) => s.trim().toLowerCase().replace(/\s+/g, ' ')
const Q = /^(?:(?:quality|catalysts?)(?: (?:for|on|of))? (.+)|(.+) (?:quality|catalysts?)|(quality currency|catalysts))$/

export function qualityLookup (list: readonly QualityItem[]): Lookup {
  return (query, ctx) => {
    const m = Q.exec(norm(query))
    if (!m) return []
    const word = (m[1] ?? m[2] ?? '').trim()
    let hits: QualityItem[]
    let title: string
    if (!word) {
      hits = [...list]
      title = 'Quality currency'
    } else {
      const { cls } = parseClass(word)
      const gem = /^(gems?|skill gems?)$/.test(word)
      if (cls || gem) {
        const on = gem ? ['Gem'] : cls!.classes
        hits = list.filter(q => q.on.some(c => on.includes(c)))
        title = `Quality for ${gem ? 'gems' : cls!.label.toLowerCase()}`
      } else {
        // A kind of mod, typed in part or in full: "life", "attributes", "ele".
        // One letter is still being typed.
        const kind = word.replace(/ (?:modifiers?|mods?)$/, '')
        if (kind.length < 2) return []
        const has = (does: string) => [kind, kind.replace(/s$/, '')].some(k => ` ${does.toLowerCase().replace(/ modifiers$/, '')}`.includes(` ${k}`))
        hits = list.filter(q => has(q.does))
        title = `${hits.every(q => q.name.endsWith(' Catalyst')) ? 'Catalysts' : 'Quality'} for ${kind}`
      }
    }
    if (!hits.length) return []
    const rows: LookupRow[] = hits.map(q => ({ label: q.name, item: { name: q.name }, chaos: ctx.price(q.name), bulk: true, note: q.does }))
    return [{
      id: `quality:${title}`,
      group: 'Answer',
      name: title,
      sub: `${hits.length} · priced`,
      icon: 'fas fa-hammer',
      sections: [{ rows }],
      actions: []
    }]
  }
}
