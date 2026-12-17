// Socketables in PoE 2's Ctrl+Space: runes, soul cores, idols and the other
// things a socket takes, by kind and by the slot they go in, priced. A
// provider of registry.ts; each socketable's own card is the item answers'
// (cards.ts), and "dexterity" alone already lists the ones that give it.
//
//   "runes", "soul cores", "idols", "socketables": that kind, priciest first.
//   "boots runes", "runes for boots": what each gives in boots.
//   "boots life", "helmet mana": the ones with that in boots, what it gives.
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { shallowRef } from 'vue'
import { ITEMS_ITERATOR } from '@/assets/data'
import { augmentLine, splitAugments } from './cards'
import type { Poe2Augment } from './cards'
import type { Lookup, LookupCard, LookupContext, LookupRow } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

export interface Socketable {
  name: string
  icon?: string
  kind: SocketKind
  // What it gives, by the item class it's socketed in (English class names
  // as the data has them: "Boots", "Two Hand Mace").
  lines: Array<{ categories: string[], line: string }>
}

export type SocketKind = 'rune' | 'core' | 'idol' | 'legacy' | 'eye' | 'other'
const KIND_LABEL: Record<SocketKind, string> = { rune: 'Runes', core: 'Soul cores', idol: 'Idols', legacy: 'Legacies', eye: 'Abyssal eyes', other: 'Other socketables' }
// By the data's tags (Aldur's runes and the Vaal soul cores have no kind in
// their names), a Legacy first: they're tagged runes too.
export function kindOfSocketable (name: string, tags: readonly string[] = []): SocketKind {
  if (/^Legacy of /.test(name)) return 'legacy'
  if (tags.some(t => t.startsWith('soul_core'))) return 'core'
  if (tags.includes('rune')) return 'rune'
  if (tags.includes('idol')) return 'idol'
  if (tags.includes('abyssal_eye')) return 'eye'
  if (/Soul Core/.test(name)) return 'core'
  if (/\bRune\b/.test(name)) return 'rune'
  if (/\bIdol\b/.test(name)) return 'idol'
  if (/^Legacy of /.test(name)) return 'legacy'
  return 'other'
}

export function readSocketables (items: Iterable<{ name: string, icon?: string, tags?: string[], craftable?: { category: string }, augment?: Poe2Augment[] }>): Socketable[] {
  const out = new Map<string, Socketable>()
  for (const i of items) {
    if (i.craftable?.category !== 'SoulCore') continue
    let s = out.get(i.name)
    if (!s) {
      s = { name: i.name, icon: i.icon, kind: kindOfSocketable(i.name, i.tags), lines: [] }
      out.set(i.name, s)
    }
    for (const a of splitAugments(i.augment ?? [])) {
      const line = augmentLine(a)
      const same = s.lines.find(l => l.line === line)
      if (same) same.categories = [...new Set([...same.categories, ...a.categories])]
      else s.lines.push({ categories: [...a.categories], line })
    }
  }
  return [...out.values()]
}

const MARTIAL = ['Bow', 'Claw', 'Crossbow', 'Dagger', 'Flail', 'One Hand Axe', 'One Hand Mace', 'One Hand Sword', 'Spear', 'Talisman', 'Two Hand Axe', 'Two Hand Mace', 'Two Hand Sword', 'Warstaff']
const ARMOUR = ['Helmet', 'Body Armour', 'Boots', 'Gloves', 'Buckler', 'Focus', 'Shield']
// What you might type for a slot, and the classes it means.
export const SLOTS: Array<{ label: string, words: string[], classes: string[] }> = [
  { label: 'Helmets', words: ['helmet', 'helmets', 'helm'], classes: ['Helmet'] },
  { label: 'Body armours', words: ['body', 'chest'], classes: ['Body Armour'] },
  { label: 'Boots', words: ['boots', 'boot'], classes: ['Boots'] },
  { label: 'Gloves', words: ['gloves', 'glove'], classes: ['Gloves'] },
  { label: 'Shields', words: ['shield', 'shields'], classes: ['Shield'] },
  { label: 'Bucklers', words: ['buckler', 'bucklers'], classes: ['Buckler'] },
  { label: 'Foci', words: ['focus', 'foci'], classes: ['Focus'] },
  { label: 'Armour', words: ['armour', 'armor'], classes: ARMOUR },
  { label: 'Martial weapons', words: ['weapon', 'weapons', 'martial'], classes: MARTIAL },
  { label: 'Bows', words: ['bow', 'bows'], classes: ['Bow'] },
  { label: 'Crossbows', words: ['crossbow', 'crossbows'], classes: ['Crossbow'] },
  { label: 'Spears', words: ['spear', 'spears'], classes: ['Spear'] },
  { label: 'Quarterstaves', words: ['quarterstaff', 'quarterstaves', 'warstaff'], classes: ['Warstaff'] },
  { label: 'Maces', words: ['mace', 'maces'], classes: ['One Hand Mace', 'Two Hand Mace'] },
  { label: 'Swords', words: ['sword', 'swords'], classes: ['One Hand Sword', 'Two Hand Sword'] },
  { label: 'Axes', words: ['axe', 'axes'], classes: ['One Hand Axe', 'Two Hand Axe'] },
  { label: 'Talismans', words: ['talisman', 'talismans'], classes: ['Talisman'] },
  { label: 'Staves', words: ['staff', 'staves'], classes: ['Staff'] },
  { label: 'Wands', words: ['wand', 'wands'], classes: ['Wand'] },
  { label: 'Sceptres', words: ['sceptre', 'sceptres', 'scepter'], classes: ['Sceptre'] }
]
const KIND_WORDS: Array<{ kind: SocketKind | 'all', words: string[] }> = [
  { kind: 'rune', words: ['rune', 'runes'] },
  { kind: 'core', words: ['soul core', 'soul cores', 'cores', 'core'] },
  { kind: 'idol', words: ['idol', 'idols'] },
  { kind: 'legacy', words: ['legacy', 'legacies'] },
  { kind: 'eye', words: ['abyssal eye', 'abyssal eyes', 'eyes'] },
  { kind: 'all', words: ['socketable', 'socketables', 'sockets', 'augment', 'augments'] }
]
const FILLER = new Set(['for', 'in', 'on', 'to', 'the', 'my', 'best', 'one', 'two', 'hand', 'handed'])

export const SOCKET_GROUP = 'Socketables'
// Most rows a card lists.
export const SOCKET_LIMIT = 25

const byPrice = (ctx: LookupContext) => (a: Socketable, b: Socketable) => (ctx.price(b.name) ?? -1) - (ctx.price(a.name) ?? -1) || a.name.localeCompare(b.name)
const row = (s: Socketable, ctx: LookupContext): LookupRow => ({ label: s.name, item: { name: s.name }, chaos: ctx.price(s.name), bulk: true })
const iconOf = (list: readonly Socketable[]) => list.find(s => s.icon && /^https?:/.test(s.icon))?.icon ?? 'fas fa-circle-dot'

// "soul cores" leaves `kind` core and nothing else; "boots life" a slot and "life".
export function parseQuery (query: string): { kind: SocketKind | 'all' | null, slot: typeof SLOTS[number] | null, rest: string[] } {
  let q = ` ${query.trim().toLowerCase().replace(/\s+/g, ' ')} `
  let kind: SocketKind | 'all' | null = null
  for (const k of KIND_WORDS) {
    for (const w of [...k.words].sort((a, b) => b.length - a.length)) {
      if (q.includes(` ${w} `)) {
        kind ??= k.kind
        q = q.replace(` ${w} `, ' ')
      }
    }
  }
  // Two-word slots first; "energy shield" is a stat, not a shield.
  q = q.replace(/ body armou?rs? /g, ' body ').replace(/ energy shield /g, ' energy_shield ')
  const words = q.split(' ').filter(Boolean)
  // The most specific slot named: "armour boots" is boots with armour on.
  const named = words.map(w => SLOTS.find(s => s.words.includes(w))).filter((s): s is typeof SLOTS[number] => !!s)
  const slot = named.find(s => s.label !== 'Armour') ?? named[0] ?? null
  const rest: string[] = []
  let used = false
  for (const w of words) {
    if (!used && slot?.words.includes(w)) { used = true; continue }
    if (!FILLER.has(w)) rest.push(w.replace('_', ' '))
  }
  return { kind, slot, rest }
}

function kindCard (kind: SocketKind | 'all', list: readonly Socketable[], ctx: LookupContext): LookupCard {
  const mine = list.filter(s => kind === 'all' || s.kind === kind).sort(byPrice(ctx))
  const label = kind === 'all' ? 'Socketables' : KIND_LABEL[kind]
  return {
    id: `poe2:socketables:${kind}`,
    group: SOCKET_GROUP,
    name: label,
    sub: `${mine.length} · priciest first`,
    icon: iconOf(mine),
    sections: [
      { text: ['Type a slot with it ("boots runes") for what each gives there, or a slot and a stat ("boots life").'] },
      { rows: mine.slice(0, SOCKET_LIMIT).map(s => row(s, ctx)) },
      ...mine.length > SOCKET_LIMIT ? [{ text: [`And ${mine.length - SOCKET_LIMIT} more: type a name or a slot to narrow.`] }] : []
    ],
    actions: kind === 'all' || kind === 'other' ? [] : [{ label: 'Find in stash', stash: kind === 'core' ? 'Soul Core' : kind === 'idol' ? 'Idol' : kind === 'legacy' ? 'Legacy of' : 'Rune' }]
  }
}

function slotCard (slot: typeof SLOTS[number], kind: SocketKind | 'all' | null, rest: string[], list: readonly Socketable[], ctx: LookupContext): LookupCard | null {
  const hits: Array<{ s: Socketable, lines: string[] }> = []
  for (const s of list) {
    if (kind && kind !== 'all' && s.kind !== kind) continue
    const lines = s.lines.filter(l => l.categories.some(c => slot.classes.includes(c)) && rest.every(w => l.line.toLowerCase().includes(w))).map(l => l.line)
    if (lines.length) hits.push({ s, lines })
  }
  if (!hits.length) return null
  hits.sort((a, b) => byPrice(ctx)(a.s, b.s))
  const shown = hits.slice(0, SOCKET_LIMIT)
  const what = kind && kind !== 'all' ? KIND_LABEL[kind] : 'Socketables'
  const name = `${what} for ${slot.label.toLowerCase()}${rest.length ? `: ${rest.join(' ')}` : ''}`
  return {
    id: `poe2:socketables:${slot.label}:${kind ?? ''}:${rest.join(' ')}`,
    group: SOCKET_GROUP,
    name,
    sub: `${hits.length} · priciest first`,
    icon: iconOf(shown.map(h => h.s)),
    sections: [
      { rows: shown.map(h => row(h.s, ctx)) },
      { label: `In ${slot.label.toLowerCase()}`, text: shown.map(h => `${h.s.name}: ${h.lines.join('; ')}`) },
      ...hits.length > SOCKET_LIMIT ? [{ text: [`And ${hits.length - SOCKET_LIMIT} more: add a word to narrow.`] }] : []
    ],
    actions: []
  }
}

export function socketableLookup (list: readonly Socketable[]): Lookup {
  return (query, ctx) => {
    if (query.trim().length < 4) return []
    // "unique crossbow" is the unique list's (lookups/unique-lists.ts).
    if (/(^|\s)uniques?(\s|$)/i.test(query)) return []
    const { kind, slot, rest } = parseQuery(query)
    if (slot) {
      // A slot alone is a base search ("boots"): only with a kind or a stat.
      if (!kind && !rest.length) return []
      // A stat of under 3 letters says nothing yet.
      if (rest.some(w => w.length < 3)) return []
      const card = slotCard(slot, kind, rest, list, ctx)
      return card ? [card] : []
    }
    // A kind alone: "runes", "soul cores".
    if (kind && !rest.length) return [kindCard(kind, list, ctx)]
    return []
  }
}

// Read from the item data on the first search.
const list = shallowRef<Socketable[] | null>(null)
onSharedDataChange(() => { list.value = null })
let cached: { list: Socketable[], lookup: Lookup } | null = null
export const provider: Poe2SearchProvider = {
  id: 'socketables',
  order: 45,
  lookup: () => {
    if (!list.value) {
      const read = readSocketables(ITEMS_ITERATOR('"category":"SoulCore"') as Iterable<Socketable & { tags?: string[], craftable?: { category: string }, augment?: Poe2Augment[] }>)
      // The data isn't loaded yet: tried again as you type.
      if (!read.length) {
        return (query, ctx) => {
          const again = readSocketables(ITEMS_ITERATOR('"category":"SoulCore"') as Iterable<Socketable & { tags?: string[], craftable?: { category: string }, augment?: Poe2Augment[] }>)
          if (!again.length) return []
          list.value = again
          return socketableLookup(again)(query, ctx)
        }
      }
      list.value = read
    }
    if (cached?.list !== list.value) cached = { list: list.value, lookup: socketableLookup(list.value) }
    return cached.lookup
  }
}
