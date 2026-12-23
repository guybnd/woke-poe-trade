// Ctrl+Space's result rows, and how each kind reads: a price, an item with no
// price, a card, or something to open or do.
import { ITEM_BY_REF } from '@/assets/data'
import type { BaseType } from '@/assets/data/interfaces'
import { itemRefFromName } from '../ui/tooltip/item-text-ref'
import { beastKindLabel } from '../mechanics/beast-kinds'
import { basesOfUnique } from '../shared/uniques-on-base'
import { baseUniqueName, groupKey, groupTip, typeLabel, variantLabels } from './search'
import type { PriceGroup } from './search'
import type { Section } from './groups'
import type { LookupCard } from './lookups/types'
import type { ModKind } from './mod-index'
import type { SearchLine } from './widget'

// `line`: a row of the empty box's Saved or Recent, with its save and remove buttons.
// `mod`: a mod search's hit, the line it matched in pieces with the typed words lit.
export interface ModMark { line: string, parts: Array<{ text: string, lit: boolean }>, kind: ModKind, pool: boolean }
// `under`: tucked under the row before it, a base's unique under the base.
interface Base { id: string, name: string, sub: string, line?: SearchLine, saved?: boolean, mod?: ModMark, under?: boolean }
export interface PriceEntry extends Base { kind: 'price', group: PriceGroup }
export interface ItemEntry extends Base { kind: 'item', info: BaseType }
export interface ActionEntry extends Base { kind: 'tool' | 'command' | 'setting' | 'more' | 'again', icon: string, about: string, verb: string, keys?: string | null, aliases?: string[], action: () => void }
export interface LookupEntry extends Base { kind: 'lookup', icon: string, card: LookupCard }
export type Entry = PriceEntry | ItemEntry | ActionEntry | LookupEntry
// A group of them under its heading.
export type Found = Section<Entry>

export function nsOf (type: string): BaseType['namespace'] {
  return /^Unique/.test(type) ? 'UNIQUE' : /Gem/.test(type) ? 'GEM' : type === 'DivinationCard' ? 'DIVINATION_CARD' : 'ITEM'
}

export function infoFor (entry: PriceEntry | ItemEntry): BaseType | undefined {
  if (entry.kind === 'item') return entry.info
  // poe.ninja's names are the English ones, whatever the game's language.
  return ITEM_BY_REF(nsOf(entry.group.type), baseUniqueName(entry.group.name))?.[0]
}

// The unique a row is, by its English name (a Foulborn row: its plain one).
export function uniqueOf (entry: Entry | null): string | null {
  if (entry?.kind === 'price') return nsOf(entry.group.type) === 'UNIQUE' ? baseUniqueName(entry.group.name) : null
  return entry?.kind === 'item' && entry.info.namespace === 'UNIQUE' ? entry.info.refName : null
}

// A captured beast's type reads "Beast · Amphibian · Deep".
export function kindLabel (type: string, name: string) {
  const kind = type === 'Beast' ? beastKindLabel(name) : undefined
  return kind ? `${typeLabel(type)} · ${kind}` : typeLabel(type)
}

export function priceEntry (group: PriceGroup): PriceEntry {
  return {
    kind: 'price',
    id: `p:${groupKey(group)}`,
    name: group.name,
    sub: group.variants.length > 1 ? `${group.variants.length} prices` : (group.variants[0].variant || kindLabel(group.type, group.name)),
    group
  }
}

// What each price row of a group is called: its variant, or its base when a
// unique comes on several.
export function rowLabels (group: PriceGroup) {
  return variantLabels(group, group.variants.length > 1 && nsOf(group.type) === 'UNIQUE' ? basesOfUnique(baseUniqueName(group.name)) : [])
}

// A unique found through its base says which base: one of `shown` if it's on
// several, in the game's language.
export function onBaseEntry (group: PriceGroup, shown?: ReadonlySet<string>): PriceEntry {
  const entry = priceEntry(group)
  const bases = basesOfUnique(baseUniqueName(group.name))
  const ref = bases.find(b => shown?.has(b)) ?? bases[0]
  if (ref) {
    const base = ITEM_BY_REF('ITEM', ref)?.[0]?.name ?? ref
    entry.sub = group.variants.length > 1 ? `${base} · ${group.variants.length} prices` : base
  }
  return entry
}

export function itemEntry (info: BaseType, sub: string): ItemEntry {
  return { kind: 'item', id: `i:${info.namespace}:${info.name}`, name: info.name, sub, info }
}

export function cardEntry (card: LookupCard): LookupEntry {
  return { kind: 'lookup', id: `l:${card.id}`, name: card.name, sub: card.sub, icon: card.icon, card }
}

// One section per card group, in the order they came; `only` keeps those
// groups, `skip` leaves them out.
export function cardSections (cards: readonly LookupCard[], only: string[] | null, skip: string[] = []): Found[] {
  const byGroup = new Map<string, Entry[]>()
  for (const card of cards) {
    if (only ? !only.includes(card.group) : skip.includes(card.group)) continue
    const list = byGroup.get(card.group) ?? []
    list.push(cardEntry(card))
    byGroup.set(card.group, list)
  }
  return [...byGroup].map(([label, entries]) => ({ label, entries }))
}

// What hovering a row shows: poe.ninja's names and refName are English, as the
// tooltip's data is.
export function tipOf (entry: Entry) {
  if (entry.kind === 'price') return groupTip(entry.group)
  if (entry.kind === 'item') return { name: entry.info.refName }
  // A card about an item (a Viscera, a gem, a div card) shows that item.
  if (entry.kind === 'lookup' && entry.card.notItem) return null
  if (entry.kind === 'lookup') return entry.card.tip ?? itemRefFromName(entry.card.title ?? entry.card.name)
  // A past search that is an item's name shows that item.
  if (entry.kind === 'again') return itemRefFromName(entry.name)
  return null
}
