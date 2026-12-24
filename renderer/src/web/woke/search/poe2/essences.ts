// Essence crafting in PoE 2's Ctrl+Space, as PoE 1's bench crafts
// (lookups/craft.ts): type a mod and a slot ("life boots", "fire res ring",
// "essence boots") and get the essences that add it, each tier's roll on that
// slot, priced. A provider of registry.ts.
//
// The mods are each essence's item text (the game's, data/poe2/item-text.json):
// "Belt, Body Armour, Helmet or Shield: +(85-99) to maximum Life Amulet, ...".
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { shallowRef } from 'vue'
import { ITEM_BY_REF } from '@/assets/data'
import { loadPoe2ItemText } from '@/assets/data/poe2/wiki'
import type { Lookup, LookupCard, LookupContext, LookupRow } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

export type EssenceTier = 'Lesser' | 'Normal' | 'Greater' | 'Perfect'
export const TIERS: EssenceTier[] = ['Lesser', 'Normal', 'Greater', 'Perfect']

export interface EssenceLine { slots: string[], text: string }
export interface Essence {
  name: string
  // "Essence of the Body", every tier's family.
  family: string
  tier: EssenceTier
  // Perfect and the corrupted essences go on a rare and swap a random mod.
  onRare: boolean
  lines: EssenceLine[]
}

// The slot names the item text uses, longest first so "Body Armour" wins over
// "Armour".
const SLOT_NAMES = ['One Handed Melee Weapon', 'Two Handed Melee Weapon', 'Melee Weapon', 'Martial Weapon', 'Body Armour', 'Crossbow', 'Equipment', 'Jewellery', 'Sceptre', 'Helmet', 'Shield', 'Amulet', 'Gloves', 'Quiver', 'Armour', 'Boots', 'Focus', 'Staff', 'Wand', 'Belt', 'Ring', 'Trap', 'Bow']
const SLOT = `(?:${SLOT_NAMES.join('|')})`
const SLOT_LIST = new RegExp(`(${SLOT}(?:, ${SLOT})*(?: or ${SLOT})?): `, 'g')

export function parseEssence (name: string, text: string): Essence | null {
  const m = /^(Lesser |Greater |Perfect )?(Essence of .+|\S+ Essence)$/.exec(name)
  if (!m) return null
  // "guaranteed Fractured Crafted modifier" on Essence of the Breach.
  const lead = /guaranteed (?:Fractured Crafted )?modifier/.exec(text)
  if (!lead) return null
  const body = text.slice(lead.index + lead[0].length).trim()
  const heads = [...body.matchAll(SLOT_LIST)]
  const lines: EssenceLine[] = []
  heads.forEach((h, i) => {
    const end = i + 1 < heads.length ? heads[i + 1].index : body.length
    const mod = body.slice(h.index + h[0].length, end).trim()
    if (mod) lines.push({ slots: h[1].split(/, | or /), text: mod })
  })
  if (!lines.length) return null
  return {
    name,
    family: m[2],
    tier: (m[1]?.trim() as EssenceTier | undefined) ?? 'Normal',
    onRare: /^Removes/.test(text),
    lines
  }
}

// What each slot word in the item text covers, by the slots you can type.
const COVERS: Record<string, string[]> = {
  'One Handed Melee Weapon': ['one hand', 'weapon'],
  'Two Handed Melee Weapon': ['two hand', 'weapon'],
  'Melee Weapon': ['one hand', 'two hand', 'weapon'],
  'Martial Weapon': ['one hand', 'two hand', 'bow', 'crossbow', 'trap', 'weapon'],
  'Armour': ['body armour', 'helmet', 'gloves', 'boots', 'shield'],
  'Jewellery': ['ring', 'amulet'],
  'Equipment': ['body armour', 'helmet', 'gloves', 'boots', 'shield', 'ring', 'amulet', 'belt', 'one hand', 'two hand', 'bow', 'crossbow', 'trap', 'weapon', 'quiver', 'focus', 'wand', 'staff', 'sceptre']
}
const covers = (slot: string, want: string) => (COVERS[slot] ?? [slot.toLowerCase()]).includes(want)

// What you might type for a slot.
const SLOT_WORDS: Record<string, string> = {
  boots: 'boots',
  boot: 'boots',
  gloves: 'gloves',
  glove: 'gloves',
  helmet: 'helmet',
  helm: 'helmet',
  body: 'body armour',
  // "armour" alone is a mod word (Essence of Enhancement), not a slot.
  chest: 'body armour',
  shield: 'shield',
  belt: 'belt',
  ring: 'ring',
  rings: 'ring',
  amulet: 'amulet',
  ammy: 'amulet',
  amu: 'amulet',
  quiver: 'quiver',
  focus: 'focus',
  wand: 'wand',
  staff: 'staff',
  sceptre: 'sceptre',
  bow: 'bow',
  crossbow: 'crossbow',
  trap: 'trap',
  traps: 'trap',
  weapon: 'weapon'
}
// Short words players use for a mod.
const MOD_WORDS: Record<string, string> = {
  res: 'resist',
  resist: 'resist',
  resists: 'resist',
  ms: 'movement speed',
  ias: 'attack speed',
  as: 'attack speed',
  cs: 'cast speed',
  crit: 'critical',
  phys: 'physical',
  ele: 'elemental',
  str: 'strength',
  dex: 'dexterity',
  int: 'intelligence',
  es: 'energy shield',
  hp: 'life'
}
const SKIP = new Set(['essence', 'essences', 'of', 'the', 'on', 'for', 'with', 'a', 'an', 'to', 'craft'])

export interface EssenceAsk { slot: string | null, words: string[], named: boolean }
export function readAsk (query: string): EssenceAsk | null {
  const raw = query.toLowerCase().replace(/[^a-z0-9% ]+/g, ' ').split(/\s+/).filter(Boolean)
  if (!raw.length) return null
  const named = raw.some(w => w === 'essence' || w === 'essences')
  let slot: string | null = null
  const words: string[] = []
  for (let i = 0; i < raw.length; i++) {
    const two = i + 1 < raw.length ? `${raw[i]} ${raw[i + 1]}` : ''
    if (two === 'body armour') { slot = 'body armour'; i++; continue }
    if (two === 'one hand' || two === 'two hand') { slot = two; i++; continue }
    const s = SLOT_WORDS[raw[i]]
    if (s && !slot) { slot = s; continue }
    if (SKIP.has(raw[i])) continue
    words.push(MOD_WORDS[raw[i]] ?? raw[i])
  }
  return { slot, words, named }
}

// The essence's line for a slot (the first that covers it), or its first line
// when no slot was asked.
export function lineFor (e: Essence, slot: string | null): EssenceLine | undefined {
  return slot ? e.lines.find(l => l.slots.some(s => covers(s, slot))) : e.lines[0]
}

const matches = (line: EssenceLine, words: readonly string[]) => {
  const t = line.text.toLowerCase()
  return words.every(w => t.includes(w))
}

const iconOf = (name: string) => ITEM_BY_REF('ITEM', name)?.[0]?.icon ?? 'fas fa-flask'
const slotLabel = (slot: string) => slot.replace(/\b\w/g, c => c.toUpperCase()).replace('One Hand', 'One Handed Weapon').replace('Two Hand', 'Two Handed Weapon')

export const ESSENCE_GROUP = 'Essences'

function familyCard (family: string, list: Essence[], slot: string | null, words: readonly string[], ctx: LookupContext): LookupCard | null {
  const rows: LookupRow[] = []
  const lines: string[] = []
  for (const tier of TIERS) {
    const e = list.find(x => x.tier === tier)
    if (!e) continue
    // Without a slot, the line that has the words (else the first).
    const line = slot ? lineFor(e, slot) : (e.lines.find(l => matches(l, words)) ?? e.lines[0])
    if (!line || (words.length && !matches(line, words))) continue
    rows.push({ label: e.name, item: { name: e.name }, chaos: ctx.price(e.name), bulk: true, note: line.text })
    lines.push(line.text)
  }
  if (!rows.length) return null
  const onRare = list.filter(e => e.onRare && rows.some(r => r.label === e.name)).map(e => e.name)
  const text = [rows.length > onRare.length ? 'On a magic item: makes it rare with this mod.' : null,
    onRare.length ? `${onRare.join(', ')}: on a rare item, swaps a random mod for this one.` : null].filter((t): t is string => t != null)
  const first = rows[0].label
  return {
    id: `poe2:essence:${family}:${slot ?? ''}`,
    group: ESSENCE_GROUP,
    name: slot ? `${family} on ${slotLabel(slot)}` : family,
    sub: `${lines[lines.length - 1]} · ${rows.length} ${rows.length === 1 ? 'tier' : 'tiers'}`,
    icon: iconOf(first),
    tip: { name: first },
    sections: [{ rows }, { text }],
    actions: [{ label: 'Find essences in stash', stash: 'Essence' }]
  }
}

export function essenceLookup (essences: readonly Essence[]): Lookup {
  const byFamily = new Map<string, Essence[]>()
  for (const e of essences) byFamily.set(e.family, [...byFamily.get(e.family) ?? [], e])
  return (query, ctx) => {
    if (query.trim().length < 4) return []
    // An essence by its name ("essence of the body", "greater essence of
    // ice"): that family's card, every slot.
    const named = query.trim().toLowerCase().replace(/^(lesser|greater|perfect)\s+/, '')
    if (/^essence of\s+\S|^\S+ essence$/.test(named)) {
      const fams = [...byFamily.keys()].filter(f => f.toLowerCase().startsWith(named))
      if (fams.length) return fams.slice(0, 4).map(f => familyCard(f, byFamily.get(f)!, null, [], ctx)).filter((c): c is LookupCard => c != null)
    }
    const ask = readAsk(query)
    if (!ask) return []
    // A mod's words, or "essence" with a slot. A bare slot word ("boots") is
    // an item search.
    if (!ask.words.length && !(ask.named && ask.slot)) return []
    if (ask.words.join('').length < 3 && !ask.named) return []
    const cards: LookupCard[] = []
    for (const [family, list] of byFamily) {
      const c = familyCard(family, list, ask.slot, ask.words, ctx)
      if (c) cards.push(c)
    }
    // Cheapest first, by each card's cheapest tier.
    const top = (c: LookupCard) => { const p = c.sections[0].rows!.map(r => r.chaos).filter((x): x is number => x != null); return p.length ? Math.min(...p) : Infinity }
    return cards.sort((a, b) => top(a) - top(b) || a.name.localeCompare(b.name)).slice(0, ask.words.length ? 4 : 12)
  }
}

export function readEssences (stackables: Record<string, { text?: string }>): Essence[] {
  const out: Essence[] = []
  for (const [name, s] of Object.entries(stackables)) {
    if (!s.text || !/\bEssence\b/.test(name)) continue
    const e = parseEssence(name, s.text)
    if (e) out.push(e)
  }
  return out
}

const essences = shallowRef<Essence[] | null>(null)
let askedAt = 0
onSharedDataChange(() => { essences.value = null; askedAt = 0 })
function load () {
  if (essences.value || Date.now() - askedAt < 60_000) return
  const mine = askedAt = Date.now()
  loadPoe2ItemText()
    .then(text => {
      if (askedAt !== mine) return
      // None read: the minute's wait still holds, so it isn't parsed per key.
      const list = readEssences(text.file.stackables)
      if (list.length) essences.value = list
    })
    .catch(e => { console.warn('[search] PoE 2 essences', e) })
}

let cached: { list: Essence[], lookup: Lookup } | null = null
export const provider: Poe2SearchProvider = {
  id: 'essences',
  order: 42,
  lookup: () => {
    const list = essences.value
    if (!list) {
      load()
      return () => { load(); return [] }
    }
    if (cached?.list !== list) cached = { list, lookup: essenceLookup(list) }
    return cached.lookup
  }
}
