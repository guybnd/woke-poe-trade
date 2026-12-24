// What the loot filter knows about PoE 2 items, read from the app's PoE 2 item
// data: every item by kind, with the game's item class, and a sample drop of
// each. The safety net (poe2/safety2.ts) and Ctrl+Space (poe2/search.ts) judge
// the samples. Loaded on demand, so PoE 1 never loads it.
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { ITEMS_ITERATOR } from '@/assets/data'
import { gearClassOf } from './gear-classes2'
import type { ItemFacts } from './item-facts'

export interface Poe2DataItem {
  name: string
  namespace: string
  // The game's base tags: they tell a shield's 1.0 class.
  tags?: string[]
  craftable?: { category?: string }
  // The trade site's art URL: its path names the art file (lineage supports' sit in Lineage/).
  icon?: string
  unique?: { base: string }
  map?: { tier: number }
}

export interface Lists2 {
  // "Stackable Currency" that isn't in one of the groups below.
  currency: string[]
  essences: string[]
  catalysts: string[]
  emotions: string[]
  splinters: string[]
  omens: string[]
  // Runes, soul cores, talismans: the game's "Augment" class.
  augments: string[]
  fragments: string[]
  vaultKeys: string[]
  // Breach's wombgifts: their own class, "Wombgifts" (NeverSink 2 1.0 tiers them).
  wombgifts: string[]
  lineage: string[]
  uncut: string[]
  relics: string[]
  jewels: string[]
  // Unique base → the uniques on it.
  uniquesOn: Map<string, string[]>
  // Gear class → its bases (rares, magic and normal rules, and the sweep).
  gear: Map<string, string[]>
  waystoneTiers: number[]
}

// Lineage supports go by a person's name: "Ailith's Chimes", "Brutus' Brain".
const LINEAGE = /^[A-Z][\w-]*'s? /
const SPLINTER = /Splinter$/
const ESSENCE = /Essence of |^Bloodbound Essence$/
const CATALYST = /Catalyst$/
const EMOTION = /^Distilled /

export function readLists2 (items: Iterable<Poe2DataItem>): Lists2 {
  const out: Lists2 = {
    currency: [],
    essences: [],
    catalysts: [],
    emotions: [],
    splinters: [],
    omens: [],
    augments: [],
    fragments: [],
    vaultKeys: [],
    wombgifts: [],
    lineage: [],
    uncut: [],
    relics: [],
    jewels: [],
    uniquesOn: new Map(),
    gear: new Map(),
    waystoneTiers: []
  }
  const add = (list: string[], name: string) => { if (!list.includes(name)) list.push(name) }
  for (const it of items) {
    if (!it.name) continue
    const cat = it.craftable?.category
    if (it.namespace === 'UNIQUE') {
      const base = it.unique?.base
      if (!base) continue
      const on = out.uniquesOn.get(base) ?? []
      if (!on.includes(it.name)) on.push(it.name)
      out.uniquesOn.set(base, on)
      continue
    }
    if (it.namespace === 'GEM') {
      if (cat === 'Support Skill Gem' && LINEAGE.test(it.name)) add(out.lineage, it.name)
      continue
    }
    if (it.namespace !== 'ITEM') continue
    switch (cat) {
      case 'Currency':
        if (SPLINTER.test(it.name)) add(out.splinters, it.name)
        else if (ESSENCE.test(it.name)) add(out.essences, it.name)
        else if (CATALYST.test(it.name)) add(out.catalysts, it.name)
        else if (EMOTION.test(it.name)) add(out.emotions, it.name)
        else add(out.currency, it.name)
        continue
      case 'Omen': add(out.omens, it.name); continue
      case 'SoulCore': add(out.augments, it.name); continue
      case 'MapFragment': case 'PinnacleKey': case 'Breachstone': case 'MiscMapItem': case 'TowerAugment':
        add(out.fragments, it.name); continue
      case 'VaultKey': case 'ExpeditionLogbook': add(out.vaultKeys, it.name); continue
      case 'BrequelFruit': add(out.wombgifts, it.name); continue
      case 'UncutSkillGem': {
        // "Uncut Skill Gem (Level 1)" rows are trade's: the game calls them all "Uncut Skill Gem".
        const base = it.name.replace(/ \(Level \d+\)$/, '')
        if (!out.uncut.includes(base)) out.uncut.push(base)
        continue
      }
      case 'Relic': add(out.relics, it.name); continue
      case 'Jewel': add(out.jewels, it.name); continue
      case 'Map':
        if (it.map?.tier && !out.waystoneTiers.includes(it.map.tier)) out.waystoneTiers.push(it.map.tier)
        continue
    }
    const cls = gearClassOf(cat, it.name, it.tags)
    if (!cls) continue
    const list = out.gear.get(cls) ?? []
    if (!list.includes(it.name)) list.push(it.name)
    out.gear.set(cls, list)
  }
  out.waystoneTiers.sort((a, b) => a - b)
  for (const k of ['currency', 'essences', 'catalysts', 'emotions', 'splinters', 'omens', 'augments', 'fragments', 'vaultKeys', 'wombgifts', 'lineage', 'uncut', 'relics', 'jewels'] as const) out[k].sort()
  return out
}

let read: Lists2 | null = null
onSharedDataChange(() => { read = null })
// The PoE 2 item data's lists, read once.
export function readLists (): Lists2 | null {
  if (!read) {
    const got = readLists2(ITEMS_ITERATOR('"namespace":"') as Iterable<Poe2DataItem>)
    // The data isn't in yet: try again next time.
    if (got.currency.length) read = got
  }
  return read
}

export interface Sample2 {
  // item|<name>, or unique|<base>.
  key: string
  label: string
  // Name poe.ninja prices it by, when it has one.
  priceName?: string
  facts: ItemFacts
}

// The facts a copy always has, for made-up items. A socket
// count (rune sockets) is what tells the matcher it's a PoE 2 item.
export const facts2 = (f: Omit<ItemFacts, 'influences' | 'explicitModNames'>): ItemFacts => ({ influences: [], explicitModNames: [], socketCount: 0, ...f })

const stack = (name: string, itemClass: string | undefined): Sample2 => ({
  key: `item|${name}`,
  label: name,
  priceName: name,
  facts: facts2({ name, baseType: name, itemClass, rarity: 'Normal', stackSize: 1, identified: true, corrupted: false })
})

// One of every item with a name of its own (no gear, uncut gems or gold):
// uniques by base, which is all a filter sees. Once per item list.
const samples = new WeakMap<Lists2, Sample2[]>()
export function itemSamples (lists: Lists2): Sample2[] {
  const had = samples.get(lists)
  if (had) return had
  const out: Sample2[] = []
  for (const n of lists.currency) out.push(stack(n, 'Stackable Currency'))
  for (const n of lists.essences) out.push(stack(n, 'Stackable Currency'))
  for (const n of lists.catalysts) out.push(stack(n, 'Stackable Currency'))
  for (const n of lists.emotions) out.push(stack(n, 'Stackable Currency'))
  for (const n of lists.splinters) out.push(stack(n, 'Stackable Currency'))
  for (const n of lists.omens) out.push(stack(n, 'Omen'))
  for (const n of lists.augments) out.push(stack(n, 'Augment'))
  for (const n of lists.fragments) out.push(stack(n, undefined))
  for (const n of lists.vaultKeys) out.push(stack(n, 'Vault Keys'))
  for (const n of lists.wombgifts) out.push(stack(n, 'Wombgifts'))
  for (const n of lists.lineage) {
    out.push({ key: `item|${n}`, label: n, priceName: n, facts: facts2({ name: n, baseType: n, itemClass: 'Support Gems', rarity: 'Normal', gemLevel: 1, identified: true, corrupted: false }) })
  }
  for (const n of lists.relics) out.push({ ...stack(n, 'Relics'), facts: facts2({ name: n, baseType: n, itemClass: 'Relics', rarity: 'Magic', identified: true, corrupted: false }) })
  for (const base of [...lists.uniquesOn.keys()].sort()) {
    out.push({
      key: `unique|${base}`,
      label: base,
      facts: facts2({ name: base, baseType: base, rarity: 'Unique', identified: false, corrupted: false, itemLevel: 82 })
    })
  }
  for (const t of lists.waystoneTiers) {
    const n = `Waystone (Tier ${t})`
    out.push({ key: `item|${n}`, label: n, priceName: n, facts: facts2({ name: n, baseType: n, itemClass: 'Waystones', rarity: 'Normal', waystoneTier: t, itemLevel: 65 + t, identified: true, corrupted: false }) })
  }
  samples.set(lists, out)
  return out
}
