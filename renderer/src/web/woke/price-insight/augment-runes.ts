// PoE 2: what each rune, soul core and idol gives on a kind of gear (the item
// list's `augment` field), for the price check's Augment lines (Guy's picks
// 2026-12-19, WOKEPOET-1101): "Add a mod" finds a line by the rune's name, and
// an Augment row's hover names the runes that give its line. The trade site
// matches the line, never the rune, so these are only words and hints.
// PoE 1's items have no `augment` field: every list here is empty there.
import { ITEMS_ITERATOR } from '@/assets/data'
import type { ItemCategory } from '@/parser'

interface Augment { categories: string[], string: string, values: number[] }
export interface Socketable { name: string, icon?: string, augment?: Augment[] }

export interface RuneLine {
  rune: string
  icon?: string
  /** The line as the trade site lists it, "#" for each number. */
  ref: string
  /** The line with its numbers. */
  line: string
  /** Its one number, when it has one: the Augment row's min. */
  value?: number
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

const fill = (a: Augment) => {
  let i = 0
  return a.string.replace(/#/g, () => String(a.values[i++] ?? '#'))
}

/** Every line a socketable gives on this gear; with no category, on any gear. */
export function runeLines (category: ItemCategory | undefined, all: readonly Socketable[] = socketables()): RuneLine[] {
  const cls = augmentClass(category)
  const out: RuneLine[] = []
  for (const s of all) {
    for (const a of s.augment ?? []) {
      if (cls && !a.categories.includes(cls)) continue
      out.push({ rune: s.name, icon: s.icon, ref: a.string, line: fill(a), value: a.values.length === 1 ? a.values[0] : undefined })
    }
  }
  return out
}

/** The runes and soul cores that give this line on this gear, each once. */
export function runesGiving (ref: string, category: ItemCategory | undefined, all?: readonly Socketable[]): string[] {
  return Array.from(new Set(runeLines(category, all).filter(l => l.ref === ref).map(l => l.rune)))
}

/** An Augment line's hover: what it searches, and which runes give it. */
export function augmentTip (ref: string, category: ItemCategory | undefined, not: boolean, all?: readonly Socketable[]): string {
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
