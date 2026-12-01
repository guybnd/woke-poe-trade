// Vaal Orb outcomes in PoE 2's Ctrl+Space, as PoE 1's "vaal <gem>"
// (lookups/vaal-gem.ts): "vaal boots" (or "corrupt ring") lists every
// enchantment a Vaal Orb can add to that slot; an enchantment's words
// ("max res", "movement speed") with "vaal" or "corrupt" give the slots that
// roll it. From data/poe2/corruption.json (the game's corrupted mods, built by
// scripts/build-poe2-corruption.mjs). A provider of registry.ts.
import { shallowRef } from 'vue'
import type { Lookup, LookupCard, LookupContext, LookupSection } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

export interface Enchant { text: string, tags: string[] }
export interface CorruptionFile { source: string, built: string, enchants: Enchant[] }

// The slots you can ask for: their name, the words for them, and the item
// tags whose enchantments they can roll.
export interface Slot { id: string, label: string, words: string[], tags: string[] }
const ARMOUR = ['armour', 'str_armour', 'dex_armour', 'int_armour', 'str_dex_armour', 'str_int_armour', 'dex_int_armour']
const ONE = ['weapon', 'one_hand_weapon']
const TWO = ['weapon', 'two_hand_weapon']
export const SLOTS: Slot[] = [
  { id: 'helmet', label: 'Helmet', words: ['helmet', 'helm'], tags: ['helmet', ...ARMOUR] },
  { id: 'body_armour', label: 'Body Armour', words: ['body armour', 'body', 'chest'], tags: ['body_armour', ...ARMOUR] },
  { id: 'gloves', label: 'Gloves', words: ['gloves', 'glove'], tags: ['gloves', ...ARMOUR] },
  { id: 'boots', label: 'Boots', words: ['boots', 'boot'], tags: ['boots', ...ARMOUR] },
  { id: 'shield', label: 'Shield', words: ['shield'], tags: ['shield', ...ARMOUR] },
  { id: 'focus', label: 'Focus', words: ['focus'], tags: ['focus'] },
  { id: 'amulet', label: 'Amulet', words: ['amulet', 'ammy', 'amu'], tags: ['amulet'] },
  { id: 'ring', label: 'Ring', words: ['ring', 'rings'], tags: ['ring'] },
  { id: 'belt', label: 'Belt', words: ['belt'], tags: ['belt'] },
  { id: 'quiver', label: 'Quiver', words: ['quiver'], tags: ['quiver'] },
  { id: 'wand', label: 'Wand', words: ['wand'], tags: ['wand', ...ONE] },
  { id: 'sceptre', label: 'Sceptre', words: ['sceptre'], tags: ['sceptre', ...ONE] },
  { id: 'staff', label: 'Staff', words: ['staff'], tags: ['staff', ...TWO] },
  { id: 'warstaff', label: 'Quarterstaff', words: ['quarterstaff', 'warstaff', 'qstaff'], tags: ['warstaff', ...TWO] },
  { id: 'bow', label: 'Bow', words: ['bow'], tags: ['bow', ...TWO] },
  { id: 'crossbow', label: 'Crossbow', words: ['crossbow', 'xbow'], tags: ['crossbow', ...TWO] },
  { id: 'mace', label: 'Mace', words: ['mace'], tags: ['mace', 'weapon', 'one_hand_weapon', 'two_hand_weapon'] },
  { id: 'sword', label: 'Sword', words: ['sword'], tags: ['sword', 'weapon', 'one_hand_weapon', 'two_hand_weapon'] },
  { id: 'axe', label: 'Axe', words: ['axe'], tags: ['axe', 'weapon', 'one_hand_weapon', 'two_hand_weapon'] },
  { id: 'flail', label: 'Flail', words: ['flail'], tags: ['flail', ...ONE] },
  { id: 'dagger', label: 'Dagger', words: ['dagger'], tags: ['dagger', ...ONE] },
  { id: 'spear', label: 'Spear', words: ['spear'], tags: ['spear', ...ONE] }
]

// What a tag means on a card, when it isn't the slot itself.
const TAG_NOTE: Record<string, string> = {
  armour: 'any armour piece',
  str_armour: 'Armour bases',
  dex_armour: 'Evasion bases',
  int_armour: 'Energy Shield bases',
  str_dex_armour: 'Armour and Evasion bases',
  str_int_armour: 'Armour and Energy Shield bases',
  dex_int_armour: 'Evasion and Energy Shield bases',
  weapon: 'any weapon',
  one_hand_weapon: 'one handed weapons',
  two_hand_weapon: 'two handed weapons'
}
const TAG_LABEL: Record<string, string> = Object.fromEntries(SLOTS.map(s => [s.id, s.label]))
export const tagLabel = (tag: string) => TAG_LABEL[tag] ?? TAG_NOTE[tag] ?? tag.replace(/_/g, ' ')

const TRIGGER = /^(vaal|vaals|corrupt|corrupted|corruption|corruptions|implicit|enchant|enchants)$/
// Short words players use for an enchantment.
const MOD_WORDS: Record<string, string> = {
  res: 'resist',
  resist: 'resist',
  resists: 'resist',
  max: 'maximum',
  ms: 'movement speed',
  as: 'attack speed',
  cs: 'cast speed',
  crit: 'critical',
  phys: 'physical',
  ele: 'elemental',
  str: 'strength',
  dex: 'dexterity',
  int: 'intelligence',
  es: 'energy shield',
  hp: 'life',
  orb: '',
  on: '',
  the: '',
  a: '',
  for: '',
  to: ''
}

export interface CorruptAsk { slot: Slot | null, words: string[] }
export function readAsk (query: string): CorruptAsk | null {
  const raw = query.toLowerCase().replace(/[^a-z0-9% ]+/g, ' ').split(/\s+/).filter(Boolean)
  if (!raw.some(w => TRIGGER.test(w))) return null
  const rest = raw.filter(w => !TRIGGER.test(w))
  let slot: Slot | null = null
  const words: string[] = []
  for (let i = 0; i < rest.length; i++) {
    const two = i + 1 < rest.length ? `${rest[i]} ${rest[i + 1]}` : ''
    const s2: Slot | undefined = !slot && two ? SLOTS.find(s => s.words.includes(two)) : undefined
    if (s2) { slot = s2; i++; continue }
    const s: Slot | undefined = !slot ? SLOTS.find(x => x.words.includes(rest[i])) : undefined
    if (s) { slot = s; continue }
    const w = MOD_WORDS[rest[i]] ?? rest[i]
    if (w) words.push(w)
  }
  return { slot, words }
}

const has = (e: Enchant, words: readonly string[]) => { const t = e.text.toLowerCase(); return words.every(w => t.includes(w)) }

export const CORRUPT_GROUP = 'Vaal Orb outcomes'
const ICON = 'fas fa-skull'
const NOTE = 'A Vaal Orb can add one of these as an enchantment; it can also do something else or nothing. Omen of Corruption makes sure it changes the item.'

function slotCard (slot: Slot, list: readonly Enchant[], words: readonly string[], ctx: LookupContext): LookupCard {
  const own = list.filter(e => e.tags.some(t => slot.tags.includes(t)) && has(e, words))
  // The slot's own first, then those from a wider tag ("any armour piece").
  const mine = own.filter(e => e.tags.includes(slot.id))
  const wider = own.filter(e => !e.tags.includes(slot.id))
  const sections: LookupSection[] = []
  if (mine.length) sections.push({ rows: mine.map(e => ({ label: e.text })) })
  if (wider.length) sections.push({ label: 'By base', rows: wider.map(e => ({ label: e.text, note: e.tags.filter(t => slot.tags.includes(t)).map(tagLabel).join(', ') })) })
  sections.push({ text: [NOTE] })
  sections.push({ rows: [{ label: 'Vaal Orb', item: { name: 'Vaal Orb' }, chaos: ctx.price('Vaal Orb'), bulk: true }, { label: 'Omen of Corruption', item: { name: 'Omen of Corruption' }, chaos: ctx.price('Omen of Corruption'), bulk: true }] })
  return {
    id: `poe2:corrupt:${slot.id}:${words.join(' ')}`,
    group: CORRUPT_GROUP,
    name: `Vaal Orb on ${slot.label}`,
    sub: `${own.length} ${own.length === 1 ? 'enchantment' : 'enchantments'}${mine[0] ? ` · ${mine[0].text}` : ''}`,
    icon: ICON,
    tip: { name: 'Vaal Orb' },
    sections,
    actions: [{ label: 'poe2db', url: 'https://poe2db.tw/us/Corrupted' }]
  }
}

function wordsCard (words: readonly string[], list: readonly Enchant[], ctx: LookupContext): LookupCard | null {
  const hits = list.filter(e => has(e, words))
  if (!hits.length) return null
  return {
    id: `poe2:corrupt:words:${words.join(' ')}`,
    group: CORRUPT_GROUP,
    name: `Vaal Orb enchantments: ${words.join(' ')}`,
    sub: `${hits.length} ${hits.length === 1 ? 'enchantment' : 'enchantments'} · ${hits[0].text}`,
    icon: ICON,
    tip: { name: 'Vaal Orb' },
    sections: [
      { rows: hits.map(e => ({ label: e.text, note: e.tags.map(tagLabel).join(', ') })) },
      { text: [NOTE] },
      { rows: [{ label: 'Vaal Orb', item: { name: 'Vaal Orb' }, chaos: ctx.price('Vaal Orb'), bulk: true }] }
    ],
    actions: [{ label: 'poe2db', url: 'https://poe2db.tw/us/Corrupted' }]
  }
}

function overview (list: readonly Enchant[], ctx: LookupContext): LookupCard {
  return {
    id: 'poe2:corrupt:all',
    group: CORRUPT_GROUP,
    name: 'Vaal Orb outcomes',
    sub: `${list.length} enchantments by slot`,
    icon: ICON,
    tip: { name: 'Vaal Orb' },
    sections: [
      { text: ['Type a slot ("vaal boots", "corrupt ring") for its enchantments, or a mod ("vaal max res") for the slots that roll it.'] },
      { label: 'Enchantments by slot', rows: SLOTS.map(s => ({ label: s.label, value: String(list.filter(e => e.tags.some(t => s.tags.includes(t))).length), action: { label: 'Show', search: `vaal ${s.words[0]}` } })) },
      { text: [NOTE] },
      { rows: [{ label: 'Vaal Orb', item: { name: 'Vaal Orb' }, chaos: ctx.price('Vaal Orb'), bulk: true }] }
    ],
    actions: [{ label: 'poe2db', url: 'https://poe2db.tw/us/Corrupted' }]
  }
}

export function corruptionLookup (list: readonly Enchant[]): Lookup {
  return (query, ctx) => {
    const ask = readAsk(query)
    if (!ask) return []
    if (ask.slot) return [slotCard(ask.slot, list, ask.words, ctx)]
    if (ask.words.length && ask.words.join('').length >= 3) {
      const c = wordsCard(ask.words, list, ctx)
      return c ? [c] : []
    }
    // "vaal" or "corrupt" alone: the guide. A Vaal Orb's own item card shows
    // beside it.
    return [overview(list, ctx)]
  }
}

const file = shallowRef<CorruptionFile | null>(null)
let askedAt = 0
function load () {
  if (file.value || Date.now() - askedAt < 60_000) return
  askedAt = Date.now()
  fetch(`${import.meta.env.BASE_URL}data/poe2/corruption.json`)
    .then(r => { if (!r.ok) throw new Error(`corruption.json: HTTP ${r.status}`); return r.json() as Promise<CorruptionFile> })
    .then(f => { file.value = f })
    .catch(e => { console.warn('[search] PoE 2 Vaal Orb outcomes', e) })
}

let cached: { f: CorruptionFile, lookup: Lookup } | null = null
export const provider: Poe2SearchProvider = {
  id: 'corruption',
  order: 44,
  lookup: () => {
    const f = file.value
    if (!f) return (query) => { if (readAsk(query)) load(); return [] }
    if (cached?.f !== f) cached = { f, lookup: corruptionLookup(f.enchants) }
    return cached.lookup
  }
}
