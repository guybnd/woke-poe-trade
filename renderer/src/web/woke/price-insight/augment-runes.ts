// PoE 2: what each rune, soul core and idol gives on a kind of gear (the item
// list's `augment` field), for the price check's Augment lines (Guy's picks
// 2026-12-19, WOKEPOET-1101): "Add a mod" finds a line by the rune's name, and
// an Augment row's hover names the runes that give its line. The trade site
// matches the line, never the rune, so these are only words and hints.
// PoE 1's items have no `augment` field: every list here is empty there.
import { ITEMS_ITERATOR, ITEM_BY_REF } from '@/assets/data'
import type { ItemCategory } from '@/parser'

interface Augment { categories: string[], string: string, values: number[], tradeId?: string[] | null }
export interface Socketable { name: string, icon?: string, augment?: Augment[] }

/** What the price check knows of the item: its class, and its base for a shield's kind. */
// (Items carry their data line's tags, which BaseType doesn't type.)
type Tagged = { tags?: readonly string[] }
export interface AugmentItem { category?: ItemCategory, info?: { namespace?: string, unique?: { base: string } }, uniqueBase?: object, rawText?: string }

export interface RuneLine {
  rune: string
  icon?: string
  /** The line as the trade site lists it, "#" for each number. */
  ref: string
  /** The line with its numbers. */
  line: string
  /** Its one number, when it has one: the Augment row's min. */
  value?: number
  /** The trade site's rune.stat ids for the line. */
  tradeId?: string[]
}

let cache: { src: unknown, list: Socketable[] } | null = null
function socketables (): Socketable[] {
  if (cache?.src !== ITEMS_ITERATOR) {
    const list: Socketable[] = []
    for (const r of ITEMS_ITERATOR('"augment"')) {
      const s = r as unknown as Socketable
      if (s.augment?.length) list.push(s)
    }
    cache = { src: ITEMS_ITERATOR, list }
  }
  return cache.list
}

/** The item's category as the augment data names it ("One Hand Axe"). */
export function augmentClass (category: ItemCategory | undefined): string | undefined {
  return category?.replace(/^One-Handed /, 'One Hand ').replace(/^Two-Handed /, 'Two Hand ')
}

// A shield's kind, which some lines name (the game's "Parrying Shields" are
// bucklers and targes, its "Other Shields" tower and crest shields).
const SHIELD_KINDS = ['Targe', 'Tower Shield', 'Crest Shield']
function shieldKind (tags: readonly string[] | undefined): string[] {
  if (!tags) return SHIELD_KINDS
  if (tags.includes('targe')) return ['Targe']
  if (tags.includes('crest')) return ['Crest Shield']
  return ['Tower Shield']
}

export function baseTags (item: AugmentItem): readonly string[] | undefined {
  const own = (b: object | undefined) => (b as Tagged | undefined)?.tags
  if (own(item.uniqueBase)) return own(item.uniqueBase)
  if (item.info?.namespace === 'UNIQUE') {
    const base = item.info.unique?.base
    return base ? own(ITEM_BY_REF('ITEM', base)?.[0]) : undefined
  }
  return own(item.info)
}

/**
 * The class names an augment line can name for this item: its class, and for a
 * shield its kind. With no base to read, every kind, so no line is hidden wrongly.
 */
// Uniques whose sockets count as other gear: The Bringer of Rain ("as though it
// was a Body Armour"), Atziri's Splendour and Darkness Enthroned (a random
// kind, so any line; trade lists Splendours with helmet and boots lines).
const AS_THOUGH = /bonuses from Socketed [^\n]*as though it was (?:also )?(?:an? )?([^\n]+)/i

export function augmentClasses (item: AugmentItem | ItemCategory | undefined): string[] | undefined {
  const it: AugmentItem = typeof item === 'object' ? item : { category: item }
  const cls = augmentClass(it.category)
  if (!cls) return undefined
  const as = it.rawText ? AS_THOUGH.exec(it.rawText) : null
  if (as) {
    const other = as[1].trim().replace(/\.$/, '')
    // A named kind adds that kind's lines; anything else (a random kind) means every line.
    return /^(Body Armour|Helmet|Gloves|Boots|Shield|Focus|Buckler)$/.test(other) ? [cls, other] : undefined
  }
  return cls === 'Shield' ? [cls, ...shieldKind(baseTags(it))] : [cls]
}

const fill = (a: Augment) => {
  let i = 0
  const line = a.string.replace(/#/g, () => String(a.values[i++] ?? '#'))
  // The game writes a flat "to" bonus with its sign: "+9 to Dexterity".
  return /^#%? to /.test(a.string) && !line.startsWith('-') ? `+${line}` : line
}

/** Every line a socketable gives on this gear; with no category, on any gear. */
export function runeLines (item: AugmentItem | ItemCategory | undefined, all: readonly Socketable[] = socketables()): RuneLine[] {
  const classes = augmentClasses(item)
  const out: RuneLine[] = []
  for (const s of all) {
    for (const a of s.augment ?? []) {
      if (classes && !a.categories.some(c => classes.includes(c))) continue
      out.push({ rune: s.name, icon: s.icon, ref: a.string, line: fill(a), value: a.values.length === 1 ? a.values[0] : undefined, tradeId: a.tradeId ?? undefined })
    }
  }
  return out
}

/**
 * The rune.stat ids no known rune, soul core or idol gives on this gear while
 * one gives them on other gear: Add a mod leaves their Augment copy out here.
 * A line no socketable in the data gives (an older rune, a unique's own) is
 * never in it: unknown is shown, never hidden. Empty with no category, and
 * for gear outside FILTERED.
 */
// The classes the game's "All Equipment" lines name: gear whose rune data is
// whole. Elsewhere (traps, jewellery, quivers, charms, jewels) the data has
// few or no lines, so nothing is left out there.
const FILTERED = new Set(['Bow', 'Claw', 'Crossbow', 'Dagger', 'Flail', 'One Hand Axe', 'One Hand Mace', 'One Hand Sword', 'Spear', 'Talisman', 'Two Hand Axe', 'Two Hand Mace', 'Two Hand Sword', 'Warstaff', 'Staff', 'Wand', 'Helmet', 'Body Armour', 'Boots', 'Gloves', 'Buckler', 'Focus', 'Shield', 'Sceptre'])

export function augmentIdsOffItem (item: AugmentItem | ItemCategory | undefined, all: readonly Socketable[] = socketables()): Set<string> {
  const out = new Set<string>()
  const classes = augmentClasses(item)
  if (!classes || !FILTERED.has(classes[0])) return out
  const fits = new Set<string>()
  for (const s of all) {
    for (const a of s.augment ?? []) {
      const ids = a.tradeId ?? []
      if (a.categories.some(c => classes.includes(c))) ids.forEach(id => fits.add(id))
      else ids.forEach(id => out.add(id))
    }
  }
  for (const id of fits) out.delete(id)
  return out
}

/** The runes and soul cores that give this line on this gear, each once. */
export function runesGiving (ref: string, category: AugmentItem | ItemCategory | undefined, all?: readonly Socketable[]): string[] {
  return Array.from(new Set(runeLines(category, all).filter(l => l.ref === ref).map(l => l.rune)))
}

/**
 * The art for a socketed line: a rune that gives this much, or this much from a few of it
 * (54% from three 18% runes), else any that gives the line. None for a line no rune in the data gives.
 */
export function runeIcon (ref: string, value: number | undefined, item: AugmentItem, all?: readonly Socketable[]): string | undefined {
  const lines = runeLines(item, all).filter(l => l.ref === ref && l.icon)
  const times = (l: RuneLine) => (value && l.value) ? value / l.value : 0
  const whole = lines.filter(l => times(l) >= 1 && times(l) <= 6 && Number.isInteger(times(l)))
  return (whole.sort((a, b) => times(a) - times(b))[0] ?? lines[0])?.icon
}

/** An Augment line's hover: what it searches, and which runes give it. */
export function augmentTip (ref: string, category: AugmentItem | ItemCategory | undefined, not: boolean, all?: readonly Socketable[]): string {
  const head = not
    ? 'Leaves out listings with this line from a rune or soul core.'
    : 'A line from a rune or soul core in the item\'s sockets.'
  const runes = runesGiving(ref, category, all)
  return runes.length ? `${head}\nGiven by ${listWords(runes)}.` : head
}

function listWords (names: string[]): string {
  const shown = names.slice(0, 8)
  const more = names.length - shown.length
  if (more > 0) return `${shown.join(', ')} and ${more} more`
  return shown.length > 1 ? `${shown.slice(0, -1).join(', ')} and ${shown[shown.length - 1]}` : shown[0]
}
