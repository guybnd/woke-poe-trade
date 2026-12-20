// Vaal Orb outcomes in PoE 2's Ctrl+Space, as PoE 1's "vaal <gem>"
// (lookups/vaal-gem.ts): "vaal boots" (or "corrupt ring") lists every
// enchantment a Vaal Orb can add to that slot; an enchantment's words
// ("max res", "movement speed") with "vaal" or "corrupt" give the slots that
// roll it. From data/poe2/corruption.json (the game's corrupted mods, built by
// scripts/build-poe2-corruption.mjs). A provider of registry.ts.
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { shallowRef } from 'vue'
import type { Lookup, LookupCard, LookupContext, LookupSection } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

// `on`: item class -> null when every base of it can roll the enchantment,
// else the base tags that can ("dex_armour": its Evasion bases).
export interface Enchant { text: string, on: Record<string, string | null> }
export interface CorruptionFile { source: string, built: string, enchants: Enchant[] }

// The slots you can ask for: their name, the words for them, and the game's
// item classes they cover.
export interface Slot { id: string, label: string, words: string[], classes: string[] }
export const SLOTS: Slot[] = [
  { id: 'helmet', label: 'Helmet', words: ['helmet', 'helm'], classes: ['Helmet'] },
  { id: 'body_armour', label: 'Body Armour', words: ['body armour', 'body', 'chest'], classes: ['Body Armour'] },
  { id: 'gloves', label: 'Gloves', words: ['gloves', 'glove'], classes: ['Gloves'] },
  { id: 'boots', label: 'Boots', words: ['boots', 'boot'], classes: ['Boots'] },
  { id: 'shield', label: 'Shield', words: ['shield', 'tower shield', 'crest shield', 'targe'], classes: ['Shield'] },
  { id: 'buckler', label: 'Buckler', words: ['buckler'], classes: ['Buckler'] },
  { id: 'focus', label: 'Focus', words: ['focus'], classes: ['Focus'] },
  { id: 'amulet', label: 'Amulet', words: ['amulet', 'ammy', 'amu'], classes: ['Amulet'] },
  { id: 'ring', label: 'Ring', words: ['ring', 'rings'], classes: ['Ring'] },
  { id: 'belt', label: 'Belt', words: ['belt'], classes: ['Belt'] },
  { id: 'quiver', label: 'Quiver', words: ['quiver'], classes: ['Quiver'] },
  { id: 'wand', label: 'Wand', words: ['wand'], classes: ['Wand'] },
  { id: 'sceptre', label: 'Sceptre', words: ['sceptre'], classes: ['Sceptre'] },
  { id: 'staff', label: 'Staff', words: ['staff'], classes: ['Staff'] },
  { id: 'warstaff', label: 'Quarterstaff', words: ['quarterstaff', 'warstaff', 'qstaff'], classes: ['Warstaff'] },
  { id: 'bow', label: 'Bow', words: ['bow'], classes: ['Bow'] },
  { id: 'crossbow', label: 'Crossbow', words: ['crossbow', 'xbow'], classes: ['Crossbow'] },
  { id: 'mace', label: 'Mace', words: ['mace'], classes: ['One Hand Mace', 'Two Hand Mace'] },
  { id: 'sword', label: 'Sword', words: ['sword'], classes: ['One Hand Sword', 'Two Hand Sword'] },
  { id: 'axe', label: 'Axe', words: ['axe'], classes: ['One Hand Axe', 'Two Hand Axe'] },
  { id: 'flail', label: 'Flail', words: ['flail'], classes: ['Flail'] },
  { id: 'dagger', label: 'Dagger', words: ['dagger'], classes: ['Dagger'] },
  { id: 'spear', label: 'Spear', words: ['spear'], classes: ['Spear'] },
  { id: 'claw', label: 'Claw', words: ['claw'], classes: ['Claw'] },
  { id: 'talisman', label: 'Talisman', words: ['talisman'], classes: ['Talisman'] },
  { id: 'trap', label: 'Trap', words: ['trap'], classes: ['TrapTool'] },
  { id: 'jewel', label: 'Jewel', words: ['jewel', 'jewels'], classes: ['Jewel'] }
]

// The bases a tag picks out within a class.
const TAG_NOTE: Record<string, string> = {
  str_armour: 'Armour bases',
  dex_armour: 'Evasion bases',
  int_armour: 'Energy Shield bases',
  str_dex_armour: 'Armour and Evasion bases',
  str_int_armour: 'Armour and Energy Shield bases',
  dex_int_armour: 'Evasion and Energy Shield bases'
}
export const onlyNote = (only: string) => only.split(',').map(t => TAG_NOTE[t] ?? t.replace(/_/g, ' ')).join(' or ')

const TRIGGER = /^(vaal|vaals|corrupt|corrupted|corruption|corruptions)$/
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
  const own = list.filter(e => slot.classes.some(c => c in e.on) && has(e, words))
  // Every base of the slot rolls it; then those only some bases (or one of a
  // two-class slot's classes) roll.
  const whole = (e: Enchant) => slot.classes.every(c => c in e.on && e.on[c] === null)
  const mine = own.filter(whole)
  const wider = own.filter(e => !whole(e))
  const note = (e: Enchant) => slot.classes.filter(c => c in e.on).map(c => {
    const only = e.on[c]
    const name = slot.classes.length > 1 ? c : ''
    return only ? [name, onlyNote(only)].filter(Boolean).join(': ') : name
  }).join(', ')
  const sections: LookupSection[] = []
  if (mine.length) sections.push({ rows: mine.map(e => ({ label: e.text })) })
  if (wider.length) sections.push({ label: 'On some bases', rows: wider.map(e => ({ label: e.text, note: note(e) })) })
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

// The slots an enchantment rolls on, by their names here.
const slotsOf = (e: Enchant) => SLOTS.filter(s => s.classes.some(c => c in e.on)).map(s => s.label).join(', ')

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
      { rows: hits.map(e => ({ label: e.text, note: slotsOf(e) })) },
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
      { label: 'Enchantments by slot', rows: SLOTS.map(s => ({ label: s.label, value: String(list.filter(e => s.classes.some(c => c in e.on)).length), action: { label: 'Show', search: `vaal ${s.words[0]}` } })) },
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
onSharedDataChange(() => { file.value = null; askedAt = 0 })
function load () {
  if (file.value || Date.now() - askedAt < 60_000) return
  const mine = askedAt = Date.now()
  fetch(dataFileUrl('poe2/corruption.json'))
    .then(r => { if (!r.ok) throw new Error(`corruption.json: HTTP ${r.status}`); return r.json() as Promise<CorruptionFile> })
    .then(f => { if (askedAt === mine) file.value = f })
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
