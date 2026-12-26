// League mechanic definitions: which poe.ninja items to price for each
// mechanic, a few rules of thumb, and the zones that switch to it.
// Kept data-only so the widget layout can change without touching it.

import { shallowRef } from 'vue'
import type { PriceItem } from '../market/types'
import { isMapDropRow } from '../shared/price-row'
import { TROPHY_SLOTS, slotMatcher } from './covens'
import { BEAST_FAMILIES, beastKind } from './beast-kinds'
import { TATTOO_TRIBES, tattooTribe, tribeIconItem } from '../scarab-flip/tattoos'
import { gameIcon } from '../ui/game-icons'

export interface PriceGroup {
  label: string
  // poe.ninja overview type ('Fossil', 'Currency', …); omit to search all types.
  types?: string[]
  match?: RegExp
  // Show the price for this many units (lifeforce is traded per 100).
  unit?: number
  // The name as the row shows it, when the full one is long ("Kitava Rebel").
  rowName?: (item: PriceItem) => string
  // Short tag shown next to an item, e.g. the Expedition vendor.
  tag?: (item: PriceItem) => string | undefined
  // Rows split into kinds (beast families): each name gets its kind's icon,
  // and the full panel shows the kinds as chips that filter the list.
  kinds?: GroupKind[]
  kindOf?: (item: PriceItem) => string | undefined
  // Rows keep their own item art instead of their kind's icon (Tattoos).
  itemIcons?: boolean
  // Prices here can't rank the items against each other, so no "best" call.
  unranked?: boolean
  // A name with many priced variants (a Viscera's effects) shows its cheapest.
  cheapest?: boolean
  limit?: number
}

export interface GroupKind {
  id: string
  label: string
  icon: string
}

export interface Mechanic {
  id: string
  label: string
  // 3-letter label for compact layouts.
  short: string
  icon: string
  // An item whose game art stands for the mechanic on the rail and the dock
  // icon, ahead of ui/game-icons.ts MECHANIC_ICONS (PoE 2's own items: PoE 1's
  // stand-ins, Ritual Splinter and the rest, aren't in its data).
  art?: string
  groups: PriceGroup[]
  // Scarab family words (matched against Scarab names).
  scarabs?: RegExp
  /** Empty for a mechanic with nothing worth saying: the heading goes too. */
  tips: string[]
  // Client.txt area id or zone name that switches the widget to this mechanic.
  zone?: RegExp
  // Never the tab a fresh window opens on (PoE 2's league card, first in the
  // list only so its zones win).
  notDefault?: true
  // The dock card shows every group's top rows, not only the first group's
  // (PoE 2's Abyss: omens, bones, gazes and the key all drop there).
  glanceAll?: true
}

const EXPEDITION_VENDORS: Record<string, string> = {
  'Exotic Coinage': 'Tujen',
  'Scrap Metal': 'Rog',
  'Astragali': 'Gwennen',
  'Burial Medallion': 'Dannig'
}

// Per unit, and the four don't drop in the same amounts, so the priciest isn't
// necessarily the one worth most per run.
const EXPEDITION_GROUP: PriceGroup = {
  label: 'Refresh currency, each',
  types: ['Artifact'],
  tag: i => EXPEDITION_VENDORS[i.name],
  unranked: true
}

const LIFEFORCE_COLOUR: Record<string, string> = {
  'Vivid Crystallised Lifeforce': 'yellow',
  'Primal Crystallised Lifeforce': 'blue',
  'Wild Crystallised Lifeforce': 'purple'
}

export const MECHANICS: Mechanic[] = [
  {
    id: 'delve',
    label: 'Delve',
    short: 'DLV',
    icon: 'fas fa-gem',
    groups: [
      { label: 'Fossils', types: ['Fossil'], limit: 12 },
      { label: 'Resonators', types: ['Resonator'], limit: 4 }
    ],
    scarabs: /Sulphite/,
    tips: [
      'Fossil nodes show their icon on the mine map. Only detour for the ones near the top of this list.'
    ],
    zone: /^Delve|Azurite Mine/i
  },
  {
    id: 'expedition',
    label: 'Expedition',
    short: 'EXP',
    icon: 'fas fa-bomb',
    groups: [EXPEDITION_GROUP],
    scarabs: /Expedition/,
    tips: [
      "The priciest currency isn't always the best faction to run: some drop in bigger stacks.",
      "Blow up remnants that add vendor currency first. Skip any your build can't handle."
    ],
    zone: /^Expedition/i
  },
  {
    id: 'harvest',
    label: 'Harvest',
    short: 'HRV',
    icon: 'fas fa-seedling',
    groups: [
      {
        label: 'Lifeforce colours',
        types: ['Currency'],
        match: /^(Vivid|Primal|Wild) Crystallised Lifeforce$/,
        unit: 100,
        // The three differ in their first word, which a dock card has room for.
        rowName: i => i.name.replace(' Crystallised', ''),
        tag: i => LIFEFORCE_COLOUR[i.name]
      },
      { label: 'Sacred lifeforce', types: ['Currency'], match: /^Sacred Crystallised Lifeforce$/ }
    ],
    scarabs: /Harvest/,
    tips: [],
    zone: /Sacred Grove|^Harvest/i
  },
  {
    id: 'blight',
    label: 'Blight',
    short: 'BLT',
    icon: 'fas fa-biohazard',
    groups: [
      { label: 'Oils', types: ['Oil'], limit: 14 },
      { label: 'Blighted maps', types: ['BlightedMap', 'BlightRavagedMap'], limit: 5 }
    ],
    scarabs: /Blight/,
    tips: [
      'Cassia turns 3 oils into 1 of the next tier. Compare prices before you upgrade.',
      'Blight-ravaged maps drop Tainted Oil, but have more lanes to cover.'
    ],
    zone: /Blight/i
  },
  {
    id: 'essence',
    label: 'Essence',
    short: 'ESS',
    icon: 'fas fa-flask',
    groups: [
      { label: 'Essences', types: ['Essence'], limit: 12 }
    ],
    scarabs: /Essence/,
    tips: [
      'A Vaal Orb can turn some essences into Horror, Hysteria, Insanity or Delirium. Remember MEDS (Misery, Envy, Dread, Scorn) and Vaal those when you can.',
      '3 of an essence make 1 of the next tier at the vendor.'
    ]
  },
  {
    id: 'breach',
    label: 'Breach',
    short: 'BRC',
    icon: 'fas fa-hand-paper',
    // Breach splinters, Breachstones and Blessings are no longer in the game;
    // breaches drop Breach Rings (rare, corrupted), which poe.ninja doesn't price.
    groups: [],
    scarabs: /Breach/,
    tips: [],
    zone: /Breach/i
  },
  {
    id: 'legion',
    label: 'Legion',
    short: 'LGN',
    icon: 'fas fa-shield-alt',
    groups: [
      { label: 'Splinters and emblems', types: ['Fragment'], match: /^Timeless .*(Splinter|Emblem)$/ }
    ],
    scarabs: /Legion/,
    tips: [],
    zone: /Legion/i
  },
  {
    id: 'delirium',
    label: 'Delirium',
    short: 'DLR',
    icon: 'fas fa-cloud',
    groups: [
      { label: 'Delirium orbs', types: ['DeliriumOrb'], limit: 12 },
      { label: 'Simulacrum', types: ['Fragment'], match: /Simulacrum/ }
    ],
    scarabs: /Delirium/,
    tips: [],
    zone: /Affliction|Simulacrum/i
  },
  {
    id: 'ritual',
    label: 'Ritual',
    short: 'RTL',
    icon: 'fas fa-skull',
    groups: [
      { label: 'Omens', types: ['Omen'], limit: 12 },
      { label: 'Corpses', types: ['Corpse'], limit: 12 }
    ],
    scarabs: /Ritual/,
    tips: [
      "Keep enough tribute back when you reroll. You don't want to be the one who can't afford to defer a Mageblood.",
      "Deferred items come back in later maps, and can return several times. If you can't afford to defer one again in the same map, don't worry: it only goes for good after you miss it many times."
    ]
  },
  {
    id: 'allflame',
    label: 'Allflame',
    short: 'ALF',
    icon: 'fas fa-fire',
    groups: [
      { label: 'Allflame Embers', types: ['AllflameEmber'], limit: 12 }
    ],
    tips: []
  },
  {
    // 3.30 league: Wickerman Viscera (the game's word for the trophies), priced by slot.
    id: 'covens',
    label: 'Covens',
    short: 'COV',
    icon: 'fas fa-skull',
    groups: TROPHY_SLOTS.map(slot => ({
      label: slot === 'Other' ? 'Other Viscera' : `${slot} Viscera`,
      types: ['Viscera'],
      match: slotMatcher(slot),
      cheapest: true,
      limit: 10
    })),
    tips: []
  },
  {
    id: 'ultimatum',
    label: 'Ultimatum',
    short: 'ULT',
    icon: 'fas fa-dungeon',
    groups: [
      { label: 'Catalysts', types: ['Currency'], match: /Catalyst$/, limit: 10 }
    ],
    scarabs: /Ultimatum/,
    tips: [
      'Fail a round and you lose everything. Stop if the next modifier is bad for your build.'
    ],
    zone: /Ultimatum|Trialmaster/i
  },
  {
    id: 'sanctum',
    label: 'Sanctum',
    short: 'SNC',
    icon: 'fas fa-place-of-worship',
    groups: [
      { label: 'Relics', types: ['UniqueRelic'], limit: 10 }
    ],
    tips: [],
    zone: /^Sanctum|Forbidden Sanctum/i
  },
  {
    id: 'heist',
    label: 'Heist',
    short: 'HST',
    icon: 'fas fa-user-secret',
    groups: [
      { label: 'Replica uniques', types: ['UniqueWeapon', 'UniqueArmour', 'UniqueAccessory', 'UniqueJewel', 'UniqueFlask'], match: /^Replica /, limit: 12 }
    ],
    tips: [],
    zone: /^Heist|Rogue Harbour/i
  },
  {
    id: 'bestiary',
    label: 'Bestiary',
    short: 'BST',
    icon: 'fas fa-paw',
    groups: [
      {
        label: 'Captured beasts',
        types: ['Beast'],
        tag: i => beastKind(i.name)?.group,
        kinds: BEAST_FAMILIES.map(f => ({ id: f.id, label: f.short, icon: f.icon })),
        kindOf: i => beastKind(i.name)?.family,
        limit: 12
      }
    ],
    scarabs: /Bestiary/,
    tips: [
      "Sell the top beasts itemised. They're often worth more than the recipes they make."
    ]
  },
  {
    id: 'settlers',
    label: 'Settlers',
    short: 'STL',
    icon: 'fas fa-ship',
    groups: [
      {
        label: 'Tattoos',
        types: ['Tattoo'],
        // Each tribe's chip wears its Makanga Tattoo, read when drawn: item data loads after this file.
        kinds: TATTOO_TRIBES.map(tribe => ({ id: tribe, label: tribe, get icon () { return gameIcon(tribeIconItem(tribe)) ?? '' } })),
        kindOf: i => tattooTribe(i.name) ?? undefined,
        rowName: i => i.name.replace(/^Tattoo of the /, ''),
        itemIcons: true,
        limit: 12
      },
      { label: 'Runegrafts', types: ['Runegraft'], limit: 8 }
    ],
    tips: [
      'Ship to Karui ports for Tattoos, to Kalguuran ports for Runegrafts.',
      'Vendor 3 Tattoos of one tribe for a random one of that tribe. Flips › Tattoos shows which tribe pays.',
      'Vendor 3 Runegrafts for a random one. Flips › Runegrafts shows which are worth it.'
    ],
    zone: /^Kingsmarch/i
  },
  {
    id: 'incursion',
    label: 'Incursion',
    short: 'INC',
    icon: 'fas fa-archway',
    groups: [
      // Vials no longer drop in 3.30; level 81+ Temples' Atziri drops this.
      { label: 'Temple drops', types: ['Fragment'], match: /^Royal Visage$/ }
    ],
    scarabs: /Incursion/,
    tips: [],
    zone: /Incursion|Temple of Atzoatl/i
  },
  {
    id: 'betrayal',
    label: 'Betrayal',
    short: 'BTR',
    icon: 'fas fa-balance-scale',
    groups: [],
    scarabs: /Betrayal/,
    tips: [
      "Execute raises a member's rank, Interrogate lowers it. Bargain can swap divisions.",
      "A division's captain gives the best version of its reward."
    ],
    zone: /Betrayal|Syndicate|Safehouse|Mastermind/i
  }
]

// The game's mechanics: PoE 1's, or PoE 2's once poe2/mechanics.ts has loaded
// (useGameMechanics in poe2-set.ts). Everything that lists or finds a mechanic reads this.
export const gameMechanics = shallowRef<Mechanic[]>(MECHANICS)

export function mechanicById (id: string): Mechanic | undefined {
  return gameMechanics.value.find(m => m.id === id)
}

// Mechanic for a Client.txt area id or zone name, if any. Never a hideout's:
// PoE 2 has them named after mechanics (HideoutRitualLeague, HideoutBlankAbyss).
export function mechanicForZone (areaIdOrName: string): Mechanic | undefined {
  if (!areaIdOrName || /Hideout/i.test(areaIdOrName)) return undefined
  return gameMechanics.value.find(m => m.zone?.test(areaIdOrName))
}

export interface PricedRow {
  item: PriceItem
  // Price for `unit` items.
  chaos: number
  unit: number
  tag?: string
  kind?: GroupKind
  rowName?: string
}

// leaveOut: drops a name whose chosen row it matches (a thin market, say)
// before the group's limit, so cheaper rows move up to fill it.
export function priceGroup (group: PriceGroup, items: PriceItem[], leaveOut?: (item: PriceItem) => boolean): PricedRow[] {
  const unit = group.unit ?? 1
  // One row per name. Variants: prefer the plain one, and never a 5- or
  // 6-link unique (poe.ninja lists those separately at many times the
  // price of the one that drops) unless that is all there is. An item listed
  // by level is a map drop's.
  const linked = (i: PriceItem) => /\b[56]L\b/.test(i.variant)
  const better = (a: PriceItem, b: PriceItem) =>
    isMapDropRow(a) !== isMapDropRow(b) ? isMapDropRow(a) : group.cheapest ? a.chaos < b.chaos
      : linked(a) !== linked(b) ? !linked(a) : (!a.variant && Boolean(b.variant))
  const best = new Map<string, PriceItem>()
  for (const item of items) {
    if (group.types && !group.types.includes(item.type)) continue
    if (group.match && !group.match.test(item.name)) continue
    const prev = best.get(item.name)
    if (!prev || better(item, prev)) best.set(item.name, item)
  }
  const rows: PricedRow[] = [...best.values()].filter(item => !leaveOut?.(item)).map(item => {
    const kind = group.kindOf?.(item)
    return { item, chaos: item.chaos * unit, unit, tag: group.tag?.(item), kind: group.itemIcons ? undefined : group.kinds?.find(k => k.id === kind), rowName: group.rowName?.(item) }
  })
  // Live prices first: a league-start estimate (day1) is last league's price,
  // often far above today's, so it goes under them.
  rows.sort((a, b) => Number(Boolean(a.item.day1)) - Number(Boolean(b.item.day1)) || b.chaos - a.chaos)
  return rows.slice(0, group.limit ?? 20)
}

// 3.30 replaced scarabs with one Thread per mechanic ("Legion Thread"), which
// poe.ninja lists under its own Thread type (Fragment early in the league).
// Older leagues still list scarabs.
export function priceScarabs (family: RegExp, items: PriceItem[], limit = 8): PricedRow[] {
  return priceGroup({ label: 'Threads', types: ['Scarab', 'Thread', 'Fragment'], match: family, limit }, items,
    item => item.type !== 'Scarab' && !/^\S+ Thread$/.test(item.name))
}

export function expeditionRows (items: PriceItem[]): PricedRow[] {
  return priceGroup(EXPEDITION_GROUP, items)
}

// Change over poe.ninja's last 7 days as a ratio (0.12 is +12%), if known.
export function weekChange (row: PricedRow): number | null {
  const then = row.item.d7
  return then != null && then > 0 ? row.item.chaos / then - 1 : null
}

// One-line pick: the top item of the first group that has prices, unless
// that group's prices can't rank its items.
export function verdict (mech: Mechanic, items: PriceItem[]): { best: PricedRow, next?: PricedRow } | null {
  for (const group of mech.groups) {
    const rows = priceGroup(group, items)
    if (rows.length) return group.unranked ? null : { best: rows[0], next: rows[1] }
  }
  return null
}
