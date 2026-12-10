// Omen guide in PoE 2's Ctrl+Space: every omen's effect and price, grouped by
// the craft it changes. "omen" lists them all by craft; a craft's name
// ("exalted", "annul", "desecrat") or an omen's ("sinistral") gives that
// craft's omens, priced, with what each does. A provider of registry.ts.
//
// Effects are poe2wiki's item text (data/poe2/item-text.json); the omens the
// wiki pack has no text for yet take poe2db's wording from MISSING below.
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { shallowRef } from 'vue'
import { ITEMS_ITERATOR } from '@/assets/data'
import { loadPoe2ItemText } from '@/assets/data/poe2/wiki'
import { matchRank } from '../search'
import { isImageIcon } from '../lookups/types'
import type { Lookup, LookupCard, LookupContext, LookupRow, LookupSection } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

export interface Omen {
  name: string
  icon?: string
  // What it does, from "your next ..." on; null when no source has it.
  text: string | null
}

// Omens newer than the wiki pack (Dec 2026), in poe2db's words.
const MISSING: Record<string, string> = {
  'Omen of Corruption': 'your next Vaal Orb will always result in change',
  'Omen of Dextral Alchemy': 'your next Orb of Alchemy will result in the maximum number of suffix modifiers',
  'Omen of Sinistral Alchemy': 'your next Orb of Alchemy will result in the maximum number of prefix modifiers',
  'Omen of Dextral Coronation': 'your next Regal Orb will add only suffix modifiers',
  'Omen of Sinistral Coronation': 'your next Regal Orb will add only prefix modifiers',
  'Omen of Homogenising Coronation': 'your next Regal Orb will add a Modifier of the same type as an existing Modifier on the Item',
  'Omen of Homogenising Exaltation': 'your next Exalted Orb will add a Modifier of the same type as an existing Modifier on the Item',
  'Omen of Greater Annulment': 'your next Orb of Annulment will remove two modifiers'
}

// The crafts, in the order a crafter reaches for them. `test` reads the
// effect; `words` are what you might type for it.
export interface OmenCraft {
  id: string
  label: string
  // The item it changes, for its tooltip and price; none for a group.
  item?: string
  words: string[]
  test: RegExp
}
export const OMEN_CRAFTS: OmenCraft[] = [
  { id: 'exalt', label: 'Exalted Orb', item: 'Exalted Orb', words: ['exalt'], test: /Exalted Orb/ },
  { id: 'regal', label: 'Regal Orb', item: 'Regal Orb', words: ['regal'], test: /Regal Orb/ },
  { id: 'alch', label: 'Orb of Alchemy', item: 'Orb of Alchemy', words: ['alchemy', 'alch'], test: /Orb of Alchemy/ },
  { id: 'annul', label: 'Orb of Annulment', item: 'Orb of Annulment', words: ['annulment', 'annul'], test: /Orb of Annulment/ },
  { id: 'chaos', label: 'Chaos Orb', item: 'Chaos Orb', words: ['chaos orb'], test: /Chaos Orb/ },
  { id: 'divine', label: 'Divine Orb', item: 'Divine Orb', words: ['divine'], test: /Divine Orb/ },
  { id: 'chance', label: 'Orb of Chance', item: 'Orb of Chance', words: ['chance'], test: /Orb of Chance/ },
  { id: 'vaal', label: 'Vaal Orb', item: 'Vaal Orb', words: ['vaal'], test: /Vaal Orb/ },
  { id: 'essence', label: 'Essences', words: ['essence'], test: /Essence/ },
  { id: 'desecrate', label: 'Desecration', words: ['desecrat'], test: /Desecrat/ },
  { id: 'logbook', label: 'Expedition logbooks', words: ['logbook', 'expedition', 'saga'], test: /Logbook/ },
  { id: 'survival', label: 'Staying alive', words: ['low life'], test: /Low Life|Experience loss/ },
  { id: 'gold', label: 'Gambling and selling', words: ['gamble', 'vendor'], test: /Gold|Gamble/ },
  { id: 'encounter', label: 'Encounters', words: ['shrine', 'strongbox', 'possessed'], test: /Shrine|Strongbox|Rogue Exile|Possessed/ }
]
const OTHER: OmenCraft = { id: 'other', label: 'Other', words: [], test: /$^/ }

export function craftOf (omen: Omen): OmenCraft {
  if (!omen.text) return OTHER
  return OMEN_CRAFTS.find(c => c.test.test(omen.text!)) ?? OTHER
}

const PREFIX = /^While this item is active in your inventory\s+/i
// Every omen in the item data, with its effect. Sagas are Expedition's omens.
export function readOmens (items: Iterable<{ name: string, icon?: string, craftable?: { category: string } }>, text: (name: string) => string | undefined): Omen[] {
  const out = new Map<string, Omen>()
  for (const i of items) {
    if (i.craftable?.category !== 'Omen' || out.has(i.name)) continue
    const t = text(i.name)?.replace(PREFIX, '') ?? MISSING[i.name] ?? null
    out.set(i.name, { name: i.name, icon: i.icon, text: t })
  }
  return [...out.values()]
}

// "your next Exalted Orb will add only suffix modifiers" -> "Next Exalted Orb
// will add only suffix modifiers".
export function effectLine (omen: Omen): string {
  if (!omen.text) return 'No effect text in the data yet.'
  const t = omen.text.replace(/^your next /i, 'next ').replace(/^the next /i, 'next ')
  return t.charAt(0).toUpperCase() + t.slice(1)
}
// "Omen of Sinistral Exaltation" -> "Sinistral Exaltation".
const shortName = (name: string) => name.replace(/^Omen of /, '')

const omenRow = (o: Omen, ctx: LookupContext): LookupRow => ({ label: o.name, item: { name: o.name }, chaos: ctx.price(o.name), bulk: true })
const byPrice = (ctx: LookupContext) => (a: Omen, b: Omen) => (ctx.price(b.name) ?? -1) - (ctx.price(a.name) ?? -1) || a.name.localeCompare(b.name)

export const OMEN_GROUP = 'Omen guide'

function craftCard (craft: OmenCraft, omens: Omen[], ctx: LookupContext): LookupCard {
  const list = [...omens].sort(byPrice(ctx))
  const sections: LookupSection[] = [
    { rows: list.map(o => omenRow(o, ctx)) },
    { label: 'What each does', text: list.map(o => `${shortName(o.name)}: ${effectLine(o)}`) }
  ]
  if (craft.item) sections.push({ label: 'Changes', rows: [{ label: craft.item, item: { name: craft.item }, chaos: ctx.price(craft.item), bulk: true }] })
  sections.push({ text: ['Right click an omen to make it active; the next craft of its kind uses it up.'] })
  const icon = list.find(o => o.icon && isImageIcon(o.icon))?.icon ?? 'fas fa-eye'
  return {
    id: `poe2:omens:${craft.id}`,
    group: OMEN_GROUP,
    name: `Omens for ${craft.label}`,
    sub: `${list.length} ${list.length === 1 ? 'omen' : 'omens'} · ${list.map(o => shortName(o.name)).slice(0, 3).join(', ')}${list.length > 3 ? '…' : ''}`,
    icon,
    tip: craft.item ? { name: craft.item } : undefined,
    sections,
    actions: [{ label: 'Find omens in stash', stash: 'Omen' }]
  }
}

function guideCard (byCraft: Map<OmenCraft, Omen[]>, ctx: LookupContext): LookupCard {
  const sections: LookupSection[] = []
  let count = 0
  for (const [craft, list] of byCraft) {
    count += list.length
    // "Exalted Orb omens": a bare item name would need its own tooltip.
    sections.push({ label: `${craft.label} omens`, rows: [...list].sort(byPrice(ctx)).map(o => omenRow(o, ctx)) })
  }
  return {
    id: 'poe2:omens:guide',
    group: OMEN_GROUP,
    name: 'Omen guide',
    sub: `${count} omens by the craft they change`,
    icon: 'fas fa-eye',
    sections: [{ text: ['Type a craft (exalted, annul, desecrate) for its omens and what each does.'] }, ...sections],
    actions: [{ label: 'Find omens in stash', stash: 'Omen' }]
  }
}

export function groupOmens (omens: readonly Omen[]): Map<OmenCraft, Omen[]> {
  const map = new Map<OmenCraft, Omen[]>()
  for (const c of [...OMEN_CRAFTS, OTHER]) {
    const list = omens.filter(o => craftOf(o) === c)
    if (list.length) map.set(c, list)
  }
  return map
}

export function omenLookup (omens: readonly Omen[]): Lookup {
  const byCraft = groupOmens(omens)
  return (query, ctx) => {
    const q = query.trim().toLowerCase()
    if (q.length < 3) return []
    if ('omen guide'.startsWith(q) || q === 'omens') return [guideCard(byCraft, ctx)]
    if (q.length < 4) return []
    const hits = new Set<OmenCraft>()
    // A card's own name works too: "omens for exalted orb".
    const asked = q.replace(/^omens? for\s+/, '')
    for (const [craft] of byCraft) {
      if (craft === OTHER) continue
      // The start of a word for it ("annul", "desecrat"), or of its name.
      if (craft.words.some(w => w.startsWith(asked) || asked === w) || matchRank(craft.label, asked) === 0) hits.add(craft)
    }
    // The start of an omen's own name ("sinistral", "omen of the hunt"): its
    // craft, so its siblings show beside it.
    const named = q.replace(/^omen( of)?\s*/, '').replace(/^the\s+/, '')
    if (named.length >= 4) {
      for (const o of omens) if (matchRank(shortName(o.name).replace(/^the /i, ''), named) === 0) hits.add(craftOf(o))
    }
    // In craft order, as the guide lists them.
    return [...byCraft.keys()].filter(c => hits.has(c)).slice(0, 3).map(c => craftCard(c, byCraft.get(c)!, ctx))
  }
}

// The item text loads on the first search; no answers until it's in.
const omens = shallowRef<Omen[] | null>(null)
let askedAt = 0
onSharedDataChange(() => { omens.value = null; askedAt = 0 })
function load () {
  if (omens.value || Date.now() - askedAt < 60_000) return
  const mine = askedAt = Date.now()
  loadPoe2ItemText()
    .then(text => {
      if (askedAt !== mine) return
      const list = readOmens(ITEMS_ITERATOR('"craftable":{"category":"Omen"') as Iterable<Omen & { craftable?: { category: string } }>, n => text.stackable(n)?.text)
      if (list.length) omens.value = list
      else askedAt = 0
    })
    .catch(e => { console.warn('[search] PoE 2 omens', e) })
}

let cached: { list: Omen[], lookup: Lookup } | null = null
export const provider: Poe2SearchProvider = {
  id: 'omens',
  order: 40,
  lookup: () => {
    const list = omens.value
    if (!list) {
      load()
      // Asked again as you type, so a failed load is tried again (a minute on).
      return () => { load(); return [] }
    }
    if (cached?.list !== list) cached = { list, lookup: omenLookup(list) }
    return cached.lookup
  }
}
