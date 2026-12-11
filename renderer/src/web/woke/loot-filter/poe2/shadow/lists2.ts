// What our own PoE 2 filter knows about items, read from the app's PoE 2 item
// data (never from NeverSink's file): each list the filter writes rules for,
// with the game's item class. Pure, so the tests and the sweep read the same
// lists the app does.

export interface Poe2DataItem {
  name: string
  namespace: string
  // The game's base tags: they tell a shield's 1.0 class.
  tags?: string[]
  craftable?: { category?: string }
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

// The data's craft category as the game's item class, for gear.
const GEAR_CLASS: Record<string, string> = {
  'Body Armour': 'Body Armours',
  'Boots': 'Boots',
  'Gloves': 'Gloves',
  'Helmet': 'Helmets',
  'Buckler': 'Bucklers',
  'Focus': 'Foci',
  'Quiver': 'Quivers',
  'Ring': 'Rings',
  'Amulet': 'Amulets',
  'Belt': 'Belts',
  'Bow': 'Bows',
  'Crossbow': 'Crossbows',
  'Wand': 'Wands',
  'Staff': 'Staves',
  'Warstaff': 'Quarterstaves',
  'Sceptre': 'Sceptres',
  'Spear': 'Spears',
  'Talisman': 'Talismans',
  'One Hand Mace': 'One Hand Maces',
  'Two Hand Mace': 'Two Hand Maces',
  // The game's copy says "Item Class: Flails" (RareFlail.txt).
  'Flail': 'Flails',
  // Drop from 1.0 (new 1.0 bases in the game files: Ancestral Sword, Arcane Dirk...).
  'Dagger': 'Daggers',
  'One Hand Sword': 'One Hand Swords',
  'Two Hand Sword': 'Two Hand Swords',
  'One Hand Axe': 'One Hand Axes',
  'Two Hand Axe': 'Two Hand Axes',
  'TrapTool': 'Traps',
  'Charm': 'Charms'
}

// 1.0 split Shields into three classes (filter-names.json has no "Shields"):
// the base's attribute tag says which. The data files every shield under one
// "Shield" category.
const SHIELD_CLASS: Record<string, string> = {
  str_shield: 'Tower Shields',
  str_dex_shield: 'Targes',
  str_int_shield: 'Crest Shields'
}

export const JEWELLERY = ['Amulets', 'Rings', 'Belts']

export function gearClassOf (category: string | undefined, name: string, tags: readonly string[] = []): string | null {
  if (!category) return null
  if (category === 'Shield') {
    for (const t of tags) if (SHIELD_CLASS[t]) return SHIELD_CLASS[t]
    return null
  }
  if (category === 'Flask') return /Mana Flask$/.test(name) ? 'Mana Flasks' : /Life Flask$/.test(name) ? 'Life Flasks' : null
  return GEAR_CLASS[category] ?? null
}

// Lineage supports go by a person's name: "Ailith's Chimes", "Brutus' Brain".
const LINEAGE = /^[A-Z][\w-]*'s? /
const SPLINTER = /Splinter$/
const ESSENCE = /Essence of /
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
